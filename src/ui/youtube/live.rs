//! The local seekable window provides a lower bound on delay, not the broadcast
//! clock. Keep elapsed playback debt when a pause outlasts the cache.
use super::{Color32, PlayerStatus, RichText, Ui, fmt_secs};
use std::time::Instant;

#[derive(Default)]
pub(super) struct LiveClock {
    sample: Option<(Instant, f64)>,
    lag: f64,
    edge: Option<(Instant, f64)>,
    debt: f64,
    stalled: bool,
    user_delayed: bool,
    pub recover: bool,
    pub restart: bool,
}

impl LiveClock {
    pub fn needs_range(&self, now: Instant) -> bool {
        self.sample.is_some() && self.edge.is_none_or(|(last, _)| now.duration_since(last).as_secs() >= 1)
    }

    pub fn update(&mut self, now: Instant, status: &PlayerStatus, end: Option<f64>, margin: f64, dvr: Option<bool>) {
        if !status.active || status.idle || status.eof {
            self.sample = None;
            self.edge = None;
            return;
        }
        if self.sample.is_none() && (status.buffering || status.video_w == 0 && status.position == 0.0) {
            return;
        }
        if let Some((then, position)) = self.sample.replace((now, status.position)) {
            let delta = status.position - position;
            if delta < -1.0 || status.paused || status.speed < 0.99 {
                self.user_delayed = true;
            }
            self.debt = (self.debt + now.duration_since(then).as_secs_f64() - delta).max(0.0);
        }
        if self.edge.is_none_or(|(last, _)| now.duration_since(last).as_secs() >= 1) {
            self.edge = Some((now, end.unwrap_or(status.position)));
        }
        let buffered = self.edge.map_or(0.0, |(_, edge)| edge - status.position);
        self.lag = self.debt.max(buffered - margin);
        if status.paused {
            self.user_delayed = true;
            self.stalled = false;
        } else if status.buffering {
            self.stalled = !self.user_delayed && self.debt < 1.0 || self.stalled;
        } else {
            // Only jump automatically if DVR is explicitly disabled and the user
            // was watching live before the network stall.
            self.recover = self.stalled && !self.user_delayed && dvr == Some(false) && self.debt >= margin;
            self.stalled = false;
            if self.lag < 1.0 && status.speed >= 0.99 {
                self.user_delayed = false;
            }
        }
    }

    pub fn seek_target(&self, end: Option<f64>, position: f64) -> Option<f64> {
        // Stay inside the last complete range. Reopen HLS if the cache ran
        // dry or doesn't cover the time lost while paused.
        let end = end?;
        (end - position >= self.debt.max(2.0)).then_some(end - 0.5)
    }

    pub fn caught_up(&self, status: &PlayerStatus) -> bool {
        self.sample.is_some() && !status.paused && !status.buffering && self.lag < 1.0
    }

    pub fn label(&self, status: &PlayerStatus) -> String {
        if self.caught_up(status) {
            crate::tr!("yt-live-edge").to_owned()
        } else if self.lag >= 1.0 {
            format!("−{}  {}", fmt_secs(self.lag), crate::tr!("yt-go-live"))
        } else {
            crate::tr!("yt-go-live").to_owned()
        }
    }

    pub fn button(&mut self, ui: &mut Ui, status: &PlayerStatus) {
        let text = RichText::new(self.label(status)).strong().size(12.5);
        if self.caught_up(status) {
            ui.colored_label(Color32::from_rgb(255, 65, 65), text);
        } else if ui.add(egui::Button::new(text).frame(false)).clicked() {
            self.restart = true;
            ui.ctx().request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn only_recover_unintentional_non_dvr_stalls() {
        for (dvr, paused, expected) in [
            (None, false, false),
            (Some(true), false, false),
            (Some(false), true, false),
            (Some(false), false, true),
        ] {
            let mut clock = LiveClock::default();
            let mut s = PlayerStatus {
                active: true,
                paused: false,
                position: 30.0,
                ..Default::default()
            };
            let t = Instant::now();
            clock.update(t, &s, None, 4.0, dvr);
            s.paused = paused;
            s.buffering = true;
            clock.update(t + Duration::from_millis(100), &s, None, 4.0, dvr);
            s.paused = false;
            s.buffering = false;
            clock.update(t + Duration::from_secs(8), &s, None, 4.0, dvr);
            assert_eq!(clock.recover, expected);
            assert_eq!(clock.seek_target(Some(34.0), 30.0), None);
            assert_eq!(clock.seek_target(Some(42.0), 30.0), Some(41.5));
        }
    }

    #[test]
    fn seekable_window_accounts_for_normal_stream_latency() {
        let mut clock = LiveClock::default();
        let status = PlayerStatus {
            active: true,
            paused: false,
            position: 30.0,
            ..Default::default()
        };
        let t = Instant::now();
        clock.update(t, &status, Some(46.0), 20.0, None);
        assert!(clock.caught_up(&status));
        clock.update(t + Duration::from_secs(1), &status, Some(75.0), 20.0, None);
        assert_eq!(clock.lag, 25.0);
        assert!(!clock.caught_up(&status));
    }

    #[test]
    fn live_delay_survives_resume_until_playhead_catches_up() {
        let mut clock = LiveClock::default();
        let mut s = PlayerStatus {
            active: true,
            paused: false,
            position: 30.0,
            ..Default::default()
        };
        let t = Instant::now();
        clock.update(t, &s, None, 20.0, None);
        assert!(clock.caught_up(&s));
        s.paused = true;
        assert!(!clock.caught_up(&s));
        clock.update(t + Duration::from_secs(15), &s, None, 20.0, None);
        s.paused = false;
        s.position += 2.0;
        clock.update(t + Duration::from_secs(17), &s, None, 20.0, None);
        assert_eq!(clock.lag, 15.0);
        assert!(!clock.caught_up(&s));
        s.position += 16.0;
        clock.update(t + Duration::from_secs(18), &s, None, 20.0, None);
        assert!(clock.caught_up(&s));
    }
}
