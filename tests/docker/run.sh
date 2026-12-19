#!/bin/bash
# A real team in a disposable Ubuntu container: herdr-core, a Claude Boss, Claude workers, a Codex
# reviewer, and lexa-flow installed from this checkout with `cargo install`, as on a new machine.
# They work on a copy of tests/docker/toy, where the skill is installed for that project only.
# Nothing here touches the host's Herdr core, its terminals or any real project.
#
# usage: tests/docker/run.sh up                 start the container and its core, install lexa-flow, make the toy repo
#        tests/docker/run.sh boss [request.md]  start the Boss on a request (default: request.md here)
#        tests/docker/run.sh sh <command...>    run a command in the container, in the toy repo
#        tests/docker/run.sh screen [name] [n]  an agent's screen (default: boss, 40 lines)
#        tests/docker/run.sh skills             is the boss role offered in the toy project only? (asks a Claude in each project)
#        tests/docker/run.sh worker-check       codex-opencode: make a short real model request in the second project
#        tests/docker/run.sh wait [minutes]     wait until the Boss wrote RESULT.md (default 45); keeps the token copies current
#        tests/docker/run.sh during             run the scenario's during.sh, if it has one (in the background, beside `wait`)
#        tests/docker/run.sh sync               copy the host's current access tokens into the sandbox again
#        tests/docker/run.sh result             what the run left behind: git log, tasks, features, review rounds, failed lf commands
#        tests/docker/run.sh down               remove the container and its home (credentials included)
#
# Auth: the container gets a COPY of the host's Claude and Codex access tokens with the refresh
# tokens blanked, so it can work for the tokens' remaining lifetime but can never rotate (and so
# invalidate) the host's login. The copy lives in $BOX/home and is deleted by `down`.
# Models: LEXA_BOSS_MODEL / LEXA_WORKER_MODEL (explicit ids; defaults below).
# LEXA_TEAM=codex-opencode: Codex boss, merger and reviewer, OpenCode workers. Set
# LEXA_OPENCODE_BIN to the native Linux executable for `up`. Use the same team for all steps.
# Sign in to OpenCode separately inside the box (`docker exec -it -u agent <name> opencode auth login openai --standalone`).
# LEXA_REVIEWER=claude makes the reviewer a Claude ($LEXA_BOSS_MODEL) instead of Codex.
# LEXA_INSTALL=git installs the pushed version from GitHub (`cargo install --git`) instead of this checkout.
# LEXA_SCENARIO=<name> uses tests/docker/scenarios/<name> instead of the toy project and the standard request,
# in a sandbox of its own (container lexa-sb-<name>), so several scenarios can run side by side. A scenario has:
#   project/     the files of the mock project        request.md  what the Boss is asked to do
#   config.env   lines added to .lexa-flow/config.env  notes.md    the project's notes instead of the toy's
#   setup.sh     run in the new repository after its first commit (other branches, a renamed base, ...)
#   check.sh     the project's checks, for `result`
#   during.sh    what the outside world does while the team works (an agent dies, the user changes the plan,
#                the base moves): `run.sh during` runs it on the host, after `boss`; scenarios/lib.sh has its helpers
#   project may be a link to another scenario's project.
#   In config.env, __WORKER_MODEL__, __BOSS_MODEL__ and __CODEX_MODEL__ (the newest gpt-<version>-sol) are filled in.
# Every lf command of the run is kept in /home/agent/work/lf-trace.jsonl (LEXA_FLOW_TRACE); `result` lists the failed ones.
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd); ROOT=$(cd "$HERE/../.." && pwd)
SCENARIO=${LEXA_SCENARIO:-}; SCN=
if [ -n "$SCENARIO" ]; then
  SCN=$SCENARIO; [ -d "$SCN" ] || SCN=$HERE/scenarios/$SCENARIO
  [ -f "$SCN/request.md" ] || { echo "no scenario $SCENARIO: $SCN/request.md is missing" >&2; exit 1; }
  SCENARIO=$(basename "$SCN")
fi
BOX=${LEXA_SANDBOX_DIR:-$HOME/.cache/lexa-flow-sandbox${SCENARIO:+-$SCENARIO}}
NAME=${LEXA_SANDBOX_NAME:-${SCENARIO:+lexa-sb-$SCENARIO}}; NAME=${NAME:-lexa-sandbox}
TRACE=/home/agent/work/lf-trace.jsonl
BOSS_MODEL=${LEXA_BOSS_MODEL:-claude-opus-5-5}
WORKER_MODEL=${LEXA_WORKER_MODEL:-claude-sonnet-5-5}
TEAM=${LEXA_TEAM:-claude}
if [ "$TEAM" = codex-opencode ]; then
  BOSS_MODEL=${LEXA_BOSS_MODEL:-gpt-6.2-sol}
  WORKER_MODEL=${LEXA_WORKER_MODEL:-openai/gpt-6.1-terra}
  NAME=${LEXA_SANDBOX_NAME:-$NAME-oc}
  BOX=${LEXA_SANDBOX_DIR:-$BOX-oc}
  codex=(codex --no-daemon --dangerously-bypass-approvals-and-sandbox -m "$BOSS_MODEL")
