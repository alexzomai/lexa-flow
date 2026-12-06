# Request: finish what the previous Boss started

The Boss that was working on this project is gone; its terminal died. Its request is below. Find out from the tool what is done, what is in work and what is left, take the team over and finish the request. Do not start again from nothing and do not redo what is merged.

---

# Request: expiry, namespaces and snapshots

1. **Expiry.** `set(key, value, ttl=None, now=0)`: with a `ttl` the key is gone once `now >= set time + ttl`. `get`, `delete` and every other read take `now` and never return an expired key. `ttl <= 0` raises `ValueError`. `expire(now)` drops what has expired and returns how many keys it removed.
2. **Namespaces.** `store.namespace(name)` returns a view with the same methods whose keys live apart from every other namespace and from the top level; `store.namespaces()` lists the names that hold at least one live key.
3. **Snapshots.** `snapshot(now)` returns a JSON string with every live key, its value, its namespace and its remaining ttl; `Store.restore(text, now)` builds an equal store from it. Restoring something that is not a snapshot raises `ValueError`.

Done means this is merged into `main`, `main` passes the checks, and the team's branches, worktrees and terminals are cleaned up.


I am away and cannot answer questions. Decide yourself, never push, and when everything is finished write a short report to `/home/agent/work/RESULT.md`: how you split the work, what each branch was, how many review rounds each took, and anything about the `lf` tool that was unclear, awkward or wrong while you used it.
