<p align="center">
  <img src="assets/banner.png" alt="lexa-flow — role-based agentic engineering" width="100%">
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <a href="README.he.md">עברית</a>
</p>

<p align="center">
  <b>Run a team of coding agents from one session.</b><br>
  Choose a harness and model for each role. Workers run in parallel in separate worktrees, with independent review and a dedicated merger.
</p>

<p align="center">
  <a href="https://herdr.dev/"><img alt="Runs on Herdr" src="https://img.shields.io/badge/runs%20on-Herdr-111111?style=flat-square"></a>
  <a href="https://github.com/Fission-AI/OpenSpec"><img alt="OpenSpec ready" src="https://img.shields.io/badge/OpenSpec-ready-2EA44F?style=flat-square"></a>
  <img alt="macOS | Linux" src="https://img.shields.io/badge/platform-macOS%20%7C%20Linux-lightgrey?style=flat-square">
  <img alt="Rust" src="https://img.shields.io/badge/built%20with-Rust-B7410E?style=flat-square&logo=rust&logoColor=white">
  <a href="LICENSE"><img alt="MITNC-1.0 License" src="https://img.shields.io/badge/license-MITNC--1.0-red?style=flat-square"></a>
</p>

<p align="center">
  <a href="#how-it-works">How it works</a> ·
  <a href="#install">Install</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="docs/config.md">Configuration</a> ·
  <a href="docs/commands.md">Commands</a> ·
  <a href="#faq">FAQ</a> ·
  <a href="roles/boss.md">Full playbook</a>
</p>

---

## Why

**You can run `lf` from any terminal, including over SSH.** It uses `hc` (Herdr Core) to manage agent sessions. The Herdr app is optional: it displays the team in spaces, tabs and panes.

One agent in one checkout is a bottleneck: it works on one thing at a time, reviews its own code and needs you to merge. lexa-flow splits that job into roles, the way a real team does:

- **You** talk only to the boss: what to build, and whether the result is right.
- **The boss** plans, hands out tasks, gates reviews and merges. It never writes product code.
- **Workers** build features in parallel, each with its own branch, worktree and port.
- **Reviewers** test the result as a user would, in a browser, through an API or on the command line.
- **The merger** is the only agent that touches the main branch.

Every handoff is checked by the tool, not by trust: a review only runs for the exact commit the boss allowed, and a merge only happens when the verdict matches the branch's current HEAD.

## Features

- **Durable task registry and queue.** Stable IDs, copied briefs, explicit file ownership, dependencies and a parallel limit. Dependencies release only after reviewed work is actually merged and accepted by the Boss. One worker report command saves evidence and notifies the recorded owner; recovery is inspection-first and never duplicates live workers. See [TASKS.md](TASKS.md) for the CLI and migration contract.

- **Small slices, not one big branch.** A feature gets an integration branch (`lf feature add`) and is built as small slices (`lf task add --into`), each with its own worker, review and merge. Independent slices run in parallel; the feature reaches `BASE` once, when every slice is in. The project sets how deep features are cut (`SLICE_DEPTH`), and a branch that outgrows `MAX_SLICE_LINES` is flagged to the boss.
- **Any kind of project, with hints for yours.** The loop is the same for a web app, a CLI or a data pipeline. `PROJECT_KIND` adds hints for that kind (what to check on a phone and on a desktop, how to cut the work, what a reviewer should try). They are suggestions: the agents decide what applies. The boss can disagree with one, tell you, and edit a copy for that project (`lf hints`).
- **Lessons from earlier tasks.** When a task taught something the next worker would have to find out again (where a solution already lives, an approach that failed), the boss keeps it with `lf lessons add`. Every worker and reviewer gets the list, so a solved problem is not solved twice.
- **Parallel workers.** `lf mkworker` creates a worktree, copies gitignored files (`node_modules`, `.env.local`), runs setup, assigns a free port and starts the worker in its own `hc` terminal.
- **Independent review.** By default each round starts a fresh reviewer beside the worker. It uses what the branch changes as the task asks it to work and reports what it saw go wrong, not how to rewrite the code or which tests to add. The worker reads the verdict and fixes findings itself.
- **Commit-pinned verdicts.** `lf verdict` returns `APPROVED`, `CHANGES`, `STALE` (the base changed the same files) or `NONE`, and `lf merge` refuses anything but `APPROVED` for the current HEAD.
- **Bounded review loops.** After `MAX_REVIEW_ROUNDS` the boss stops and asks you instead of looping forever. A review that ended without a verdict (the reviewer crashed) is not a round.
- **Self-healing babysitting.** One `babysit` watches a worker for its whole task: it resumes dropped API connections, waits out usage limits, and ends only when the worker needs the boss (blocked on a prompt, gone, or a turn that ended without a report). A report the boss already received wakes nobody a second time.
- **Safe cleanup.** `lf cleanup-worker` runs every check before deleting anything and refuses unmerged branches or dirty worktrees.
- **Survives restarts.** Branch state (worker, port, reviewer, reviewed SHA, round, phase) lives in `state.json`; `lf status` rebuilds the picture after a crash or context compaction.
- **OpenSpec-native.** One change per standalone worker, and for a sliced feature one change with a `tasks.md` section per slice. Reviewers run `openspec validate <change> --type change --strict`. Merged but unarchived changes become your "to check" list.
- **You keep the keys.** Push, archive and anything destructive happen only on your explicit command.

