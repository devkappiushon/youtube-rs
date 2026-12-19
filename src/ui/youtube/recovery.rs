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
}

impl Recovery {
    // The default quality selector can select the same failing URL family on every retry.
    // Keep the original quality list so a manual selection can leave fallback playback.
    pub(super) fn fallback(&self, plan: &PlaybackPlan, watch: bool) -> Option<Fallback> {
        if !watch || plan.is_live || plan.videos.is_empty() {
            return None;
        }
        let hls = plan.hls_manifest_url.as_ref().map(|_| Fallback::Hls);
        let combined = plan.combined.as_ref().map(|_| Fallback::Combined);
        match self.attempts {
            1 => hls.or(combined),
            2 if hls.is_some() => combined,
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fallback {
    Hls,
    Combined,
}

impl YoutubeState {
    pub fn recover_stream(&mut self, backend: &Backend, ctx: &egui::Context, watch: bool) {
        if self.loading_watch || self.player.is_none() {
            return;
        }
        let Some(id) = &self.active_video_id else {
            return;
        };
        let now = Instant::now();
        let st = &self.status;
        let r = &mut self.recovery;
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
        if r.attempts >= 3 && self.error.is_some() && !r.retry {
            return;
        }
        if !r.retry && r.stalled.get_or_insert(now).elapsed() < Duration::from_secs(delay) {
            ctx.request_repaint_after(Duration::from_millis(300));
            return;
        }
        let manual = r.retry;
        if r.retry {
            r.attempts = 0;
            r.retry = false;
        }
        if r.attempts >= 3 {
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
            if let Some(fallback) = r.fallback(plan, watch && !manual) {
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
        self.player.as_ref().unwrap().stop();
        self.local_short = None;
        self.plan = None;
        self.status = Default::default();
        self.loading_watch = true;
        self.error = None;
        backend.request(Req::YtPlaybackPlan(id.clone()));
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
        assert_eq!(recovery.fallback(&plan, true), Some(Fallback::Hls));
        recovery.attempts = 2;
        assert_eq!(recovery.fallback(&plan, true), Some(Fallback::Combined));
        plan.hls_manifest_url = None;
        recovery.attempts = 1;
        assert_eq!(recovery.fallback(&plan, true), Some(Fallback::Combined));
        plan.combined = None;
        assert_eq!(recovery.fallback(&plan, true), None);
    }

    #[test]
    fn shorts_live_and_initial_playback_use_the_normal_player_path() {
        let mut plan = plan();
        let mut recovery = Recovery::default();
        assert_eq!(recovery.fallback(&plan, true), None);
        recovery.attempts = 1;
        assert_eq!(recovery.fallback(&plan, false), None);
        plan.is_live = true;
        assert_eq!(recovery.fallback(&plan, true), None);
    }
}
