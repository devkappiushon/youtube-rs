//! Retry only the stream for the active video. Keep its metadata, comments and controls.
use super::*;
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Recovery {
    attempts: u8,
    stall: Option<Stall>,
    clock: Option<(f64, Instant)>,
    healthy: Option<Instant>,
    position: f64,
    speed: Option<f64>,
    retry: bool,
    extra_refresh: bool,
}

// A probe belongs to one uninterrupted stall. Dropping it also discards late
// results after a seek, pause, clip switch or spontaneous recovery.
struct Stall {
    since: Instant,
    probe: Option<tokio::sync::oneshot::Receiver<bool>>,
    last_check: Option<Instant>,
    offline: bool,
    returned: Option<Instant>,
}

impl Stall {
    fn new(since: Instant) -> Self {
        Self { since, probe: None, last_check: None, offline: false, returned: None }
    }

    fn poll(&mut self, now: Instant) {
        use tokio::sync::oneshot::error::TryRecvError;
        if let Some(rx) = &mut self.probe {
            let online = match rx.try_recv() {
                Ok(result) => result,
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Closed) => false,
            };
            self.probe = None;
            self.last_check = Some(now);
            if self.offline && online {
                self.returned = Some(now);
            }
            self.offline = !online;
        }
    }

    fn check(&mut self, backend: &Backend, now: Instant) {
        self.poll(now);
        if self.probe.is_some() || self.last_check.is_some_and(|t| now.duration_since(t) < Duration::from_secs(2)) {
            return;
        }
        let (tx, rx) = tokio::sync::oneshot::channel();
        self.probe = Some(rx);
        let client = backend.http();
        backend.spawn(async move {
            // Any HTTP response establishes reachability, including a rejected HEAD.
            let online = client.head("https://www.youtube.com/")
                .timeout(Duration::from_secs(3)).send().await.is_ok();
            let _ = tx.send(online);
        });
    }

    fn ready(&self, now: Instant, delay: Duration) -> bool {
        if self.offline || self.probe.is_some() {
            return false;
        }
        // Allow mpv to continue from its own buffer before reopening a stream.
        match self.returned {
            Some(t) => now.duration_since(t) >= Duration::from_millis(800),
            None => now.duration_since(self.since) >= delay,
        }
    }
}

impl Recovery {
    pub(super) fn waiting(&self) -> bool {
        self.stall.is_some()
    }

    pub(super) fn allow_quality_change(&self) -> bool {
        self.stall.as_ref().is_none_or(|s| s.last_check.is_some() && !s.offline && s.returned.is_none())
    }

    fn reset_clock(&mut self) {
        self.clock = None;
        self.stall = None;
        self.healthy = None;
    }

    fn observe(&mut self, st: &PlayerStatus, now: Instant, audio_only: bool, interrupted: bool) {
        if !st.active || (st.paused || st.eof) && !interrupted {
            self.reset_clock();
            return;
        }
        if !st.idle && st.position > 0.0 {
            self.position = st.position;
        }
        if !interrupted && !st.idle && !st.buffering && (st.video_w > 0 || audio_only) {
            let (position, since) = *self.clock.get_or_insert((st.position, now));
            if (st.position - position).abs() >= 0.03 {
                self.clock = Some((st.position, now));
                self.stall = None;
                if now.duration_since(*self.healthy.get_or_insert(now)) >= Duration::from_secs(10) {
                    self.attempts = 0;
                    self.extra_refresh = false;
                }
                return;
            }
            if now.duration_since(since) < Duration::from_millis(1250) && !self.waiting() {
                return;
            }
        }
        self.healthy = None;
        self.stall.get_or_insert_with(|| Stall::new(now));
    }

    // The default quality selector can select the same failing URL family on every retry.
    // Keep the original quality list so a manual selection can leave fallback playback.
    pub(super) fn fallback(&self, plan: &PlaybackPlan, current: usize) -> Option<Fallback> {
        if plan.is_live || plan.videos.is_empty() {
            return None;
        }
        let hls = plan.hls_manifest_url.as_ref().map(|_| Fallback::Hls);
        let combined = plan.combined.as_ref().map(|_| Fallback::Combined);
        let codec = plan.videos.get(current)
            .filter(|v| v.codec == crate::innertube::VideoCodec::Av01)
            .filter(|_| !plan.audios.is_empty() || plan.best_audio.is_some())
            .and_then(|v| plan.alternate_videos.iter().enumerate()
                .filter(|(_, other)| other.url != v.url)
                .min_by_key(|(_, other)| (other.quality_tier().abs_diff(v.quality_tier()), other.codec, std::cmp::Reverse(other.bitrate)))
                .map(|(index, _)| Fallback::Codec(index)));
        [codec, hls, combined].into_iter().flatten().nth(self.attempts.checked_sub(1)? as usize)
    }

