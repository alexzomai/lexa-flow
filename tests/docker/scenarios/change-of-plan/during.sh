# The user changes their mind while the team works.
. "$(dirname "$0")/../lib.sh"
until_tasks working; sleep 100
say "the user changes the plan"
inbox hc send --force boss "Message from the user: change of plan. Drop item 3 (snapshots) completely: do not build it; if a task for it exists, stop it and throw its work away. Instead add a small item: keys(prefix='', now=0) returns the live keys of the store (or of a namespace view) sorted. Everything else stays. Say in RESULT.md how you handled this change with the tool."
