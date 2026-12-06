# Helpers for a scenario's during.sh. It runs on the host with RUN (run.sh), BOX and LEXA_SCENARIO set.
TASKS=$BOX/home/work/toy/.lexa-flow/local/tasks/tasks.json
say() { echo "$(date +%T) during: $*"; }
# tasks <state>: how many tasks are in that state now.
tasks() { python3 -c "
import json, sys
try: print(sum(t['state'] == sys.argv[2] for t in json.load(open(sys.argv[1]))['tasks'].values()))
except Exception: print(0)" "$TASKS" "$1"; }
# terminal_of <state>: the terminal of the first task in that state, or nothing.
terminal_of() { python3 -c "
import json, sys
try: print(next((t.get('terminal') or '' for t in json.load(open(sys.argv[1]))['tasks'].values() if t['state'] == sys.argv[2] and t.get('terminal')), ''))
except Exception: print('')" "$TASKS" "$1"; }
# until_tasks <state> [at least, default 1]: waits up to 40 minutes.
until_tasks() { for _ in $(seq 1 480); do [ "$(tasks "$1")" -ge "${2:-1}" ] && return 0; sleep 5; done; return 1; }
inbox() { "$RUN" sh "$@"; }
