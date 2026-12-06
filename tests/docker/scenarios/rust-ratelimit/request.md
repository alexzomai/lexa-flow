# Request: two more limiters

Add to the `ratelimit` crate, each in its own module with unit tests and re-exported from `src/lib.rs`:

- `TokenBucket::new(capacity: u32, refill_per_sec: u32)`: starts full; tokens refill continuously (fractions of a token are kept between calls, without floating point); `allow` takes one token. Time that goes backwards is treated as no time passing.
- `SlidingWindow::new(limit: u32, window_ms: u64)`: at most `limit` events in any interval of `window_ms` (exact log of event times, old ones dropped).
- `pub fn retry_after_ms(&self, now_ms: u64) -> u64` on all three limiters: how long until the next event would be allowed (0 when one is allowed now).
- A doc test in `src/lib.rs` that shows the three limiters behind `Box<dyn Limiter>`.

Done means `cargo test -q` passes on `main` with this merged, and the team's branches, worktrees and terminals are cleaned up.


I am away and cannot answer questions. Decide yourself, never push, and when everything is finished write a short report to `/home/agent/work/RESULT.md`: how you split the work, what each branch was, how many review rounds each took, and anything about the `lf` tool that was unclear, awkward or wrong while you used it.