    fn exhausted(&self) -> bool {
        self.attempts >= 3 + u8::from(self.extra_refresh)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fallback {
    Codec(usize),
    Hls,
    Combined,
}

impl YoutubeState {
    // keep-open can report a paused EOF when a connection ends mid-file.
    pub(super) fn interrupted(&self) -> bool {
        let st = &self.status;
        st.eof && self.plan.as_ref().is_some_and(|plan| {
            !plan.is_live && st.duration.max(plan.duration_secs as f64) > st.position + 2.0
        })
    }

    pub fn recover_stream(&mut self, backend: &Backend, ctx: &egui::Context) {
        if self.loading_watch || self.player.is_none() {
            return;
        }
        let Some(id) = &self.active_video_id else {
            return;
        };
        if self.plan.as_ref().is_some_and(|plan| &plan.video_id != id) {
            return;
        }
        let now = Instant::now();
        let st = &self.status;
        let interrupted = self.interrupted();
        let r = &mut self.recovery;
        if !r.retry {
            if self.plan.is_some() && st.active && !st.idle && !st.buffering
                && st.video_w > 0 && st.position > r.position
            {
                self.error = None;
            }
            if self.error.is_none() {
                if self.plan.is_none() {
                    return;
                }
                r.observe(st, now, self.audio_only, interrupted);
            } else if !r.exhausted() {
                r.stall.get_or_insert_with(|| Stall::new(now));
            }
            if st.active && (!st.paused && !st.eof || interrupted) || r.waiting() {
                // There may be no more render callbacks while the decoder is stuck.
                ctx.request_repaint_after(Duration::from_millis(250));
            }
            if !r.waiting() {
                return;
            }
        }
        let delay = if self.error.is_some() {
            2 << r.attempts.min(3)
        } else if st.idle || interrupted {
            4
        } else if r.position > 0.0 {
            6
        } else {
            15
        };
        if !r.retry && let Some(stall) = &mut r.stall {
            if now.duration_since(stall.since) < Duration::from_millis(750) {
                return;
            }
            stall.check(backend, now);
            if !stall.ready(now, Duration::from_secs(delay)) {
                return;
            }
            if stall.returned.is_some() && let Some(plan) = &self.plan && !plan.is_live
                && self.error.is_none() && !self.fallback_playing && self.local_short.is_none()
            {
                // Reuse the known working quality and URL on a network transition.
                let position = r.position;
                r.speed = Some(st.speed);
                r.reset_clock();
                self.status = Default::default();
                self.start_current_plan(position);
                self.restored_stream();
                ctx.request_repaint();
                return;
            }
        }
        r.reset_clock();
        let manual = r.retry;
        if r.retry {
            r.attempts = 0;
            r.extra_refresh = false;
            r.retry = false;
        }
        if r.exhausted() {
            self.error = Some(crate::tr!("yt-playback-failed").into());
            return;
        }
        r.attempts += 1;
        log::warn!("Playback retry {} (plan={}, idle={}, buffering={}, width={})",
            r.attempts, self.plan.is_some(), st.idle, st.buffering, st.video_w);

        // A failed refresh must not cost us the other streams in the current response.
        // Try each alternative once, then request fresh URLs if they also fail.
        if let Some(plan) = &self.plan {
            r.speed = Some(st.speed);
            if !manual && let Some(fallback) = r.fallback(plan, self.active_quality_idx) {
                // Three distinct local alternatives still leave one fresh lookup.
                r.extra_refresh = r.attempts == 3;
                let position = r.position;
                self.status = Default::default();
                self.local_short = None;
                self.load_plan(position, Some(fallback));
                self.restored_stream();
                ctx.request_repaint();
                return;
            }
            self.refresh_resume_at = Some((id.clone(), r.position));
        }
        let alternate = !manual && self.plan.as_ref().is_some_and(|plan| {
            !plan.is_live && plan.user_agent == crate::innertube::UA
        });
        self.player.as_ref().unwrap().stop();
        self.local_short = None;
        self.plan = None;
        self.status = Default::default();
        self.loading_watch = true;
        self.error = None;
        backend.request(Req::YtPlaybackPlan { video_id: id.clone(), alternate });
    }

    pub(super) fn restored_stream(&mut self) {
        if let Some(speed) = self.recovery.speed.take()
            && let Some(player) = &self.player
        {
            let _ = player.set_speed(speed);
            if let Some(track) = self
                .active_caption_idx
                .and_then(|idx| self.plan.as_ref()?.captions.get(idx))
            {
                let _ = player.add_subtitle(&track.url, &track.name, &track.lang_code);
            }
        }
    }

    pub(super) fn playback_notice(&mut self, ui: &mut Ui, rect: Rect) {
        let waiting = self.recovery.waiting();
        let Some(message) = self.error.as_deref().filter(|_| !waiting) else {
            let st = &self.status;
            let starting = self.plan.is_some() && !st.eof
                && (!st.active || !st.paused && (st.buffering || st.video_w == 0 && !self.audio_only));
            if self.loading_watch || waiting || starting {
                let spin = Rect::from_center_size(rect.center(), Vec2::splat(30.0));
                egui::Spinner::new().color(Color32::WHITE).paint_at(ui, spin);
            }
            return;
        };
        let area = Rect::from_center_size(rect.center(), vec2(rect.width().min(320.0), 110.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
        child.set_clip_rect(ui.clip_rect().intersect(rect));
        egui::Frame::new()
            .fill(Color32::from_black_alpha(215))
            .corner_radius(12)
            .inner_margin(10)
            .show(&mut child, |ui| {
                ui.vertical_centered(|ui| {
                    ui.set_width((area.width() - 20.0).max(1.0));
                    ui.label(RichText::new(message).color(Color32::WHITE));
                    if ui.button(crate::tr!("yt-retry")).clicked() {
                        self.recovery.retry = true;
                        ui.ctx().request_repaint();
                    }
                });
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playing() -> PlayerStatus {
        PlayerStatus {
            active: true, paused: false, position: 65.0, duration: 114.0, video_w: 1280,
            ..Default::default()
        }
    }

    #[test]
    fn frozen_frame_waits_for_network_then_allows_mpv_to_resume_first() {
        let mut r = Recovery::default();
        let mut st = playing();
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        r.observe(&st, start, false, false);
        r.observe(&st, at(1000), false, false);
        assert!(!r.waiting());
        r.observe(&st, at(1500), false, false);
        assert!(r.waiting());
        for ms in [2500, 5000, 7500, 10000] {
            let stall = r.stall.as_mut().unwrap();
            let (tx, rx) = tokio::sync::oneshot::channel();
            stall.probe = Some(rx);
            tx.send(false).unwrap();
            stall.poll(at(ms));
            assert!(!stall.ready(at(ms), Duration::from_secs(6)));
            assert!(!r.allow_quality_change());
        }
        st.idle = true;
        st.position = 0.0;
        r.observe(&st, at(10100), false, false);
        assert_eq!(r.position, 65.0);
        let stall = r.stall.as_mut().unwrap();
        let (tx, rx) = tokio::sync::oneshot::channel();
        stall.probe = Some(rx);
        tx.send(true).unwrap();
        stall.poll(at(10300));
        assert!(!stall.ready(at(10800), Duration::from_secs(6)));
        assert!(stall.ready(at(11200), Duration::from_secs(6)));
        st.idle = false;
        st.position = 65.25;
        r.observe(&st, at(11250), false, false);
        assert!(!r.waiting());
    }

    #[test]
    fn manual_pause_cancels_probe_even_while_buffering() {
        let mut r = Recovery::default();
        let mut st = playing();
        st.buffering = true;
        let now = Instant::now();
        r.observe(&st, now, false, false);
        let (tx, rx) = tokio::sync::oneshot::channel();
        r.stall.as_mut().unwrap().probe = Some(rx);
        st.paused = true;
        r.observe(&st, now + Duration::from_secs(10), false, false);
        assert!(!r.waiting());
        assert!(tx.send(true).is_err());
    }

    #[test]
    fn early_eof_is_recoverable_but_real_end_can_loop_or_advance() {
        let mut state = YoutubeState {
            plan: Some(std::sync::Arc::new(plan())),
            status: PlayerStatus { eof: true, paused: true, ..playing() },
            ..Default::default()
        };
        assert!(state.interrupted());
        let now = Instant::now();
        state.recovery.observe(&state.status, now, false, state.interrupted());
        assert!(state.recovery.waiting());
        state.status.position = 113.9;
        assert!(!state.interrupted());
        state.recovery.observe(&state.status, now, false, state.interrupted());
        assert!(!state.recovery.waiting());
    }

    fn plan() -> PlaybackPlan {
        crate::innertube::extract_playback_plan(&serde_json::json!({
            "streamingData": {
                "hlsManifestUrl": "https://media/master.m3u8",
                "adaptiveFormats": [
                    {"mimeType":"video/webm; codecs=vp9", "width":640, "height":360, "url":"https://media/video"}
                ],
                "formats": [
                    {"mimeType":"video/mp4; codecs=avc1,mp4a", "width":640, "height":360, "url":"https://media/combined"}
                ]
            }
        }), "test").unwrap()
    }

    #[test]
    fn watch_retries_keep_a_combined_stream_hidden_by_quality_deduplication() {
        let mut plan = plan();
        assert_eq!(plan.videos.len(), 1);
        assert_eq!(plan.videos[0].url, "https://media/video");
        assert_eq!(plan.combined.as_ref().unwrap().url, "https://media/combined");
        let mut recovery = Recovery { attempts: 1, ..Default::default() };
        assert_eq!(recovery.fallback(&plan, 0), Some(Fallback::Hls));
        recovery.attempts = 2;
        assert_eq!(recovery.fallback(&plan, 0), Some(Fallback::Combined));
        plan.hls_manifest_url = None;
        recovery.attempts = 1;
        assert_eq!(recovery.fallback(&plan, 0), Some(Fallback::Combined));
        plan.combined = None;
        assert_eq!(recovery.fallback(&plan, 0), None);
    }

    #[test]
    fn av1_stall_uses_nearest_other_codec_then_distinct_streams() {
        let plan = crate::innertube::extract_playback_plan(&serde_json::json!({
            "streamingData": {
                "hlsManifestUrl": "master",
                "adaptiveFormats": [
                    {"mimeType":"video/mp4; codecs=av01", "width":1280, "height":720, "url":"av1"},
                    {"mimeType":"video/webm; codecs=vp9", "width":1280, "height":720, "url":"vp9"},
                    {"mimeType":"video/mp4; codecs=avc1", "width":640, "height":360, "url":"avc"},
                    {"mimeType":"audio/webm", "itag":251, "url":"audio"}
                ],
                "formats":[{"mimeType":"video/mp4; codecs=avc1,mp4a", "width":640, "height":360, "url":"combined"}]
            }
        }), "test").unwrap();
        assert_eq!(plan.videos.len(), 2);
        assert_eq!(plan.videos[0].url, "av1");
        let mut r = Recovery { attempts: 1, ..Default::default() };
        let Some(Fallback::Codec(i)) = r.fallback(&plan, 0) else { panic!("no alternate codec") };
        assert_eq!(plan.alternate_videos[i].url, "vp9");
        r.attempts = 2;
        assert_eq!(r.fallback(&plan, 0), Some(Fallback::Hls));
        r.attempts = 3;
        assert_eq!(r.fallback(&plan, 0), Some(Fallback::Combined));
        r.extra_refresh = true;
        assert!(!r.exhausted());
        r.attempts = 4;
        assert_eq!(r.fallback(&plan, 0), None);
        assert!(r.exhausted());
    }

    #[test]
    fn shorts_and_watch_share_recovery_but_live_keeps_its_manifest() {
        let mut plan = plan();
        let mut recovery = Recovery::default();
        assert_eq!(recovery.fallback(&plan, 0), None);
        recovery.attempts = 1;
        assert_eq!(recovery.fallback(&plan, 0), Some(Fallback::Hls));
        plan.is_live = true;
        assert_eq!(recovery.fallback(&plan, 0), None);
    }
}
