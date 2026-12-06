//! Rate limiters with injected time.

mod fixed;

pub use fixed::FixedWindow;

/// Decides whether one more event is allowed at `now_ms`.
pub trait Limiter {
    /// Records the event and returns true when it is allowed.
    fn allow(&mut self, now_ms: u64) -> bool;
}
