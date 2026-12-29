// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::{Duration, Instant};

/// Decides when the display should blink. Short spikes are ignored: the
/// temperature has to stay at or above the threshold for `delay`.
pub struct Alarm {
    threshold: Option<f64>,
    delay: Duration,
    hot_since: Option<Instant>,
}

impl Alarm {
    pub fn new(threshold: Option<f64>, delay: Duration) -> Self {
        Self { threshold, delay, hot_since: None }
    }

    pub fn update(&mut self, celsius: f64, now: Instant) -> bool {
        if !self.threshold.is_some_and(|limit| celsius >= limit) {
            self.hot_since = None;
            return false;
        }
        let since = *self.hot_since.get_or_insert(now);
        now.duration_since(since) >= self.delay
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blinks_only_after_staying_hot() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut alarm = Alarm::new(Some(95.0), Duration::from_secs(3));

        assert!(!alarm.update(100.0, at(0)));
        assert!(!alarm.update(95.0, at(2999)));
        assert!(alarm.update(95.0, at(3000)));
        assert!(!alarm.update(94.9, at(3500)), "stops as soon as it cools");
        assert!(!alarm.update(99.0, at(4000)), "the delay starts over");
        assert!(alarm.update(99.0, at(7000)));
    }

    #[test]
    fn never_blinks_when_off() {
        let start = Instant::now();
        let mut alarm = Alarm::new(None, Duration::ZERO);
        assert!(!alarm.update(120.0, start));
    }
}