elif [ "$TEAM" != claude ]; then
  echo "unknown LEXA_TEAM: $TEAM" >&2; exit 1
fi
TOY=/home/agent/work/toy
OTHER=/home/agent/work/other   # a second project that must not get the boss role
GIT_URL=https://github.com/alexzomai/lexa-flow
inbox() { docker exec -u agent -e LEXA_FLOW_TRACE=$TRACE -w "$TOY" "$NAME" "$@"; }
# `auth list` also reports expired accounts. Exercise the same provider as the worker,
# but in the empty second project so the probe cannot affect the scenario.
worker_check() {
  local answer
  if [ "$TEAM" != codex-opencode ]; then
    echo "worker-check needs LEXA_TEAM=codex-opencode" >&2
    return 1
  fi
  if ! answer=$(docker exec -u agent -w "$OTHER" "$NAME" timeout 60 opencode run --standalone \
    -m "$WORKER_MODEL" 'Reply exactly WORKER_OK. Do not use tools.' 2>/dev/null) ||
    ! grep -qx 'WORKER_OK' <<<"$answer"; then
    echo "OpenCode worker probe failed ($WORKER_MODEL). Check the model, network and sandbox login." >&2
    echo "For an expired login: docker exec -it -u agent $NAME opencode auth login openai --standalone" >&2
    return 1
  fi
  echo "OpenCode worker ready: $WORKER_MODEL"
}
# Access tokens only: a blank refresh token fails closed instead of rotating the host's.
creds() {
  python3 - "$BOX/home" "$TEAM" <<'PY'
import json, os, sys
home = sys.argv[1]
def save(path, data):
    tmp = path + '.new'
    with open(os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600), 'w') as f: json.dump(data, f)
    os.replace(tmp, path)
if sys.argv[2] == 'claude':
    d = json.load(open(os.path.expanduser('~/.claude/.credentials.json')))
    d['claudeAiOauth']['refreshToken'] = ''
    save(home + '/.claude/.credentials.json', d)
d = json.load(open(os.path.expanduser('~/.codex/auth.json')))
if isinstance(d.get('tokens'), dict): d['tokens']['refresh_token'] = ''
save(home + '/.codex/auth.json', d)
PY
}
# Copies again only when the host's login changed (it rotates its tokens every few hours, which revokes the copies).
sync_creds() {
  local stamp files=("$HOME/.codex/auth.json")
  if [ "$TEAM" = claude ]; then files+=("$HOME/.claude/.credentials.json"); fi
  stamp=$(stat -c %Y "${files[@]}" | tr '\n' ' ')
  [ "$stamp" = "$(cat "$BOX/creds.stamp" 2>/dev/null)" ] && return 1
  creds; echo "$stamp" > "$BOX/creds.stamp"
}
# Remove the sandbox home; anything Docker created there as root is removed through Docker.
wipe() { rm -rf "$BOX" 2>/dev/null || { docker run --rm -u root -v "$BOX:/box" lexa-flow-sandbox:ubuntu sh -c 'rm -rf /box/* /box/.[!.]*' && rm -rf "$BOX"; }; }

case ${1:-} in
up)
  if [ "$TEAM" = codex-opencode ]; then
    test -x "${LEXA_OPENCODE_BIN:?set LEXA_OPENCODE_BIN to the native Linux executable}"
    agent_mount="$LEXA_OPENCODE_BIN:/opt/tools/opencode:ro"
  else
    agent_mount="$(readlink -f "$HOME/.local/bin/claude"):/opt/tools/claude:ro"
  fi
  docker build -q -t lexa-flow-sandbox:ubuntu "$HERE" >/dev/null
  docker rm -f "$NAME" >/dev/null 2>&1 || true
  wipe; mkdir -p "$BOX/home"/{.claude,.codex,work}; chmod 700 "$BOX"
  hc_bin=$(readlink -f "$(command -v hc)"); codex_bin=$(mise which codex 2>/dev/null || command -v codex)
  sync_creds || true
  if [ "$TEAM" = claude ]; then
    python3 - "$BOX/home" <<'PY'
