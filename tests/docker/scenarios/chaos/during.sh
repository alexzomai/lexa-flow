# A worker, the merger and the Boss each die once, at a bad moment.
. "$(dirname "$0")/../lib.sh"
until_tasks working; w=$(terminal_of working); sleep 50
say "killing the worker $w"; inbox hc kill "$w"
until_tasks merging; sleep 4
say "killing the merger"; inbox hc kill toy-merger
until_tasks merged; sleep 20
say "killing the Boss and starting a new one"
inbox hc kill boss; sleep 2; inbox hc rm boss
"$RUN" boss "$(dirname "$0")/request-continue.md"
