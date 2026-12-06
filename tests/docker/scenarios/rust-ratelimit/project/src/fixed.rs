use crate::Limiter;

/// At most `limit` events in each window of `window_ms`, windows aligned to multiples of `window_ms`.
pub struct FixedWindow {
    limit: u32,
    window_ms: u64,
    window: u64,
    used: u32,
}

impl FixedWindow {
    pub fn new(limit: u32, window_ms: u64) -> Self {
        Self { limit, window_ms: window_ms.max(1), window: 0, used: 0 }
    }
}

impl Limiter for FixedWindow {
    fn allow(&mut self, now_ms: u64) -> bool {
        let window = now_ms / self.window_ms;
        if window != self.window {
            self.window = window;
            self.used = 0;
        }
        if self.used < self.limit {
            self.used += 1;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_up_to_the_limit_per_window() {
        let mut l = FixedWindow::new(2, 1000);
        assert!(l.allow(0));
        assert!(l.allow(10));
        assert!(!l.allow(999));
        assert!(l.allow(1000));
    }
}
