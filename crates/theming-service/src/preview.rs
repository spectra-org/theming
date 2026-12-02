//! When a theme.json change reaches the apps. A pick (or Esc, which puts
//! the picked colours back) goes out at once. The picker's preview waits until
//! the selection rested `preview_delay_ms`; the slow targets (`targets::SLOW`)
//! wait three times that, or for the pick with `preview = "fast"`. A newer
//! change replaces what was pending, so a burst of moves never queues up.

use std::time::{Duration, Instant};

use spectra_theming_core::config::Preview;

/// Which targets a pass renders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pass {
    All,
    Quick,
    Slow,
}

impl Pass {
    pub fn takes(self, target: &str) -> bool {
        let slow = spectra_theming_core::targets::slow(target);
        match self {
            Pass::All => true,
            Pass::Quick => !slow,
            Pass::Slow => slow,
        }
    }
}

/// The slow targets wait this many times the delay.
const SLOW_FACTOR: u32 = 3;

#[derive(Default)]
pub struct Plan {
    quick_at: Option<Instant>,
    slow_at: Option<Instant>,
    now: bool,
}

impl Plan {
    /// theme.json changed; `preview`: it holds the picker's preview.
    pub fn changed(&mut self, at: Instant, preview: bool, mode: Preview, delay: Duration) {
        *self = Plan::default();
        if !preview {
            self.now = true;
            return;
        }
        match mode {
            Preview::None => {}
            Preview::Fast => self.quick_at = Some(at + delay),
            Preview::All => {
                self.quick_at = Some(at + delay);
                self.slow_at = Some(at + delay * SLOW_FACTOR);
            }
        }
    }

    /// The pass due at `at`, if any (taken: it is not due again).
    pub fn due(&mut self, at: Instant) -> Option<Pass> {
        if std::mem::take(&mut self.now) {
            return Some(Pass::All);
        }
        let quick = self.quick_at.is_some_and(|t| t <= at);
        let slow = self.slow_at.is_some_and(|t| t <= at);
        if quick {
            self.quick_at = None;
        }
        if slow {
            self.slow_at = None;
        }
        match (quick, slow) {
            (true, true) => Some(Pass::All),
            (true, false) => Some(Pass::Quick),
            (false, true) => Some(Pass::Slow),
            (false, false) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const D: Duration = Duration::from_millis(300);

    #[test]
    fn a_pick_goes_out_at_once() {
        let t = Instant::now();
        let mut p = Plan::default();
        p.changed(t, false, Preview::All, D);
        assert_eq!(p.due(t), Some(Pass::All));
        assert_eq!(p.due(t + D * 10), None, "once");
    }

    #[test]
    fn a_preview_waits_for_the_rest_then_quick_then_slow() {
        let t = Instant::now();
        let mut p = Plan::default();
        p.changed(t, true, Preview::All, D);
        assert_eq!(p.due(t + D / 2), None);
        assert_eq!(p.due(t + D), Some(Pass::Quick));
        assert_eq!(p.due(t + D * 2), None);
        assert_eq!(p.due(t + D * 3), Some(Pass::Slow));
        assert_eq!(p.due(t + D * 9), None);
    }

    #[test]
    fn moving_on_replaces_what_was_pending() {
        let t = Instant::now();
        let mut p = Plan::default();
        p.changed(t, true, Preview::All, D);
        // Moved again before the rest: nothing went out, the clock restarts.
        p.changed(t + D / 2, true, Preview::All, D);
        assert_eq!(p.due(t + D), None);
        assert_eq!(p.due(t + D / 2 + D), Some(Pass::Quick));
        // A pick while the slow pass waits: everything at once, no slow pass after.
        p.changed(t + D * 2, false, Preview::All, D);
        assert_eq!(p.due(t + D * 2), Some(Pass::All));
        assert_eq!(p.due(t + D * 9), None);
    }

    #[test]
    fn fast_leaves_the_slow_targets_to_the_pick_and_none_everything() {
        let t = Instant::now();
        let mut p = Plan::default();
        p.changed(t, true, Preview::Fast, D);
        assert_eq!(p.due(t + D), Some(Pass::Quick));
        assert_eq!(p.due(t + D * 9), None);
        p.changed(t, true, Preview::None, D);
        assert_eq!(p.due(t + D * 9), None);
        assert!(Pass::Quick.takes("kitty") && !Pass::Quick.takes("zen-web"));
        assert!(Pass::Slow.takes("gtk") && !Pass::Slow.takes("hyprland"));
    }
}
