[English](config.md) · [Русский](config.ru.md) · [עברית](config.he.md)

[← README](../README.md) · [Commands](commands.md)

# Configure lexa-flow

## Set up a project

Ask the Boss to set up the project or edit `.lexa-flow/config.env` in the main checkout. This example starts a Codex Boss on Sol, runs workers in OpenCode on Terra, and uses Codex on Terra for reviews and merges.

```bash
AGENT_HARNESS=codex
AGENT_MODEL=gpt-terra-latest
BOSS_MODEL=gpt-sol-latest
WORKER_HARNESS=opencode
```

After editing, inspect the changes, approve the file, then check the `Agents:` line.

```sh
lf trust --show
lf trust
lf status
```

`lf status` shows the configured values. A new `lf boss "request"` uses the selected model. A session already running keeps its original model.

## Choose a model for each role

`AGENT_HARNESS` selects the program and `AGENT_MODEL` selects the model. Override either with the prefix `BOSS`, `WORKER`, `REVIEWER` or `MERGER`. For example, `REVIEWER_MODEL=gpt-6.2-sol` pins just the reviewer. Set `REVIEWER_MODEL=""` to let the program choose.

To follow a family instead of pinning a version, set e.g. `BOSS_MODEL=gpt-astra-latest` or `WORKER_MODEL=gpt-terra-latest`. For `astra`, `sol`, `terra` and `luna`, each launch selects the highest numeric version in the local Codex cache or the OpenAI entries from `opencode models --standalone`. OpenCode accepts the `openai/` prefix too. Variants like `-fast` are excluded. If no version matches, launch stops.

## Change the model after the first review

Add this function to the example above. From round two on, the reviewer uses the Boss’s model.

```bash
lf_select_agent() {
  if [[ $1 == reviewer && $3 -gt 1 ]]; then REVIEWER_MODEL=$BOSS_MODEL; fi
}
```

`lf_select_agent` receives role, branch and round (0 outside review). A nonzero return cancels launch. Run `lf trust` after editing.

## Use a custom command

```bash
WORKER_HARNESS=my-agent
WORKER_CMD=(my-agent --engine {model} --input {prompt})
WORKER_MODEL=builder
```

`*_CMD` is a Bash array. It chooses the executable; `*_HARNESS` tells `lf` which flags a wrapper understands. `lf` fills in `{model}`, `{role}`, `{prompt}` and `{reviews}` (the report directory). Without `{prompt}`, it appends the prompt.

## Project files and local overrides

Everything lexa-flow keeps about a project lives in the project's repository, in `.lexa-flow/`:

| Path | What it is | In git |
| --- | --- | --- |
| `config.env` | the project's config | committed |
| `notes.md` | rules for every agent of this project | committed |
| `lessons.md` | what earlier tasks taught | committed |
| `hints/<kind>.md` | this project's edited hints | committed |
| `local/` | this machine's working state: task registry, briefs, reports, reviews | ignored by git |
| `local/config.env` | optional settings of this machine only (a proxy, another model), read after `config.env` | ignored by git |

Rules for every agent in one project go in `.lexa-flow/notes.md`. Rules for every project are the role templates in [`roles/`](../roles/), compiled into the binary; a copy in `~/.config/lexa-flow/roles/` overrides one.

## Settings reference

The config is bash and gets executed, and a clone, a pull or a merge can change it, so `lf` runs it only after you approved its exact text with `lf trust` (`lf trust --show` prints what changed). The approved copy is kept outside the repository. The main keys:

| Key | Example | Meaning |
| --- | --- | --- |
| `BASE` | `main` | branch to merge into |
| `PREFIX` | `myproj-` | terminal name prefix |
| `AGENT_HARNESS` / `AGENT_MODEL` | `codex` / `gpt-terra-latest` | shared defaults |
| `*_HARNESS` / `*_MODEL` | `opencode` / `openai/gpt-6.1-terra` | `BOSS`, `WORKER`, `REVIEWER`, `MERGER` |
| `*_CMD` | `(my-agent --engine {model} --input {prompt})` | custom command per role |
| `MAX_REVIEW_ROUNDS` | `3` | rounds before the boss asks you |
| `REVIEWER_KEEP_ROUNDS` | `1` | rounds of one branch the same reviewer serves in a row before a new one takes over (`1`: a new reviewer every round) |
| `SLICE_DEPTH` | `normal` | how deep the boss cuts a feature: `off` (one branch), `coarse` (2-3 slices), `normal`, `fine` (one behaviour per slice) |
| `MAX_SLICE_LINES` | `400` | overrides the depth's size limit: changed lines per branch before the boss is warned to split it |
| `PROJECT_KIND` | `(web backend)` | kinds of project whose hints the agents get: `web`, `backend`, `mobile`, `cli`, `library`, `data`, `desktop`, `infra`, `extension`, or your own. Empty: none |
| `MAX_HINT_KB` | `4` | a hint file larger than this is reported |
| `LESSONS_FILE` / `MAX_LESSONS_KB` | `.lexa-flow/lessons.md` / `4` | where the lessons from earlier tasks are kept, and the size above which the file is reported |
| `MAX_PARALLEL_WORKERS` | `3` | unfinished task slots; ownership conflicts also serialize |
| `FB_TASK_HOME` | `.lexa-flow/local/tasks` | durable registry, copied briefs, reports and delivery receipts |
| `DEV_CMD` / `DEV_PORT` | `(npm run dev -- -p 3000)` | main dev server |
| `WORKER_PORTS` | `3100-3199` | port range for workers |
| `COPY` / `WT_SETUP` | `(node_modules .env.local)` | how a new worktree is prepared |

See [`config.example.env`](../config.example.env) or `lf playbook config` for all options.
