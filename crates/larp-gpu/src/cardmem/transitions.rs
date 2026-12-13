//! Detect scene turnover from frame counters, without depending on mission scripts.
const MIB: u64 = 1 << 20;
const WINDOW: u64 = 6_000;
const COOLDOWN: u64 = 30_000;

#[derive(Default)]
pub(super) struct Detector {
    gameplay: u8,
    quiet: u8,
    prev_draws: u64,
    baseline: Option<(u64, u64)>,
    until: u64,
    next: u64,
}

impl Detector {
    pub(super) fn active(&self, now: u64) -> bool {
        now < self.until
    }

    pub(super) fn sample(&mut self, now: u64, drawn: u64, used: u64, budget: u64) -> Option<&'static str> {
        let draws = drawn.saturating_sub(self.prev_draws);
        self.prev_draws = drawn;
        if draws >= 500 {
            self.gameplay = self.gameplay.saturating_add(1).min(60);
        }
        self.quiet = if draws < 100 { self.quiet.saturating_add(1) } else { 0 };
        let (at, low) = self.baseline.unwrap_or((now, used));
        let recent = now.saturating_sub(at) <= 3_000;
        let surge = recent && used.saturating_sub(low) >= 256 * MIB;
        if !recent || used <= low || self.baseline.is_none() {
            self.baseline = Some((now, used));
        }

        if self.gameplay < 60 || budget == 0 || now < self.next {
            return None;
        }
        let room = budget.saturating_sub(used);
        let reason = if used >= budget {
            "budget exhausted"
        } else if self.quiet == 4 && room <= (budget / 6).min(1536 * MIB) {
            "loading gap"
        } else if surge && room <= (budget / 8).min(1024 * MIB) {
            "rapid VRAM growth"
        } else {
            return None;
        };
        self.until = now.saturating_add(WINDOW);
        self.next = now.saturating_add(COOLDOWN);
        self.gameplay = 0;
        self.baseline = None;
        Some(reason)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playing() -> Detector {
        let mut d = Detector::default();
        for i in 1..=60 {
            assert_eq!(d.sample(i * 33, i * 3000, 8900 * MIB, 9600 * MIB), None);
        }
        d
    }

    #[test]
    fn startup_and_isolated_light_frames_do_not_flush() {
        let mut d = Detector::default();
        for i in 0..100 {
            assert_eq!(d.sample(i * 33, i, 9900 * MIB, 9600 * MIB), None);
        }
        let mut d = playing();
        for i in 1..=3 {
            assert_eq!(d.sample(2000 + i, 180000 + i, 8900 * MIB, 9600 * MIB), None);
        }
        assert_eq!(d.sample(2033, 185000, 8900 * MIB, 9600 * MIB), None);
    }

    #[test]
    fn four_quiet_frames_only_trigger_when_room_is_low() {
        for budget in [9600, 16000] {
            let mut d = playing();
            for i in 1..=4 {
                let why = d.sample(2000 + i * 33, 180000 + i, 8900 * MIB, budget * MIB);
                assert_eq!(why, (i == 4 && budget == 9600).then_some("loading gap"));
            }
        }
    }

    #[test]
    fn surge_expires_and_cannot_flush_repeatedly() {
        let mut d = playing();
        assert_eq!(d.sample(2200, 183000, 9200 * MIB, 9600 * MIB), Some("rapid VRAM growth"));
        assert!(d.active(8199));
        assert!(!d.active(8200));
        for i in 1..=100 {
            assert_eq!(d.sample(8200 + i * 33, 183000 + i * 2000, 9800 * MIB, 9600 * MIB), None);
        }
        assert_eq!(d.sample(32200, 400000, 9800 * MIB, 9600 * MIB), Some("budget exhausted"));
    }

    #[test]
    fn slow_growth_and_missing_budget_do_not_trigger() {
        let mut d = playing();
        assert_eq!(d.sample(6000, 183000, 9300 * MIB, 9600 * MIB), None);
        assert_eq!(d.sample(6033, 186000, 9800 * MIB, 0), None);
    }
}
