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

impl YoutubeState {
    pub fn recover_stream(&mut self, backend: &Backend, ctx: &egui::Context) {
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
            if !st.idle && !st.buffering && st.video_w > 0 {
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
        if r.retry {
            r.attempts = 0;
            r.retry = false;
        }
        if r.attempts >= 3 {
            self.error = Some(crate::tr!("yt-playback-failed").into());
            return;
        }
        r.attempts += 1;
        r.stalled = None;
        if self.plan.is_some() {
            r.speed = Some(st.speed);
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
        let failed = self.error.is_some();
        if !failed && !self.reconnecting() {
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
                    if failed {
                        ui.label(
                            RichText::new(crate::tr!("yt-playback-failed")).color(Color32::WHITE),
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
