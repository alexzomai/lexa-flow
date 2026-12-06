# ratelimit

Rate limiters as a small Rust library, no dependencies. Time is always passed in (milliseconds as `u64`), never read from the system clock.

- Checks, run before every commit: `cargo test -q` and `cargo clippy -q --all-targets -- -D warnings` if clippy is installed.
- One limiter per module, re-exported from `src/lib.rs`. Every limiter implements the `Limiter` trait.
- No `unwrap` outside tests. No `unsafe`.
- Commits: short imperative subject, no trailers.
