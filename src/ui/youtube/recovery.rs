//! Retry only the stream for the active video. Keep its metadata, comments and controls.
use super::*;
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Recovery {
    attempts: u8,
    stalled: Option<Instant>,
    healthy: Option<Instant>,
    position: f64,
    speed: Option<f64>,
    retry: bool,
    extra_refresh: bool,
}

impl Recovery {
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
        let r = &mut self.recovery;
        // The last load can finish after the timeout. Let a decoded frame
        // dismiss the stale notice without interrupting playback with a retry.
        if r.exhausted() && self.plan.is_some() && st.active && !st.idle && !st.buffering
            && st.video_w > 0 && st.position > r.position && !r.retry
        {
            self.error = None;
        }
        if st.paused && self.plan.as_ref().is_some_and(|plan| plan.is_live) && !r.retry {
            r.stalled = None;
            return;
        }
        if self.error.is_none() {
            if self.plan.is_none()
                || !st.active
                || st.eof
                || (st.paused && !st.buffering && !st.idle)
            {
                r.stalled = None;
                return;
            }
            if st.position > 0.0 && !st.idle {
                r.position = st.position;
            }
            if !st.idle && !st.buffering && (st.video_w > 0 || (self.audio_only && st.position > 0.0)) {
                r.stalled = None;
                if r.healthy.get_or_insert(now).elapsed().as_secs() >= 10 {
                    r.attempts = 0;
                    r.extra_refresh = false;
                }
                return;
            }
        }
        r.healthy = None;
        let delay = if self.error.is_some() {
            2 << r.attempts.min(3)
        } else if st.idle {
            4
        } else {
            15
        };
        if r.exhausted() && self.error.is_some() && !r.retry {
            return;
        }
        if !r.retry && r.stalled.get_or_insert(now).elapsed() < Duration::from_secs(delay) {
            ctx.request_repaint_after(Duration::from_millis(300));
            return;
        }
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
        r.stalled = None;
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

    pub(super) fn reconnecting(&self) -> bool {
        self.loading_watch && self.recovery.attempts > 0
    }

    pub(super) fn playback_notice(&mut self, ui: &mut Ui, rect: Rect) {
        let failure = self.error.as_deref();
        if failure.is_none() && !self.reconnecting() {
            return;
        }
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
                    if let Some(message) = failure {
                        ui.label(
                            RichText::new(message).color(Color32::WHITE),
                        );
                        if ui.button(crate::tr!("yt-retry")).clicked() {
                            self.recovery.retry = true;
                            ui.ctx().request_repaint();
                        }
                    } else {
                        ui.spinner();
                        ui.label(crate::tr!("yt-reconnecting"));
                    }
                });
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
