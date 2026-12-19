//! Per-command help. Agents read this instead of the source, so every entry says who runs the
//! command, what it changes and what its exit codes mean.

pub fn of(cmd: &str) -> Option<&'static str> {
    Some(match cmd {
        "boss" => "lf boss <request>
User. Start a new independent <PREFIX>boss terminal in the main checkout with the request and a
pointer to `lf playbook`. Uses BOSS_HARNESS, BOSS_MODEL and BOSS_CMD; does not change a running session.
Alternatively ask your current agent to read `lf playbook`. Exit 0: started. Exit 1: empty request,
already live (`lf send <name> <request>`), invalid selection, untrusted config or startup failure.",
        "archive-check" => "lf archive-check <change>
Merger. Read-only, immediately before each user-confirmed archive, in merge order.
Checks the clean main checkout on BASE, an active local change with at least one task and
all tasks complete (`openspec list --json`), and `openspec validate <change> --type change --strict`.
Exit 0: READY to try the archive, not permission to archive or a guarantee the deltas apply.
Exit 1: a check failed, the CLI is unavailable or the arguments are wrong. Stop and report the reason.",
        "status" => "lf status
Boss. Read-only summary: config, which program plays each role (`Agents:`), the kind of project and its
hints (`Kind:`), the lessons kept from earlier tasks (`Lessons:`), the slicing depth, files in .lexa-flow
that are not committed yet (`Project files:`), project terminals, branches in work with their verdicts,
open tasks and open features one per line (finished ones are counted; the JSON is in `lf task list` and
`lf feature list`), worktrees, branches not merged into BASE, OpenSpec changes (warning if
`openspec list` is unavailable or fails), unpushed commits.
Use it after a restart or context compaction instead of relying on memory.
Agents shows static defaults, not the result of an optional lf_select_agent function. Set
AGENT_HARNESS and AGENT_MODEL or configure each role separately (`lf playbook config`).
Codex and OpenCode resolve gpt-<family>-latest (astra, sol, terra, luna) at launch, after
lf_select_agent. An unavailable alias exits 1; refresh the catalog or specify an exact ID.
New launches require a harness or command. Failed selection exits 1 before starting the agent.
Lines that start with `warning:` name what needs you: an agent program of the config that is not
installed (a wrong flag shows only when the program starts), a WT_SETUP script that is not in the
repository, stray files in the main checkout (no
merge into BASE happens until it is clean), tasks whose Boss is gone (`lf task takeover`), hints or lessons that grew too long.",
        "team-up" => "lf team-up
Boss. Starts the merger (MERGE_TAB tab) and the dev server (DEV_TAB tab) in the Boss's app space.
Live terminals are left alone, so it is safe to rerun; a recreated one takes the old one's place.
A merger or a dev server whose program ends right after it starts (a busy port, a wrong option) is an
error, exit code 1, with what it printed; `lf restart-dev` checks the dev server the same way.",
        "team-down" => "lf team-down [--force] [--keep-dev]
Boss, when the work is finished and the terminals should go. Stops and removes the merger and the dev
server; `team-up` starts them again. Refuses while the merger is working, unless --force.
--keep-dev removes only the merger and leaves the dev server showing the result.
Workers are not touched (cleanup-worker); the watchdog is stopped with `lf watch --stop`.",
        "restart-dev" => "lf restart-dev
Boss. Restarts the DEV_CMD dev server in the same place in the layout (after a merge into BASE).",
        "watch" => "lf watch [minutes]
lf watch --once
lf watch --stop      stops this project's running watchdog (it ends with exit 0)
Boss. Watchdog. Run it in the background; it checks the project every N minutes (10) and exits 0 with a
report only when it finds a problem it has not reported yet. Handle it, then start watch again.
--once prints every current problem now (\"all fine\" if none).
Problems: an agent gone, blocked or in error; a verdict the worker has not picked up; a worker idle
10+ minutes; a merge that did not finish; an agent \"working\" with an unchanged screen for 3 checks in a row
(30 minutes at the default interval).",
        "babysit" => "lf babysit <terminal> [lines]
Boss, in the background. Watches an agent and ends when it needs you, with the tail of its screen
(40 lines by default). Resumes the agent after a dropped API connection and waits out usage limits.
A worker of a task is watched for the whole task: start it once, after `lf task start`. A turn that
ended with a report you received is not news (the `LEXA REPORT` message is), so babysit says nothing
and goes on to the worker's next turn; `lf review-ok` and `lf send` do not end it.
Any other agent (the merger, a reviewer, a worker without a task): it ends when the turn ends.
One babysit per agent: a newer `lf babysit` of the same agent ends the older one with one line
(`replaced — …`) and exit code 4, and `--babysit` of `review-ok` and `send` starts none when one runs.
Exit codes:
  0  a turn ended and nobody told you what it did (no report, a report that did not reach you, only
     a progress report): read the tail. Or the worker was cleaned up: one line, nothing to do.
  2  the agent is BLOCKED on a permission or a question: read the screen, approve only what is
     clearly inside the task, otherwise ask the user.
  1  gave up: the agent is gone, or too many retries.
  4  replaced by a newer babysit: nothing to read or do, the newer one reports.",
        "send" => "lf send [--babysit] <terminal> <text>
Boss. Sends a message to an agent and records it so `babysit` waits for the reply turn.
--babysit then watches the agent like `lf babysit` (exit codes 0/1/2/4; run it in the background),
unless a babysit already watches it: then it says so and returns at once.
When the agent is still working (a report arrives before its turn is over), waits up to 2 minutes for
the turn to end and sends then. Refuses (exit 1, nothing sent) when the terminal is not live or is
still working after that: send it again later.",
        "feature" => "lf feature add <feature>
lf feature list
lf feature check <feature>
lf feature merge [--wait] <feature>
lf feature cleanup [--abandon] <feature>
Boss. A feature too big for one review is built as small slices on an integration branch.
  add      branch <feature> from BASE in its own worktree (COPY and WT_SETUP applied). No agent works there:
           slices (`task add --into <feature>`) fork from it and the merger merges them back into it.
  list     JSON: every feature, its slices with state and size, and READY / NOT READY with the reason.
           `worktree` is null once the integration worktree is gone (after cleanup).
  check    prints `READY — …` (exit 0) or `NOT READY — <reason>` (exit 1). Ready means: at least one merged
           slice, none unfinished, clean integration worktree, and a clean main checkout (where it is merged).
  merge    sends a READY feature to the merger: <feature> -> BASE. No second review of the whole diff.
           --wait (run it in the background) waits for the merger to finish, checks included, and prints
           `MERGED: …` (exit 0) or `NOT MERGED — <reason>` (exit 1).
  cleanup  removes the integration worktree and branch. Needs the feature merged into BASE and its slices
           cleaned up; --abandon drops an unmerged feature and is only for when the user agreed.",
        "task" => "lf task add --branch B --name TERMINAL --brief FILE --owns PATH... [--into FEATURE] [--depends-on ID...] [--owner T]
lf task start <ID> | schedule | list | show <ID> | features
lf task report <ID> --state <state> --file <report.md>
lf task accept <ID>
lf task recover [--apply] | takeover | resume <ID> | adopt <branch> --owns PATH... [--brief FILE]
lf task adopt <branch> --worktree PATH --owns PATH... --brief FILE [--port N] [--name TERMINAL] [--into FEATURE]
lf task scope <ID> --owns PATH... | brief <ID> --file FILE | cancel <ID> | deliver [--retry-uncertain]
lf task depend <ID> --on ID... | depend <ID> --on-nothing
Durable task registry. Output is JSON. <ID> is T0001…, or a branch name (its newest task).
  add       Boss. Records a task; nothing starts. --name is the worker's whole terminal name: PREFIX is
            not added to it, so write it yourself (toy-api). --quiet prints only the new ID (for --depends-on
            and `task start`) instead of the task. --owns are literal repo-relative paths (`.` = whole repo).
            --into makes it a slice of an open feature: forked from and merged into that branch.
  list, show  `worktree` is null for a finished task whose worktree is gone (after cleanup).
            `history` (every event of the task) is printed by `show` only; the other commands
            give its length as `events`.
  start     Boss. Prints a JSON list: the named task (launched, or left queued with the reason) and any
            other task this call launched. `schedule` lists every queued task with its reason; the other subcommands print one object, `list` a list of short entries without
            history, `show` the whole task.
            Queues the task and dispatches what can run: dependencies accepted, a free slot
            (MAX_PARALLEL_WORKERS), no ownership overlap with an active task. `schedule` dispatches the queue.
            Every launch (also one made by `accept` or `schedule`) carries `next`: the `lf babysit <worker>`
            to run in the background, once, for that worker's whole task.
  report    Worker, from its own terminal. States: progress, ready_for_review, question, blocked, failed,
            approved, changes_requested. ready/approved need a clean checkout and changes only inside --owns;
            approved also needs an APPROVED verdict for HEAD. Saves the report, notifies the Boss, returns the size.
            After a review round the Boss's copy of a ready report also lists the earlier verdicts
            (`Review rounds so far`), for it to read as a set before it allows another round.
  accept    Boss, after the merger said MERGED. Verifies the approved SHA is really in the task's base,
            marks it merged and starts queued tasks that depended on it.
  recover   Boss. Read-only plan against live terminals; --apply reconciles metadata, launches nothing.
  takeover  A Boss that replaces a lost one, from its own terminal. Every unfinished task of the Boss
            that is gone becomes yours, and the reports it never got are sent to you. Until then
            start, accept, scope, brief and cancel refuse you (exit 1): they are for the recorded
            owner. Refused (exit 1, nothing changed) while that Boss's terminal is still a live
            program: one Boss runs a team; end it first (hc kill <address>). `lf status` warns when
            tasks belong to a Boss that is gone.
  resume    Boss. A new worker in a lost task's existing checkout; never when a worker is still live.
            The new worker can report ready_for_review again with the same evidence and SHA.
  adopt     Boss. Registers a worker started before durable tasks, without touching it.
            With --worktree: registers an orphan, a branch whose worktree exists and whose worker is gone
            (work begun before lf was installed, or a closed worker with no record left). Nothing starts:
            the task is recorded as `lost`, owned by you, with that checkout and a port (--port, or a free
            one from WORKER_PORTS); it holds its --owns paths and a slot until `task resume <ID>` starts a
            worker there (no COPY or WT_SETUP again, commits and uncommitted files kept) or `task cancel`.
            --brief says what the branch is for; the resumed worker starts from it. Refused (exit 1) when
            the path is not a worktree of this repository, is the main checkout or holds another branch;
            when a live agent works on the branch or in that folder; when the branch already changed files
            outside --owns (they are listed); when an unfinished task owns the same paths or the port.
            A branch without a worktree gets one first: git worktree add <path> <branch>.
            The worker's terminal is --name (default w-<branch>); `task scope <ID> --owns ...` changes the paths later.
  brief     Boss. Replaces the brief of a task that is not finished. For a task that has not started
            that is all. A started worker began with the earlier text and is not told (the answer
            has a `note` then): say what changed with `lf send`; the reviewer of a slice and a
            resumed worker read the new brief.
  scope     Boss. Replaces the whole list of owned paths (name the ones to keep too). Refused when the
            new list overlaps another active task.
  cancel    Boss. Metadata only; refuses while the worker or its reviewer is live. Tasks that depended
            on it never start: the answer lists them (`dependants`); cancel them too or `depend` them.
  depend    Boss. Replaces what a task that has not started (todo or queued) waits for: --on ID...
            (each merges into the same branch, is not cancelled and does not itself wait for this
            task), or --on-nothing. A queued task with nothing left to wait for starts at once;
            `queue` in the answer says what started. Refused (exit 1) for a started task.
`lf playbook tasks` prints the full contract.",
        "mkworker" => "lf mkworker <branch> <terminal-name> <task-file>
Boss. Direct launch of one worker: worktree from BASE, COPY, WT_SETUP, a free port, the worker in its own
app space as a native child of the Boss. Registers a task owning the whole repository; if a slot or
ownership is taken, the task is queued instead and the command fails with its ID.
Prefer `task add` + `task start`: explicit ownership, dependencies and slices.",
        "review-ok" => "lf review-ok [--force] [--fresh] [--babysit] <branch> [note]
Boss. Allows one review of the branch's current HEAD and tells the worker to start it. If the worker
is still finishing its turn, waits for it (up to 2 minutes).
A review that ended without a verdict (the reviewer crashed or could not start) is not a round: its
retry keeps the round number.
The note goes to the worker and into the prompt of this and every later reviewer of the branch: use it
to pin how the task is to be read (\"an empty description is allowed\"). Notes add up: a later note
does not replace an earlier one, so write only what is new. The merger gets them with the merge.
--fresh makes this round start with a new reviewer even when the one of the round before could go on
(REVIEWER_KEEP_ROUNDS above 1): a second opinion.
--babysit then watches the worker like `lf babysit <worker>` (exit codes 0/1/2/4; run it in the
background), unless a babysit already watches it: then it says so and returns at once.
Exit code 1 with `allowed and recorded … but <worker> was not told`: the worker was busy for 2 minutes
or is gone. The allowance stands; send the worker the one line the error gives, do not run review-ok again.
Exit code 3: this would exceed MAX_REVIEW_ROUNDS; the earlier verdicts are printed. Tell the user what keeps
failing and what will be different in this round; --force only after they agree, and with that
answer as the note: a round past the limit without a note is refused (exit 1). The note is kept with
the branch (`round N (allowed past the limit of M): …`) and goes to the worker, the reviewer and the merger.",
        "review" => "lf review [branch]
Worker, in its own worktree (the branch defaults to the worktree's). The first round starts a reviewer in
a pane to the right, as a native child of the worker. A later round starts a new reviewer in its place.
With REVIEWER_KEEP_ROUNDS above 1 (default 1) the reviewer of the round before gets the task in its
terminal instead, when it is live, not busy and finished its last round; a new one replaces it when it is
not, when it has served that many rounds in a row, or after `review-ok --fresh`. The output says which
happened and why.
Only for the exact HEAD the Boss allowed with review-ok, and once per allowance.
A reviewer whose program ends right after it starts (a wrong REVIEWER_CMD) is an error, exit code 1,
with what it printed: the round and the allowance are not used up. The same when hc refuses the
terminal: the error carries hc's reason. The reviewer's terminal is <PREFIX>review-<branch>, shortened
and cleaned when the branch name is longer or holds what a terminal name cannot.
Set REVIEWER_HARNESS and REVIEWER_MODEL or use REVIEWER_CMD with {model}, {reviews} and {prompt}.
See `lf playbook config` for CLI conventions. An invalid selection exits 1 without consuming the
allowance. A different command, model or harness starts a fresh reviewer even within KEEP_ROUNDS.
Report: <reviews>/review-<branch>.md; earlier rounds are kept as review-<branch>.<sha>.md. From the second
round on the reviewer gets those reports and the diff since the last reviewed commit: it repeats what
failed first, then goes through the rest of the task. A reviewer tests the result by using it (browser,
requests, commands, the project's checks); it does not review the code or ask for tests. The task also names the branch's port, for a review that needs the
running app: the reviewer uses the worker's instance there or starts its own on that port.
Next: `lf wait-review` in the background.",
        "wait-review" => "lf wait-review [branch]
Worker, in the background after `review`. Waits for the report's verdict line for the reviewed HEAD
(not for the reviewer's status), up to 90 minutes.
Exit codes: 0 verdict written (prints it and the report path); 2 the reviewer is blocked (prints its
screen); 1 the reviewer died, stopped without a verdict, or timed out. On 1 or 2 report to the Boss.",
        "verdict" => "lf verdict <branch>
Anyone. May this branch be merged right now? Prints one line. The base is the branch's own target:
BASE, or its feature branch for a slice.
Exit codes: 0 APPROVED for the current HEAD; 3 STALE (the base changed the same files since the branch
forked: the worker merges the base in, then a new review); 4 CHANGES requested; 5 NONE (no report for
the current HEAD); 1 no such branch.",
        "merge" => "lf merge [--wait] <branch>
Boss. Hands an approved branch to the merger with a fresh merger context. Refuses unless `verdict` is
APPROVED for the current HEAD, the merger is live and idle, and the checkout it merges into is clean
(no uncommitted or untracked files: the merger refuses such a checkout, so this says it first).
A slice is merged into its feature branch in that feature's integration worktree.
--wait (run it in the background) waits until the merger has finished, its checks after the merge
included, and then lets git decide: `MERGED: …` (exit 0, with the merger's own line and its checks) or
`NOT MERGED — <reason>` (exit 1). With --wait a merge also waits its turn: when the merger is busy, or
another `merge --wait` is ahead, it starts after that one, so several approved branches can be handed
over at once. Without it, watch the
merger with `lf babysit <merger>`. After MERGED: `task accept`, then `cleanup-worker`.
`lf feature merge --wait <feature>` works the same way.",
        "cleanup-worker" => "lf cleanup-worker [--abandon] <branch> [terminal-name]
The worker's terminal is the one recorded for the branch; a name, if given, must match it.
Boss. Removes a worker: its dev server, terminal, reviewer, app space, worktree and branch. Every check
runs before anything is deleted: merged into its base, clean worktree, task accepted, no new variables in
its .env files. --abandon throws unmerged work away and is only for when the user agreed.",
        "layout" => "lf layout show
lf layout find-tab SPACE NAME | add-tab SPACE NAME SPEC | add-space FOLDER TAB SPEC
lf layout rm-folder PATH | swap OLD NEW | add-right OLD NEW
Reads and edits the Herdr app layout document, backing it up before every write (last 20 kept).
SPEC: terminals in a row separated by commas, rows by '/', e.g. \"t33,t32/t10\". The other commands
call this themselves; use it directly only to repair a layout.",
        "playbook" => "lf playbook [boss|tasks|config]
Anyone. Prints instructions that ship with this build, so they always match its commands:
  boss    (default) the feature boss's playbook: how to raise the team, slice a feature, run the cycle
  tasks   the durable task and feature contract
  config  the per-project config template for <repository>/.lexa-flow/config.env
The boss playbook is long: redirect it to a file and read the whole file.",
        "install-skill" => "lf install-skill [--force] [--remove] [--link-claude] [project|agents|DIR]
User or setup. The program is installed once per machine and does nothing until it is called.
The skill decides where an agent offers the feature boss role. It is a short SKILL.md that tells
the agent to run `lf playbook`:
  project  (default) <this repository>/.agents/skills/lexa-flow/: this project only. Ignored by git
           locally, so it is not committed and workers' worktrees do not get it.
  agents   ~/.agents/skills/lexa-flow/: every project of this user
  claude   legacy direct install in ~/.claude/skills/lexa-flow/
  DIR      any other skills directory, e.g. <repository>/.agents/skills/lexa-flow
Setup agent: decide from the Boss's skill discovery paths. Only if it needs .claude/skills instead
of .agents/skills, add --link-claude (project or agents). Creates a relative link in the same scope.
--remove also removes the matching link. Exit 1 for invalid arguments, conflicting links/directories,
or a foreign SKILL.md without --force. Existing links and conflicting directories are never replaced.",
        "lessons" => "lf lessons [list]
lf lessons add [--task <ID or branch>] <text>
lf lessons rm <number>
Boss. Lessons are what earlier tasks of this project taught: where a solved problem's solution lives,
an approach that did not work and why, a quirk of the project that cost a review round. Every worker
gets them at the end of its rules, so it does not solve a solved problem again; its reviewer gets them too.
  list   (default) the lessons with their numbers
  add    keeps one: one or two sentences (at most 400 characters) that name the path or the condition.
         --task records where it came from. The same text twice is kept once. Add it after the branch
         is merged or the user decided, not from a review finding that may still be overturned.
  rm     removes one by its number: it no longer holds, or the code, a test or the docs now say it
They live in the repository, in .lexa-flow/lessons.md (LESSONS_FILE), one `- ` line each; the file may be
edited by hand and is committed with the project. A file over MAX_LESSONS_KB (default 4) is reported here, by `lf status` and at a
worker's start, and is still used. Lessons never make a command refuse.
`lf cleanup-worker` and `lf feature cleanup` remind you when a branch took several review rounds.",
        "trust" => "lf trust [--show]
User or Boss. The project's config (<repository>/.lexa-flow/config.env, and this machine's
.lexa-flow/local/config.env) is bash that lf executes, and a clone, a pull or a merge can change it.
lf therefore runs a config file only when its exact text was approved on this machine; until then
every command but help, playbook, install-skill, roles and trust refuses (exit 1) and runs nothing.
  lf trust --show   what is waiting: the whole file if it was never approved, else the changed lines
  lf trust          approve the files as they are now
Approve a change you made yourself or one the user agreed to. A change that came with a merge or a
pull is shown to the user first. The approved copies are kept in ~/.config/lexa-flow/trusted/, outside
the repository, so nothing in the repository can approve itself.",
        "hints" => "lf hints [list]
lf hints show [kind...]
lf hints copy <kind>
lf hints diff <kind>
lf hints reset <kind>
Boss. Hints by kind of project: suggestions about building, checking and reviewing a web app, a CLI,
a library and so on. They never make a command refuse. PROJECT_KIND in the config names the project's
kinds; a worker and a reviewer then get their own part at the end of their rules.
  list   the project's kinds with size and source, a warning for a file over MAX_HINT_KB, the other kinds
  show   the full text for the project's kinds, or for the kinds named
  copy   writes an editable copy for this project only: <repository>/.lexa-flow/hints/<kind>.md
         (committed with the project)
         stdout is that path alone (also when the copy already exists); the explanation goes to stderr
  diff   what the project's copy changes
  reset  removes the project's copy
A kind's text is the project's copy, else ~/.config/lexa-flow/hints/<kind>.md (your own, for every
project; also how a new kind is added), else the text built into the program.
A file with `## Boss`, `## Worker`, `## Reviewer` sections gives each role its section; without them
the whole file goes to everyone.",
        "roles" => "lf roles [name]
Lists the built-in role templates, or prints one (`lf roles worker` or `worker.md`). To change a role for every project, save an edited
copy under the same name in ~/.config/lexa-flow/roles/ (or $LEXA_FLOW_ROLES). For one project, use
its .lexa-flow/notes.md instead.",
        _ => return None,
    })
}

/// `lf task add --help`: the usage lines that name the subcommand and its own paragraph, when the
/// command's help is laid out as `  name[, name]  text` blocks. None: print the whole help.
pub fn of_sub(cmd: &str, sub: &str) -> Option<String> {
    let text = of(cmd)?;
    let lines: Vec<&str> = text.lines().collect();
    let names = |l: &str| -> Option<Vec<String>> {
        let rest = l.strip_prefix("  ").filter(|r| r.starts_with(|c: char| c.is_ascii_lowercase()))?;
        let head = rest.split("  ").next()?.split(". ").next()?;
        let list: Vec<String> = head.split(", ").map(|n| n.trim().to_string()).collect();
        list.iter().all(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_lowercase() || c == '-')).then_some(list)
    };
    let start = lines.iter().position(|l| names(l).is_some_and(|n| n.iter().any(|x| x == sub)))?;
    let end = lines[start + 1..].iter().position(|l| names(l).is_some()).map_or(lines.len(), |i| start + 1 + i);
    let first = lines.iter().position(|l| names(l).is_some()).unwrap_or(0);
    let word = |l: &str| l.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).any(|w| w == sub);
    let mut out: Vec<&str> = lines[..first].iter().filter(|l| l.starts_with("lf ") && word(l)).copied().collect();
    out.extend(&lines[start..end]);
    Some(format!("{}\n(the whole text: lf {cmd} --help)", out.join("\n")))
}