## How it works

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/loop-dark.svg">
  <img alt="User → Boss → Worker → Reviewer → Merger loop" src="assets/loop-light.svg" width="100%">
</picture>

| Role | Agent | Where it runs | Lifetime |
| --- | --- | --- | --- |
| Boss | `BOSS_HARNESS` | main checkout | the whole session |
| Worker | `WORKER_HARNESS` | own worktree and port | one branch |
| Reviewer | `REVIEWER_HARNESS` | separate terminal in the worker's worktree | one review round |
| Merger | `MERGER_HARNESS` | main checkout | standing, context reset before each merge |
| Dev server | `DEV_CMD` | `DEV_TAB` tab | standing, restarted after each merge |

With [OpenSpec](https://github.com/Fission-AI/OpenSpec), branch = worktree = change id. The boss creates each worker's change in the main checkout before the worktree exists; a shared multi-worker plan stays with the boss. Projects without OpenSpec work too, with plain branches.

## Install

```sh
cargo install --git https://github.com/alexzomai/lexa-flow   # the program `lf`, once per machine
cd /path/to/big-project && lf install-skill           # the boss role, in this project only
```

The program is everything the team runs. Installed, it does nothing until it is called, and it carries its own instructions: `lf playbook` prints the boss's playbook for exactly that build.

The skill decides where your agent offers the feature boss role. It is a few lines that tell the agent to read the playbook, so it never goes stale. By default it goes into the current project (`.agents/skills/lexa-flow/`, ignored by git locally), so you can run a big project through lexa-flow and keep working on small ones the usual way. `lf install-skill --remove` takes it away.

| Target | Where | Who gets the role |
| --- | --- | --- |
| `install-skill` | `<project>/.agents/skills/lexa-flow/` | agents in this project only |
| `install-skill --link-claude` | `.claude/skills/lexa-flow` → `.agents/skills/lexa-flow` | the setup agent adds this link only if the Boss needs that path |
| `install-skill agents` | `~/.agents/skills/lexa-flow/` | agents that read that folder, in every project |
| `install-skill <dir>` | any skills folder | whoever reads it |

To update, run `cargo install` again; the skills stay as they are.

### Requirements

| Tool | Used for |
| --- | --- |
| [`hc` (Herdr Core)](https://herdr.dev/) | starts and manages agent terminals |
| Interactive agent CLIs supported by `hc` | one or more, chosen per role |
| `git`, `bash` | worktrees; the per-project config is a bash file |
| Rust toolchain (`cargo`) | building `lf` once |
| `lsof` *(optional)* | stopping a worker's dev server on cleanup |
| [`openspec`](https://github.com/Fission-AI/OpenSpec) *(optional)* | specs and the "to check" list |

Runs on macOS (the system bash 3.2 is enough) and Linux. `jq` and Python are no longer needed at run time; Python 3 is used only by the end-to-end tests. Without `lsof`, cleanup warns about a port still in use instead of stopping the process.

## Quick start

1. Open the project in any terminal. If the team is already configured, run `lf boss "Add CSV export to the reports page"` to start a Boss in `hc`. For first-time setup, start your agent in an `hc` terminal and follow the steps below.
2. Say **"you are the feature boss"** or run `/lexa-flow`.
3. On first setup, the Boss asks you to confirm a harness and model for each role. It suggests one tier below the strongest available model for the Boss and two tiers below for workers, reviewers and the merger. It saves your choices in `.lexa-flow/config.env` using [`config.example.env`](config.example.env), runs `lf trust`, offers OpenSpec and starts the team with `lf team-up`.
4. Ask for a feature:

   > Add CSV export to the reports page.

   The boss names the branch, writes the task, starts a worker and reports back when the work is merged and ready for you to check at `DEV_URL`.

## Documentation

- [**Configuration**](docs/config.md) — choose harnesses and models, set review rules and override settings locally.
- [**Commands**](docs/commands.md) — start a team, track a task, check a verdict and recover after an interruption.

## Guardrails

- The boss never writes product code, switches the main checkout or merges.
- Agents never start other agents, except a worker starting its own reviewer after `lf review-ok`.
- Secrets (`.env*`, keys) are never printed, committed or retold.
- Other people's terminals, processes, ports and spaces are left alone.
- Push, OpenSpec archiving, deleting data and touching external systems need your explicit command.

## FAQ

<details>
<summary><b>Does review require another model?</b></summary>

No. Use `REVIEWER_MODEL` to choose another model or leave it unset to inherit `AGENT_MODEL`.
</details>

<details>
<summary><b>Why is a feature split into slices?</b></summary>

A big branch gets a big review: findings pile up, each fix uncovers more, and it is unclear which part is at fault. Slices of a few hundred lines are reviewed against their own brief, so a problem is tied to one small branch, and independent slices are built at the same time. Slices merge into the feature's integration branch, so `BASE` never holds a half-built feature.
</details>

<details>
<summary><b>How do I control how finely features are cut?</b></summary>

With `SLICE_DEPTH` in the project's config: `off` does not slice at all, `coarse` makes 2-3 slices along big seams, `normal` is a contract slice, parallel slices and a wiring slice, `fine` is one behaviour per slice. For a single request you can tell the boss otherwise: "do this in one branch" or "cut this finer".
</details>

<details>
<summary><b>Can I use lexa-flow in one project only?</b></summary>

Yes, that is the default: `lf install-skill` in the project folder installs the skill there only. In every other project your agent works as usual.
</details>

<details>
<summary><b>Do I need OpenSpec?</b></summary>

No. Without it, workers use plain branches and reviewers try the result and run the project's tests, linter and build without a spec. The boss offers OpenSpec once and remembers if you decline.

With OpenSpec 2.3, use `openspec init --tools agents --profile core --no-animation --scope project` for a new project. For existing 1.x skills, review `openspec update --dry-run` before `openspec update`: legacy commands may be removed. Commit the project skills and their links before creating worktrees. After archiving, check both `openspec validate --all --strict` and `openspec validate --archived --strict`; only the latter checks archived tasks.
</details>

<details>
<summary><b>What happens if the session crashes or the context is compacted?</b></summary>

Nothing is lost. Run `lf status`: branch phases, ports, reviewers and reviewed SHAs are in `.lexa-flow/local/state.json`. A crashed merger or dev server is recreated by `lf team-up` in its old place in the layout.
</details>

<details>
<summary><b>Can I run it on two repos with the same folder name?</b></summary>

Yes. Set `FB_PROJ` to give one of them a different project name.
</details>

<details>
<summary><b>Windows?</b></summary>

Not supported. macOS and Linux only.
</details>

## Project layout

```text
lexa-flow/
├── SKILL.md              # the pointer skill that `install-skill` gives an agent
├── TASKS.md              # the durable task and feature contract
├── AGENTS.md             # for agents changing this repository: build, tests, code map
├── docs/                 # configuration and command guides
├── config.example.env    # per-project config template
├── roles/                # the boss's playbook and the other roles, compiled into the binary
├── hints/                # hints by kind of project (web, cli, …), compiled into the binary
├── src/                  # the `lf` CLI (Rust)
├── tests/test_cli.py     # end-to-end tests of the built binary against a fake hc
└── tests/docker/         # the sandbox for trying it with real agents
```

Working files (the task registry, `state.json`, review reports, setup logs, layout backups) go to `.lexa-flow/local/` in the project's main checkout, which git ignores. Do not run `git clean -x` there: it would delete the task registry.

## License

[MITNC-1.0](LICENSE)
