[English](commands.md) · [Русский](commands.ru.md) · [עברית](commands.he.md)

[← README](../README.md) · [Configuration](config.md)

# Using the lf command line

Run `lf` inside the project repository. To see what is happening without starting anything:

```sh
lf status
lf task list
lf feature list
```

For a specific task, run `lf task show T0001` with its ID. To start work, tell your current Boss what you need or launch a configured one with `lf boss "Add CSV export"`. The Boss handles the workflow below.

## Setup and launch

| Command | Who runs it | What it does |
| --- | --- | --- |
| `lf install-skill [--link-claude] [--remove] [target]` | you | installs or removes the pointer skill |
| `lf trust --show` | anyone | shows changes without approving them |
| `lf trust` | anyone | approves the current configuration |
| `lf boss <request>` | you | starts a configured Boss |
| `lf status` | boss | config, slicing depth, terminals, branches in work, worktrees, unmerged branches, OpenSpec changes |
| `lf team-up` | boss | starts the merger and dev server; safe to rerun |
| `lf restart-dev` | boss | restarts the dev server in place |

## Tasks and features

`lf task add` records a brief. `lf task start` queues the task and starts it when its dependencies, file ownership and available slots allow. Use `lf task add --help` for the required arguments.
For example, the Boss can assign just `README.md` to a worker. The brief file must already exist. The branch name works in place of the task ID:

```sh
lf task add --branch docs-intro --name demo-docs --brief .lexa-flow/local/intro.md --owns README.md
lf task start docs-intro
lf task show docs-intro
```

| Command | Who runs it | What it does |
| --- | --- | --- |
| `lf task add …` | boss | registers a task and returns its ID |
| `lf task start <ID>` | boss | queues the task and starts eligible work |
| `lf task list` | boss | summarizes tasks |
| `lf task show <ID>` | boss | shows details and history |
| `lf task schedule` | boss | dispatches queued work and explains what is still waiting |
| `lf task scope <ID> --owns <path>…` | boss | replaces the full list of paths assigned to the task |
| `lf task cancel <ID>` | boss | cancels a task once its worker and reviewer have stopped |
| `lf task brief <ID> --file <brief>` | boss | replaces the brief of a task that is not finished; a worker that already started is not told |
| `lf task depend <ID> --on <ID>...` / `--on-nothing` | boss | changes what a task that has not started waits for |
| `lf feature add`, `list`, `check`, `merge`, `cleanup` | boss | a feature's integration branch: create it, see its slices, merge it into `BASE`, remove it |
| `lf mkworker <branch> <name> <task>` | boss | direct launch, registered with conservative whole-repo ownership |
| `lf task report <ID> --state <state> --file <report>` | worker | persist evidence and notify the actual coordinator, idempotently |

## Review and merge

| Command | Who runs it | What it does |
| --- | --- | --- |
| `lf review-ok <branch>` | boss | allows a review of exactly the current HEAD |
| `lf review [branch]` | worker | starts a review for the allowed commit |
| `lf wait-review [branch]` | worker | waits for the report for the current commit |
| `lf verdict <branch>` | boss | `APPROVED` / `STALE` / `CHANGES` / `NONE` for the current HEAD |
| `lf merge [--wait] <branch>` | boss | hands an approved branch to the merger; `--wait` ends with `MERGED` or `NOT MERGED` |
| `lf task accept <ID>` | boss | verify reviewed SHA is merged, accept and release queued dependencies |
| `lf archive-check <change>` | merger | checks a clean base, completed tasks and strict OpenSpec validation before each user-confirmed archive |
| `lf cleanup-worker <branch>` | boss | removes worker, reviewer, space, worktree and branch |

## Monitoring and recovery

If work stops, start with `lf status` and `lf task recover`. Review the plan before adding `--apply`. Applying it updates records; only `lf task resume <ID>` starts a replacement worker.

| Command | Who runs it | What it does |
| --- | --- | --- |
| `lf watch [--once]` | boss | monitors the team; `lf watch --stop` stops monitoring |
| `lf babysit <name>` | boss | watches a worker for its whole task and ends when it needs the boss; recovers from drops, detects blocks |
| `lf send <name> <text>` | boss | messages an agent so babysit waits for the reply |
| `lf task recover [--apply]` / `lf task resume <ID>` | boss | inspect/reconcile metadata; explicitly resume only a lost worker in its existing checkout |
| `lf task takeover` | boss | a Boss that replaces a lost one takes its unfinished tasks and undelivered reports; refused while that Boss is live |
| `lf task adopt <branch> --worktree <path> --owns <path>... --brief <file>` | boss | register a branch whose worktree exists and whose worker is gone as a lost task, without starting anything; `resume` then puts a worker into it |
| `lf team-down [--keep-dev]` | boss | stops the merger and optionally keeps the dev server running |

## Help and project rules

One program, `lf`, written in Rust (`lexa-flow` is the same command under its full name). It finds the project from the current git folder. `lf help` lists the commands and `lf <command> --help` explains one: arguments, who runs it, exit codes. The agents on the team read that help themselves.

| Command | Who runs it | What it does |
| --- | --- | --- |
| `lf playbook [boss\|tasks\|config]` | anyone | prints the boss's playbook, the task contract or the config template |
| `lf roles [name]` | anyone | lists or prints role templates |
| `lf hints [show\|copy\|diff\|reset]` | boss | hints by kind of project, and this project's own edited copies |
| `lf lessons [add\|rm]` | boss | what earlier tasks taught; workers and reviewers get the list |
| `lf layout` | the tool itself | reads and edits the Herdr app layout, with backups |