import json, os, sys
home = sys.argv[1]
toy = '/home/agent/work/toy'
trusted = {'hasTrustDialogAccepted': True, 'hasCompletedProjectOnboarding': True}
with open(os.open(home + '/.claude.json', os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600), 'w') as f:
    json.dump({'hasCompletedOnboarding': True, 'bypassPermissionsModeAccepted': True, 'theme': 'dark',
               'projects': {toy: trusted, '/home/agent/work/other': trusted}}, f)
PY
  fi
  cp "$HOME/.codex/models_cache.json" "$BOX/home/.codex/" 2>/dev/null || true
  printf '[projects."%s"]\ntrust_level = "trusted"\n' "$TOY" > "$BOX/home/.codex/config.toml"
  codex_model=$(python3 -c "
import json, os, re
ms = [m.get('slug', '') for m in json.load(open(os.path.expanduser('~/.codex/models_cache.json'))).get('models', [])]
sol = [m for m in ms if re.fullmatch(r'gpt-[0-9.]+-sol', m)]
print(max(sol, key=lambda m: [int(x) for x in m.split('-')[1].split('.')]) if sol else '')" 2>/dev/null || true)
  if [ -n "$SCN" ] && [ -d "$SCN/project" ]; then cp -rL "$SCN/project" "$BOX/home/work/toy"; else cp -r "$HERE/toy" "$BOX/home/work/toy"; fi
  find "$BOX/home/work/toy" -name __pycache__ -prune -exec rm -rf {} +
  cp "${SCN:-$HERE}/request.md" "$BOX/home/work/request.md"
  if [ -n "$SCN" ] && [ -f "$SCN/check.sh" ]; then cp "$SCN/check.sh" "$BOX/home/work/check.sh"; else echo 'python3 -m unittest discover -s tests 2>&1 | tail -3' > "$BOX/home/work/check.sh"; fi
  [ -n "$SCN" ] && [ -f "$SCN/setup.sh" ] && cp "$SCN/setup.sh" "$BOX/home/work/setup.sh"
  # The sandbox is the isolation, so agents run without permission prompts and Codex without its own sandbox.
  worker="claude --model $WORKER_MODEL --effort medium --dangerously-skip-permissions"
  merger=$worker
  if [ "$TEAM" = codex-opencode ]; then
    worker="opencode mini --standalone"
    merger="codex --no-daemon --dangerously-bypass-approvals-and-sandbox"
    reviewer="BOSS_CMD=($merger)
BOSS_MODEL=$BOSS_MODEL
WORKER_MODEL=$WORKER_MODEL
MERGER_MODEL=${LEXA_MERGER_MODEL:-$BOSS_MODEL}
REVIEWER_CMD=($merger)
REVIEWER_MODEL=${LEXA_REVIEWER_MODEL:-$BOSS_MODEL}"
  elif [ "${LEXA_REVIEWER:-codex}" = claude ]; then reviewer="REVIEWER_CMD=(claude --model $BOSS_MODEL --dangerously-skip-permissions)"
  else reviewer=$'REVIEWER_CMD=(codex --no-daemon --dangerously-bypass-approvals-and-sandbox)\nREVIEWER_MODEL=latest-sol'; fi
  # The project's lexa-flow files are part of the project: they are committed with it, in .lexa-flow/.
  mkdir -p "$BOX/home/work/toy/.lexa-flow"
  cat > "$BOX/home/work/toy/.lexa-flow/config.env" <<CONF
BASE=main
PREFIX="toy-"
MAX_REVIEW_ROUNDS=3
MAX_PARALLEL_WORKERS=3
SLICE_DEPTH=fine
DEV_CMD=()
WORKER_PORTS=3900-3949
WORKER_CMD=($worker)
MERGER_CMD=($merger)
$reviewer
COPY=()
CONF
  if [ -n "$SCN" ] && [ -f "$SCN/config.env" ]; then
    # A key the scenario sets replaces the standard line, so the config never says one thing twice.
    for key in $(grep -oE '^[A-Z_]+=' "$SCN/config.env"); do sed -i "/^$key/d" "$BOX/home/work/toy/.lexa-flow/config.env"; done
    sed -e "s|__WORKER_MODEL__|$WORKER_MODEL|g" -e "s|__BOSS_MODEL__|$BOSS_MODEL|g" -e "s|__CODEX_MODEL__|$codex_model|g" "$SCN/config.env" >> "$BOX/home/work/toy/.lexa-flow/config.env"
  fi
  cat > "$BOX/home/work/toy/.lexa-flow/notes.md" <<'NOTES'
Project notes (toy sandbox):
- OpenSpec: declined. Work with plain branches.
- Checks: `python3 -m unittest discover -s tests -v`. There is no dev server and no UI; "checking live" means running `python3 -m paykit ...`.
- This is a disposable container. There is no human to ask: decide from the request, docs/ and AGENTS.md.
- Never push; there is no remote.
NOTES
  if [ -n "$SCN" ] && [ -f "$SCN/notes.md" ]; then cp "$SCN/notes.md" "$BOX/home/work/toy/.lexa-flow/notes.md"; fi
  proxy=(); for v in HTTPS_PROXY HTTP_PROXY NO_PROXY https_proxy http_proxy no_proxy ALL_PROXY; do [ -n "${!v:-}" ] && proxy+=(-e "$v"); done
  # Host network: the agents reach their APIs the same way the host does (a local proxy included).
  docker run -d --name "$NAME" --network host "${proxy[@]}" -e LEXA_FLOW_TRACE=$TRACE \
    -v "$BOX/home:/home/agent" -v "$hc_bin:/opt/tools/hc:ro" -v "$agent_mount" -v "$(dirname "$(dirname "$codex_bin")"):/opt/codex:ro" \
    -v "$ROOT:/src/lexa-flow:ro" \
    lexa-flow-sandbox:ubuntu /opt/tools/hc serve >/dev/null
  sleep 1
  # Install the way a user would; the read-only source needs its build directory elsewhere.
  if [ "${LEXA_INSTALL:-path}" = git ]; then from=(--git "$GIT_URL"); else from=(--path /src/lexa-flow); fi
  docker exec -u agent -e CARGO_TARGET_DIR=/home/agent/.cache/lexa-build "$NAME" cargo install -q --locked "${from[@]}"
  docker exec -u agent "$NAME" bash -c "mkdir -p $OTHER && cd $OTHER && git init -q -b main && echo '# another project' > README.md && git add -A && git -c user.name=Sandbox -c user.email=sandbox@example.invalid commit -qm init"
  inbox bash -ec 'git init -q -b main
    git config user.name "Sandbox"
    git config user.email sandbox@example.invalid
    git add -A
    git commit -qm "the project as it was"
    if [ -f /home/agent/work/setup.sh ]; then bash /home/agent/work/setup.sh; fi
    lf trust >/dev/null
    if command -v opencode >/dev/null; then
      lf install-skill >/dev/null
    else
      lf install-skill --link-claude >/dev/null
    fi
    : > /home/agent/work/lf-trace.jsonl'
  inbox hc server status >/dev/null && echo "sandbox $NAME is up: core running, toy repo at $TOY, home in $BOX/home"
  ;;
worker-check) worker_check ;;
boss)
  request=${2:-}; [ -z "$request" ] || cp "$request" "$BOX/home/work/request.md"
  prompt="You are the feature boss for this project: load and follow the lexa-flow skill. The team's tool is \`lf\` (on PATH); the project config and notes already exist. The request from the user is in /home/agent/work/request.md. Read it and carry it out to the end."
  if [ "$TEAM" = codex-opencode ]; then
    worker_check
    inbox lf boss "$prompt"
  else
    inbox hc run --bg --no-parent --keep --name boss --label herdr.space= --cwd "$TOY" \
      claude --model "$BOSS_MODEL" --dangerously-skip-permissions "$prompt" | head -1
  fi
  echo "watch: $0 screen boss | $0 sh lf status"
  ;;
