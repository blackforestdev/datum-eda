use super::Runtime;
use datum_gui_protocol::RecentOpenState;
use std::time::{Duration, Instant};

/// Deadlines are relative to activation. Reduced motion wakes only when the
/// visible text changes, including the first reveal after the grace period.
fn next_sample(elapsed: Duration, reduced: bool) -> Duration {
    if elapsed < RecentOpenState::GRACE {
        RecentOpenState::GRACE
    } else if reduced {
        Duration::from_secs(elapsed.as_secs() + 1)
    } else {
        elapsed + Duration::from_millis(33)
    }
}

impl Runtime {
    pub(super) fn advance_recent_open_feedback(&mut self, now: Instant) -> (bool, Option<Instant>) {
        let ui = &mut self.session.workspace_mut().ui;
        let reduced = ui.global_preferences.reduced_motion;
        let Some(RecentOpenState::Opening {
            started, elapsed, ..
        }) = &mut ui.recent_open
        else {
            return (false, None);
        };
        let due = *started + next_sample(*elapsed, reduced);
        if now < due {
            return (false, Some(due));
        }
        let first_visible = *elapsed < RecentOpenState::GRACE;
        *elapsed = now.saturating_duration_since(*started);
        let next = *started + next_sample(*elapsed, reduced);
        self.renderer.render_session_mut().composition_changed();
        if first_visible {
            self.refresh_global_preferences_accessibility();
        }
        (true, Some(next))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recent_open_deadlines_follow_grace_then_motion_preference() {
        let ms = Duration::from_millis;
        for reduced in [true, false] {
            assert_eq!(next_sample(ms(0), reduced), ms(200));
        }
        assert_eq!(next_sample(ms(200), false), ms(233));
        assert_eq!(next_sample(ms(200), true), ms(1000));
        assert_eq!(next_sample(ms(10499), true), ms(11000));
    }
}