skills)
  # Only the boss in the toy project should be offered the skill.
  ask='Look at the skills available to you in this session. Reply with one line only: LEXA-FLOW: YES if a skill named lexa-flow is among them, otherwise LEXA-FLOW: NO.'
  probe=(claude -p --model "$WORKER_MODEL"); skills=.claude/skills
  if [ "$TEAM" = codex-opencode ]; then
    probe=("${codex[@]}" exec --ephemeral); skills=.agents/skills
  fi
  toy=$(docker exec -u agent -w "$TOY" "$NAME" "${probe[@]}" "$ask" 2>&1 | tail -1)
  other=$(docker exec -u agent -w "$OTHER" "$NAME" "${probe[@]}" "$ask" 2>&1 | tail -1)
  echo "toy (skill installed): $toy"; echo "other (no skill):      $other"
  echo "files: $(docker exec -u agent "$NAME" bash -c "ls -d $TOY/$skills/lexa-flow $OTHER/$skills/lexa-flow /home/agent/$skills/lexa-flow 2>/dev/null | tr '\n' ' '")"
  [[ $toy == *YES* && $other == *NO* ]] && echo "OK: the boss role is offered in the toy project only" || { echo "FAILED: expected YES in toy and NO in other"; exit 1; }
  ;;
sh) shift; inbox "$@" ;;
during)
  [ -n "$SCN" ] && [ -f "$SCN/during.sh" ] || { echo "no during.sh in this scenario"; exit 0; }
  RUN=$0 BOX=$BOX NAME=$NAME LEXA_SCENARIO=$SCENARIO bash "$SCN/during.sh" ;;
sync) sync_creds && echo "token copies renewed" || echo "token copies are current" ;;
wait)
  # Until the Boss wrote its report. The host's login may rotate meanwhile: renew the copies, and tell
  # the agents that stopped at "Please run /login" to go on.
  for _ in $(seq 1 $(( ${2:-45} * 3 ))); do
    [ -s "$BOX/home/work/RESULT.md" ] && { echo "RESULT.md is written"; exit 0; }
    docker inspect "$NAME" >/dev/null 2>&1 || { echo "sandbox $NAME is gone"; exit 1; }
    sync_creds && echo "$(date +%T) token copies renewed" || true
    # Only an agent that is not working: one that merely shows the message above its current work is left alone.
    for t in $(inbox hc ls 2>/dev/null | python3 -c "
import json, sys
for t in json.load(sys.stdin).get('terminals', []):
    s = t.get('status'); s = s.get('state') if isinstance(s, dict) else s
    if t.get('state') == 'live' and s != 'working': print(t['address'])" 2>/dev/null); do
      if inbox hc read "$t" --lines 0 2>/dev/null | grep -v '^[[:space:]]*$' | tail -12 | grep -qE 'Please run /login|OAuth token (revoked|has expired)'; then
        echo "$(date +%T) $t stopped at its login: told to go on"
        inbox hc send --force "$t" "Your login works again (it was renewed outside). Go on from where you stopped; run again any command that failed because of it." >/dev/null 2>&1 || true
      fi
    done
    sleep 20
  done
  echo "no RESULT.md after ${2:-45} minutes"; exit 2
  ;;
screen)
  terminal=${2:-boss}
  if [ "$TEAM" = codex-opencode ] && [ "$terminal" = boss ]; then terminal=toy-boss; fi
  inbox hc read "$terminal" --lines "${3:-40}" ;;
result)
  inbox bash -c 'echo "== git log"; git log --oneline --graph -25 --all | cut -c1-110; echo; echo "== branches and worktrees"; git branch -a | tr "\n" " "; echo; git worktree list | cut -c1-110; git status --short | head -5
    echo; echo "== tasks"; lf task list | python3 -c "
import json, sys
for t in json.load(sys.stdin): print(\" \", t[\"id\"], t[\"branch\"], \"->\", t.get(\"base\"), t[\"state\"], (t.get(\"size\") or {}).get(\"lines\", \"\"), \"lines\")"
    echo; echo "== features"; lf feature list | grep -E "\"(feature|phase|merge)\""
    echo; echo "== reviews"; for f in $(ls -tr .lexa-flow/local/reviews/*.md 2>/dev/null); do echo "  $(basename $f): $(grep -E "@[0-9a-f]{7,}: (APPROVED|CHANGES REQUESTED)" $f | tail -1 | cut -c1-120)"; done
    echo; echo "== terminals left"; hc ls | python3 -c "
import json, sys
print(\" \", \" \".join(t.get(\"name\", \"?\") + \":\" + str(t.get(\"status\") or t.get(\"state\")) for t in json.load(sys.stdin).get(\"terminals\", [])))"
    echo; echo "== checks on the base"; bash /home/agent/work/check.sh 2>&1; checks=$?
    echo; echo "== lf commands that failed (exit code, times, command: error)"; python3 -c "
import json, collections
seen = collections.Counter(); total = 0
for line in open(\"/home/agent/work/lf-trace.jsonl\"):
    c = json.loads(line); total += 1
    if c[\"code\"]: seen[(c[\"code\"], \" \".join(c[\"args\"][:2])[:40], c[\"error\"][:230])] += 1
for (code, cmd, err), n in sorted(seen.items(), key=lambda x: -x[1]): print(\" \", code, \"x\" + str(n), cmd + \":\", err)
print(\" \", total, \"commands in all\")"
    echo; echo "== RESULT.md"; cat /home/agent/work/RESULT.md 2>/dev/null || echo "(not written)"
    exit "$checks"'
  ;;
down)
  docker rm -f "$NAME" >/dev/null 2>&1 || true; wipe; echo "sandbox removed"
  ;;
*) sed -n '2,16p' "$0" | sed 's/^# \{0,1\}//'; exit 1 ;;
esac
