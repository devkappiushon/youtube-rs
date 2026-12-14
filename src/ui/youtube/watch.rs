#![allow(dead_code)]

use egui::{Align2, Color32, CornerRadius, Rect, RichText, Sense, Ui, pos2, vec2};

use crate::backend::{Backend, Req};
use crate::player::VideoPlayer;
use crate::yt::WatchData;

use super::*;

pub fn show_watch(ui: &mut Ui, state: &mut YoutubeState, backend: &Backend, use_opengl: bool) -> YtNav {
    let mut nav = YtNav::None;
    let avail = ui.available_width();
    let two_col = !state.theater && avail >= 820.0;
    let left_w = if two_col { (avail * 0.67).max(480.0) } else { avail };
    let right_w = if two_col { (avail - left_w - 16.0).max(240.0) } else { avail };

    let draw_left = |ui: &mut Ui, state: &mut YoutubeState, nav: &mut YtNav| {
        let now = ui.input(|i| i.time);
        // Full YouTube keyboard shortcuts on Watch page when no text input is focused.
        if !ui.ctx().egui_wants_keyboard_input()
            && let Some(player) = state.player.clone()
        {
            let dur = state.status.duration;
            let mut osd_msg: Option<String> = None;
            let mut go_next = false;
            let mut go_prev = false;
            let mut toggle_cc = false;
            let mut toggle_pip = false;
            let mut toggled_play: Option<bool> = None;
            let mut seek_delta: Option<i32> = None;
            let mut vol_osd_set: Option<(u32, bool)> = None;
            ui.input(|i| {
                let shift = i.modifiers.shift;
                if i.key_pressed(egui::Key::Space) || i.key_pressed(egui::Key::K) {
                    let _ = player.toggle_pause();
                    toggled_play = Some(state.status.paused);
                }
                if i.key_pressed(egui::Key::J) {
                    let _ = player.seek_rel(-10.0);
                    seek_delta = Some(-10);
                } else if i.key_pressed(egui::Key::ArrowLeft) {
                    let _ = player.seek_rel(-5.0);
                    seek_delta = Some(-5);
                }
                if i.key_pressed(egui::Key::L) {
                    let _ = player.seek_rel(10.0);
                    seek_delta = Some(10);
                } else if i.key_pressed(egui::Key::ArrowRight) {
                    let _ = player.seek_rel(5.0);
                    seek_delta = Some(5);
                }
                if i.key_pressed(egui::Key::Home) {
                    let _ = player.seek_abs(0.0);
                    osd_msg = Some("⏮ 0:00".into());
                } else if i.key_pressed(egui::Key::End) && dur > 1.0 {
                    let _ = player.seek_abs((dur - 1.0).max(0.0));
                }
                // 0-9 jumps to 0%-90% of video duration (real YouTube shortcut)
                for (digit, key) in [
                    (0, egui::Key::Num0), (1, egui::Key::Num1), (2, egui::Key::Num2),
                    (3, egui::Key::Num3), (4, egui::Key::Num4), (5, egui::Key::Num5),
                    (6, egui::Key::Num6), (7, egui::Key::Num7), (8, egui::Key::Num8),
                    (9, egui::Key::Num9),
                ] {
                    if i.key_pressed(key) && dur > 1.0 {
                        let target = dur * (digit as f64 * 0.1);
                        let _ = player.seek_abs(target);
                        osd_msg = Some(format!("{}%  ({})", digit * 10, fmt_secs(target)));
                    }
                }
                // Comma / Period: frame-step when plain; speed -/+ 0.25x when Shift (< / >)
                if i.key_pressed(egui::Key::Comma) {
                    if shift {
                        let next = (state.status.speed - 0.25).clamp(0.25, 2.0);
                        let _ = player.set_speed(next);
                        osd_msg = Some(format!("{next:.2}x"));
                    } else {
                        let _ = player.frame_back_step();
                        osd_msg = Some("◀ Frame".into());
                    }
                }
                if i.key_pressed(egui::Key::Period) {
                    if shift {
                        let next = (state.status.speed + 0.25).clamp(0.25, 2.0);
                        let _ = player.set_speed(next);
                        osd_msg = Some(format!("{next:.2}x"));
                    } else {
                        let _ = player.frame_step();
                        osd_msg = Some("Frame ▶".into());
                    }
                }
                if i.key_pressed(egui::Key::X) {
                    let next = if (state.status.speed - 2.0).abs() < 0.05 { 1.0 } else { 2.0 };
                    let _ = player.set_speed(next);
                    osd_msg = Some(if next > 1.5 { "2x".into() } else { "1x (Normal)".into() });
                }
                // Up / Down arrows adjust volume by 5% with native YouTube volume OSD
                if i.key_pressed(egui::Key::ArrowUp) {
                    let v = (state.status.volume + 5.0).clamp(0.0, 100.0);
                    let _ = player.set_muted(false);
                    let _ = player.set_volume(v);
                    vol_osd_set = Some((v.round() as u32, v <= 0.1));
                } else if i.key_pressed(egui::Key::ArrowDown) {
                    let v = (state.status.volume - 5.0).clamp(0.0, 100.0);
                    let _ = player.set_volume(v);
                    vol_osd_set = Some((v.round() as u32, state.status.muted || v <= 0.1));
                }
                if i.key_pressed(egui::Key::M) {
                    let next = !state.status.muted;
                    let _ = player.set_muted(next);
                    let pct = if next { 0 } else { state.status.volume.round() as u32 };
                    vol_osd_set = Some((pct, next));
                }
                if i.key_pressed(egui::Key::C) {
                    toggle_cc = true;
                }
                if i.key_pressed(egui::Key::T) {
                    state.theater = !state.theater;
                }
                if i.key_pressed(egui::Key::F) {
                    *nav = YtNav::ToggleFullscreen;
                }
                if i.key_pressed(egui::Key::I) || (!shift && !i.modifiers.alt && i.key_pressed(egui::Key::P)) {
                    *nav = YtNav::MiniPlayer;
                }
                if shift && i.key_pressed(egui::Key::N) {
                    go_next = true;
                }
                if shift && i.key_pressed(egui::Key::P) {
                    go_prev = true;
                } else if i.modifiers.alt && i.key_pressed(egui::Key::P) {
                    toggle_pip = true;
                }
            });
            if toggle_cc
                && let Some(plan) = state.plan.clone()
                && !plan.captions.is_empty()
            {
                if state.active_caption_idx.is_some() {
                    state.active_caption_idx = None;
                    let _ = player.set_subtitle(None);
                    osd_msg = Some("CC Off".into());
                } else {
                    state.active_caption_idx = Some(0);
                    let c = &plan.captions[0];
                    let _ = player.add_subtitle(&c.url, &c.name, &c.lang_code);
                    osd_msg = Some(format!("CC: {}", c.name));
                }
            }
            if toggle_pip {
                toggle_os_pip(ui.ctx(), state);
            }
            if go_next && let Some(id) = state.next_video_id() {
                *nav = YtNav::Watch(id);
            }
            if go_prev && let Some(id) = state.prev_video_id() {
                *nav = YtNav::Watch(id);
            }
            if let Some(now_playing) = toggled_play {
                state.center_anim = Some((now_playing, now));
            }
            if let Some(sd) = seek_delta {
                state.seek_anim = Some((sd, now));
            }
            if let Some((pct, muted)) = vol_osd_set {
                state.volume_osd = Some((pct, muted, now + 0.95));
            }
            if let Some(m) = osd_msg {
                state.show_osd(m, now);
            }
        }

        // YouTube-style 16:9 video player with overlaid frosted bottom controls + scroll-to-PiP.
        let vid_w = ui.available_width();
        let max_h = (ui.ctx().content_rect().height() - 150.0).max(260.0);
        let vid_h = (vid_w * 9.0 / 16.0).round().min(if state.theater { max_h } else { max_h.min(540.0) });
        let (rect, resp) = ui.allocate_exact_size(vec2(vid_w, vid_h), Sense::click());
        let cr = CornerRadius::same(12);
        ui.painter().rect_filled(rect, cr, Color32::BLACK);

        // Only move video into corner PiP once the main player has scrolled FULLY out of sight.
        let scrolled_past = rect.bottom() <= ui.clip_rect().top() + 8.0;
        state.watch_scrolled_past = scrolled_past;

        let mut overlay_interacted = false;
        if scrolled_past {
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                "Playing in Picture-in-Picture",
                egui::FontId::proportional(14.0),
                Color32::from_gray(150),
            );
        } else {
            if let Some(player) = &state.player {
                player.paint(ui, rect, use_opengl);
            } else {
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, "libmpv unavailable", egui::FontId::proportional(16.0), Color32::LIGHT_GRAY);
            }

            // Red YouTube play symbol splash before stream loads, then circular buffering spinner
            if state.loading_watch && state.plan.is_none() {
                paint_yt_splash_logo(ui.painter(), rect.center());
            } else if state.loading_watch || state.status.buffering {
                let spin_r = Rect::from_center_size(rect.center(), vec2(44.0, 44.0));
                ui.painter().circle_filled(rect.center(), 24.0, Color32::from_black_alpha(150));
                let mut sp_ui = ui.new_child(egui::UiBuilder::new().max_rect(spin_r));
                sp_ui.centered_and_justified(|ui| {
                    ui.add(egui::Spinner::new().size(28.0).color(Color32::WHITE));
                });
            }

            // Side `- 5` / `+ 5` / `- 10` / `+ 10` YouTube seek overlay animation (0.55s)
            if let Some((delta, started)) = state.seek_anim {
                let t = ((now - started) / 0.55) as f32;
                if (0.0..1.0).contains(&t) {
                    let alpha = (1.0 - t * t).clamp(0.0, 1.0);
                    let col = Color32::from_white_alpha((255.0 * alpha) as u8);
                    let shadow = Color32::from_black_alpha((170.0 * alpha) as u8);
                    let (pos_p, lbl) = if delta < 0 {
                        (pos2(rect.left() + rect.width() * 0.14, rect.center().y), format!("‹  - {}", -delta))
                    } else {
                        (pos2(rect.right() - rect.width() * 0.14, rect.center().y), format!("+ {}  ›", delta))
                    };
                    let font = egui::FontId::proportional(20.0);
                    ui.painter().text(pos_p + vec2(0.0, 1.5), Align2::CENTER_CENTER, &lbl, font.clone(), shadow);
                    ui.painter().text(pos_p, Align2::CENTER_CENTER, &lbl, font, col);
                    ui.ctx().request_repaint();
                } else if t >= 1.0 {
                    state.seek_anim = None;
                }
            }

            // Centered expanding/fading YouTube Play/Pause circle ripple animation (0.45s)
            if let Some((is_play, started)) = state.center_anim {
                let t = ((now - started) / 0.45) as f32;
                if (0.0..1.0).contains(&t) {
                    let ease = 1.0 - (1.0 - t).powi(2);
                    let r = 26.0 + ease * 20.0;
                    let alpha = (1.0 - t).clamp(0.0, 1.0);
                    let bg = Color32::from_black_alpha((175.0 * alpha) as u8);
                    let fg = Color32::from_white_alpha((255.0 * alpha) as u8);
                    ui.painter().circle_filled(rect.center(), r, bg);
                    let glyph = if is_play { crate::theme::icon::PLAY } else { crate::theme::icon::PAUSE };
                    crate::ui::widgets::icon_at(ui, rect.center(), glyph, 24.0 + ease * 10.0, fg);
                    ui.ctx().request_repaint();
                } else if t >= 1.0 {
                    state.center_anim = None;
                }
            }

            // Floating OSD feedback badge (fades smoothly over last 0.25s)
            if let Some((msg, until)) = &state.osd {
                let rem = *until - now;
                if rem > 0.0 {
                    let alpha = (rem / 0.25).clamp(0.0, 1.0) as f32;
                    let galley = ui.painter().layout_no_wrap(msg.clone(), egui::FontId::proportional(15.0), Color32::WHITE);
                    let pill_sz = galley.size() + vec2(26.0, 14.0);
                    let pill_r = Rect::from_center_size(pos2(rect.center().x, rect.top() + 44.0), pill_sz);
                    ui.painter().rect_filled(pill_r, CornerRadius::same(18), Color32::from_black_alpha((185.0 * alpha) as u8));
                    ui.painter().galley(pill_r.min + vec2(13.0, 7.0), galley, Color32::from_white_alpha((255.0 * alpha) as u8));
                    ui.ctx().request_repaint();
                } else {
                    state.osd = None;
                }
            }

            // Audio-only mode visual cover (when user disabled video rendering for podcasts/battery)
            if state.audio_only {
                if let Some(vid) = &state.active_video_id {
                    let thumb = format!("https://i.ytimg.com/vi/{vid}/hqdefault.jpg");
                    paint_cover_image(ui, &thumb, rect, 12.0);
                }
                ui.painter().rect_filled(rect, CornerRadius::same(12), Color32::from_black_alpha(175));
                let badge = ui.painter().layout_no_wrap("🎧  Audio-only mode".into(), egui::FontId::proportional(16.0), Color32::WHITE);
                let br = Rect::from_center_size(rect.center(), badge.size() + vec2(32.0, 18.0));
                ui.painter().rect_filled(br, CornerRadius::same(20), Color32::from_black_alpha(190));
                ui.painter().galley(br.min + vec2(16.0, 9.0), badge, Color32::WHITE);
            }

            // Stats for Nerds overlay (toggled from ⚙ Settings menu)
            if state.stats_for_nerds {
                let srect = Rect::from_min_size(rect.min + vec2(12.0, 12.0), vec2(310.0, 146.0));
                ui.painter().rect_filled(srect, CornerRadius::same(8), Color32::from_black_alpha(205));
                let mut sui = ui.new_child(egui::UiBuilder::new().max_rect(srect.shrink(10.0)));
                sui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Stats for nerds").small().strong().color(Color32::WHITE));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("✕").clicked() {
                                state.stats_for_nerds = false;
                            }
                        });
                    });
                    let vid_id = state.active_video_id.as_deref().unwrap_or("-");
                    let vfmt = state.plan.as_ref().and_then(|p| p.videos.get(state.active_quality_idx));
                    let afmt = state.plan.as_ref().and_then(|p| p.audios.get(state.active_audio_idx).or(p.best_audio.as_ref()));
                    let res_str = match vfmt {
                        Some(v) => format!("{}x{}@{} ({})", v.width, v.height, v.fps, v.codec.label()),
                        None => format!("{}x{}", state.status.video_w, state.status.video_h),
                    };
                    let aud_str = match afmt {
                        Some(a) => format!("{} {} kbps (itag {})", if a.opus { "Opus" } else { "AAC" }, a.bitrate / 1000, a.itag),
                        None => "-".into(),
                    };
                    let line = |ui: &mut Ui, k: &str, v: &str| {
                        ui.label(RichText::new(format!("{k}: {v}")).monospace().size(11.0).color(Color32::from_gray(225)));
                    };
                    line(ui, "Video ID", vid_id);
                    line(ui, "Viewport", &format!("{}x{}", rect.width() as i32, rect.height() as i32));
                    line(ui, "Stream  ", &res_str);
                    line(ui, "Audio   ", &aud_str);
                    line(ui, "Playback", &format!("{:.2}x  Vol {}%  {}/{}", state.status.speed, state.status.volume.round() as i32, fmt_secs(state.status.position), fmt_secs(state.status.duration)));
                });
            }

            // Sleep timer enforcement (auto-pause when countdown expires)
            if let Some(end_t) = state.sleep_timer_end
                && now >= end_t
            {
                state.sleep_timer_end = None;
                state.sleep_timer_label = None;
                if let Some(p) = &state.player {
                    let _ = p.set_paused(true);
                }
                state.show_osd("Sleep timer ended", now);
            }

            // YouTube-style Volume Up/Down OSD (top-center `%` box + centered dark circle speaker icon)
            paint_volume_osd(ui, rect, state, now);

            // End-screen YouTube video recommendations overlay (shown when video finishes and Autoplay is off)
            let is_live_watch = state.plan.as_ref().is_some_and(|p| p.is_live) || state.watch.as_ref().is_some_and(|w| w.is_live);
            let is_ended = !is_live_watch
                && state.status.duration > 1.0
                && (state.status.eof || state.status.position >= state.status.duration - 0.5);
            if is_ended && paint_end_screen_overlay(ui, rect, state, nav) {
                overlay_interacted = true;
            }

            // Overlaid YouTube bottom controls: hide immediately when pointer leaves video,
            // and auto-hide controls + cursor after 2.5s of inactivity while pointer rests inside.
            let hovering_video = ui.rect_contains_pointer(rect);
            let ctrl_zone = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 78.0), rect.right_bottom());
            let hovering_controls = ui.rect_contains_pointer(ctrl_zone);
            let mouse_idle = update_player_pointer_idle(ui, rect, state, now);
            let show_controls = is_ended
                || state.status.paused
                || state.settings_menu != SettingsMenu::Closed
                || ui.ctx().any_popup_open()
                || (hovering_video && (!mouse_idle || hovering_controls));
            if hovering_video && !show_controls {
                ui.ctx().set_cursor_icon(egui::CursorIcon::None);
            }
            if show_controls {
                let status = state.status.clone();
                let dur = status.duration.max(1.0);
                let mut pos = status.position.clamp(0.0, dur);
                let is_live = state.plan.as_ref().is_some_and(|p| p.is_live) || state.watch.as_ref().is_some_and(|w| w.is_live);

                // Smooth bottom black fade gradient inside video
                let fade_r = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 96.0), rect.right_bottom());
                crate::ui::shell::smooth_vgradient(ui.painter(), fade_r, Color32::TRANSPARENT, Color32::from_black_alpha(205));

                // 1. Overlaid full-width red seekbar with SponsorBlock, chapter ticks & Storyboard previews
                let bar_rect = Rect::from_min_max(
                    pos2(rect.left() + 12.0, rect.bottom() - 62.0),
                    pos2(rect.right() - 12.0, rect.bottom() - 46.0),
                );
                let bar_resp = ui.interact(bar_rect, egui::Id::unique("yt-watch-seek"), Sense::click_and_drag());
                let bar_hot = bar_resp.hovered() || bar_resp.dragged();
                let half_h = if bar_hot { 2.6 } else { 1.8 };
                let cy = bar_rect.center().y;
                let track = Rect::from_min_max(pos2(bar_rect.left(), cy - half_h), pos2(bar_rect.right(), cy + half_h));
                ui.painter().rect_filled(track, CornerRadius::same(2), Color32::from_white_alpha(80));

                for seg in &state.sponsor_segments {
                    let x0 = track.left() + ((seg.start / dur).clamp(0.0, 1.0) as f32) * track.width();
                    let x1 = track.left() + ((seg.end / dur).clamp(0.0, 1.0) as f32) * track.width();
                    ui.painter().rect_filled(
                        Rect::from_min_max(pos2(x0, track.top()), pos2(x1, track.bottom())),
                        CornerRadius::same(1),
                        Color32::from_rgb(0, 212, 0),
                    );
                }

                let frac = if is_live { 1.0 } else { (pos / dur).clamp(0.0, 1.0) as f32 };
                let played_x = track.left() + frac * track.width();
                ui.painter().rect_filled(
                    Rect::from_min_max(track.left_top(), pos2(played_x, track.bottom())),
                    CornerRadius::same(2),
                    Color32::from_rgb(255, 20, 45),
                );

                if let Some(w) = &state.watch {
                    for ch in &w.chapters {
                        if ch.start_secs > 1.0 && ch.start_secs < dur {
                            let cx = track.left() + ((ch.start_secs / dur).clamp(0.0, 1.0) as f32) * track.width();
                            ui.painter().rect_filled(
                                Rect::from_min_max(pos2(cx - 1.0, track.top()), pos2(cx + 1.0, track.bottom())),
                                CornerRadius::ZERO,
                                Color32::from_black_alpha(200),
                            );
                        }
                    }
                }

                if !is_live {
                    let knob_r = if bar_hot { 6.5 } else { 4.8 };
                    ui.painter().circle_filled(pos2(played_x, cy), knob_r, Color32::from_rgb(255, 20, 45));
                    if bar_hot
                        && let Some(ptr) = bar_resp.hover_pos()
                    {
                        let hover_sec = ((ptr.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0) as f64 * dur;
                        let tip = fmt_secs(hover_sec);
                        let cx = ptr.x.clamp(track.left() + 84.0, track.right() - 84.0);
                        if let Some(spec) = state.plan.as_ref().and_then(|p| p.storyboard_spec.as_deref()) {
                            paint_storyboard_preview(ui, spec, hover_sec, dur, pos2(cx, track.top() - 8.0), &tip);
                        } else {
                            let tip_pos = pos2(ptr.x.clamp(track.left() + 24.0, track.right() - 24.0), track.top() - 14.0);
                            ui.painter().text(tip_pos, Align2::CENTER_CENTER, tip, egui::FontId::proportional(11.5), Color32::WHITE);
                        }
                    }
                    if (bar_resp.clicked() || bar_resp.dragged())
                        && let Some(ptr) = bar_resp.interact_pointer_pos()
                        && let Some(player) = &state.player
                    {
                        overlay_interacted = true;
                        let target = ((ptr.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0) as f64 * dur;
                        pos = target;
                        let _ = player.seek_abs(target);
                    }
                }

                // 2. Frosted bottom controls row matching real YouTube's modern player overlay
                let ctrl_rect = Rect::from_min_max(
                    pos2(rect.left() + 12.0, rect.bottom() - 44.0),
                    pos2(rect.right() - 12.0, rect.bottom() - 6.0),
                );
                if ui.rect_contains_pointer(ctrl_rect) {
                    overlay_interacted = true;
                }
                let mut cui = ui.new_child(egui::UiBuilder::new().max_rect(ctrl_rect));
                cui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;

                    // LEFT: Frosted Play/Pause (or Replay at end) circle, Hover-expanding Volume pill, Frosted Time pill
                    if let Some(player) = &state.player {
                        if is_ended {
                            if circle_replay_btn(ui, "Replay").clicked() {
                                overlay_interacted = true;
                                state.eof_handled = false;
                                let _ = player.seek_abs(0.0);
                                let _ = player.set_paused(false);
                            }
                        } else {
                            let pp_glyph = if status.paused { crate::theme::icon::PLAY } else { crate::theme::icon::PAUSE };
                            if circle_overlay_btn(ui, pp_glyph, if status.paused { "Play (K)" } else { "Pause (K)" }).clicked() {
                                overlay_interacted = true;
                                let _ = player.toggle_pause();
                            }
                        }

                        // Volume: compact 38x38 frosted circle at rest; smoothly expands to white slider on hover!
                        let vol = status.volume;
                        let vol_w = if state.volume_expanded { 114.0 } else { 38.0 };
                        let (vol_rect, _) = ui.allocate_exact_size(vec2(vol_w, 38.0), Sense::hover());
                        let vol_hovered = ui.rect_contains_pointer(vol_rect.expand(4.0));
                        ui.painter().rect_filled(vol_rect, CornerRadius::same(19), Color32::from_black_alpha(140));

                        let mute_r = Rect::from_min_size(vol_rect.min, vec2(38.0, 38.0));
                        let mute_resp = ui.interact(mute_r, egui::Id::unique("yt-watch-mute"), Sense::click());
                        if status.muted || vol <= 0.1 {
                            yt_icon(ui, mute_r.center(), 20.0, "bytes://yt-icons/volume_mute.png", include_bytes!("../../../assets/yt-icons/volume_mute.png"), Color32::WHITE);
                        } else {
                            yt_icon(ui, mute_r.center(), 20.0, "bytes://yt-icons/volume_on.png", include_bytes!("../../../assets/yt-icons/volume_on.png"), Color32::WHITE);
                        }
                        if mute_resp.on_hover_text("Mute (M)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            overlay_interacted = true;
                            let _ = player.set_muted(!status.muted);
                        }

                        let mut dragging_vol = false;
                        if state.volume_expanded {
                            let sl_hit = Rect::from_min_max(pos2(vol_rect.left() + 38.0, vol_rect.top() + 6.0), pos2(vol_rect.right() - 12.0, vol_rect.bottom() - 6.0));
                            let sl_resp = ui.interact(sl_hit, egui::Id::unique("yt-watch-vol-slider"), Sense::click_and_drag());
                            dragging_vol = sl_resp.dragged();
                            let vfrac = if status.muted { 0.0 } else { (vol / 100.0).clamp(0.0, 1.0) as f32 };
                            let tr = Rect::from_min_max(pos2(sl_hit.left(), sl_hit.center().y - 1.5), pos2(sl_hit.right(), sl_hit.center().y + 1.5));
                            ui.painter().rect_filled(tr, CornerRadius::same(2), Color32::from_white_alpha(80));
                            let kx = tr.left() + tr.width() * vfrac;
                            ui.painter().rect_filled(Rect::from_min_max(tr.left_top(), pos2(kx, tr.bottom())), CornerRadius::same(2), Color32::WHITE);
                            ui.painter().circle_filled(pos2(kx, tr.center().y), 5.5, Color32::WHITE);
                            if (sl_resp.clicked() || sl_resp.dragged())
                                && let Some(ptr) = sl_resp.interact_pointer_pos()
                            {
                                overlay_interacted = true;
                                let nv = ((ptr.x - tr.left()) / tr.width().max(1.0)).clamp(0.0, 1.0) as f64 * 100.0;
                                let _ = player.set_muted(false);
                                let _ = player.set_volume(nv);
                            }
                        }
                        state.volume_expanded = vol_hovered || dragging_vol;

                        // Frosted Time Pill (`0:29 / 28:33`) + active chapter
                        egui::Frame::new()
                            .fill(Color32::from_black_alpha(140))
                            .corner_radius(CornerRadius::same(19))
                            .inner_margin(egui::Margin::symmetric(14, 9))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    if is_live {
                                        ui.colored_label(Color32::from_rgb(255, 65, 65), RichText::new("● LIVE").strong().small());
                                    } else {
                                        let time_str = if state.show_remaining {
                                            format!("-{} / {}", fmt_secs((status.duration - pos).max(0.0)), fmt_secs(status.duration))
                                        } else {
                                            format!("{} / {}", fmt_secs(pos), fmt_secs(status.duration))
                                        };
                                        if ui.add(egui::Label::new(RichText::new(time_str).color(Color32::WHITE).size(12.5)).sense(Sense::click())).on_hover_text("Click to toggle remaining time").clicked() {
                                            overlay_interacted = true;
                                            state.show_remaining = !state.show_remaining;
                                        }
                                        if let Some(ch_title) = state
                                            .watch
                                            .as_ref()
                                            .and_then(|w| w.chapters.iter().rev().find(|c| pos >= c.start_secs))
                                            .map(|c| c.title.as_str())
                                        {
                                            ui.add(egui::Label::new(RichText::new(format!("•  {ch_title}")).size(12.0).color(Color32::from_gray(205))).truncate());
                                        }
                                    }
                                });
                            });
                    }

                    // RIGHT: Single frosted pill containing Autoplay switch, CC toggle, ⚙ Settings panel, Theater, Fullscreen
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::Frame::new()
                            .fill(Color32::from_black_alpha(140))
                            .corner_radius(CornerRadius::same(19))
                            .inner_margin(egui::Margin::symmetric(12, 5))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 10.0;
                                    // Right-to-left: Fullscreen, Theater, ⚙ Settings, CC, Autoplay

                                    // Fullscreen 4-corner official YouTube icon
                                    let (fs_r, fs_resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                                    if fs_resp.hovered() {
                                        ui.painter().circle_filled(fs_r.center(), 14.0, Color32::from_white_alpha(24));
                                    }
                                    yt_icon(ui, fs_r.center(), 20.0, "bytes://yt-icons/fullscreen.png", include_bytes!("../../../assets/yt-icons/fullscreen.png"), Color32::WHITE);
                                    if fs_resp.on_hover_text("Full screen (f)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        overlay_interacted = true;
                                        *nav = YtNav::ToggleFullscreen;
                                    }

                                    // Theater mode icon (crisp rounded rectangle outline with horizontal arrows)
                                    let (th_r, th_resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                                    if th_resp.hovered() || state.theater {
                                        ui.painter().circle_filled(th_r.center(), 14.0, Color32::from_white_alpha(if state.theater { 36 } else { 24 }));
                                    }
                                    paint_yt_theater_icon(ui.painter(), th_r.center(), state.theater);
                                    if th_resp.on_hover_text(if state.theater { "Default view (t)" } else { "Theater mode (t)" }).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        overlay_interacted = true;
                                        state.theater = !state.theater;
                                    }

                                    // Miniplayer / PiP button (returns to previous tab with floating corner PiP)
                                    let (mp_r, mp_resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                                    if mp_resp.hovered() {
                                        ui.painter().circle_filled(mp_r.center(), 14.0, Color32::from_white_alpha(24));
                                    }
                                    paint_yt_miniplayer_icon(ui.painter(), mp_r.center());
                                    if mp_resp.on_hover_text("Miniplayer (i)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        overlay_interacted = true;
                                        *nav = YtNav::MiniPlayer;
                                    }

                                    // ⚙ Settings gear (official YouTube gear icon)
                                    let (sg_r, sg_resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                                    if sg_resp.hovered() || state.settings_menu != SettingsMenu::Closed {
                                        ui.painter().circle_filled(sg_r.center(), 14.0, Color32::from_white_alpha(if state.settings_menu != SettingsMenu::Closed { 40 } else { 24 }));
                                    }
                                    yt_icon(ui, sg_r.center(), 20.0, "bytes://yt-icons/settings.png", include_bytes!("../../../assets/yt-icons/settings.png"), Color32::WHITE);
                                    if sg_resp.on_hover_text("Settings").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        overlay_interacted = true;
                                        state.settings_menu = if state.settings_menu == SettingsMenu::Closed {
                                            SettingsMenu::Main
                                        } else {
                                            SettingsMenu::Closed
                                        };
                                    }

                                    // CC badge (direct one-click toggle like real YouTube!)
                                    if let Some(plan) = state.plan.clone()
                                        && !plan.captions.is_empty()
                                        && let Some(player) = &state.player
                                    {
                                        let cc_on = state.active_caption_idx.is_some();
                                        let (cc_r, cc_resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                                        if cc_resp.hovered() {
                                            ui.painter().circle_filled(cc_r.center(), 14.0, Color32::from_white_alpha(24));
                                        }
                                        paint_yt_cc_icon(ui.painter(), cc_r.center(), cc_on);
                                        if cc_resp.on_hover_text("Subtitles/closed captions (c)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                            overlay_interacted = true;
                                            if cc_on {
                                                state.active_caption_idx = None;
                                                let _ = player.set_subtitle(None);
                                            } else {
                                                state.active_caption_idx = Some(0);
                                                let c = &plan.captions[0];
                                                let _ = player.add_subtitle(&c.url, &c.name, &c.lang_code);
                                            }
                                        }
                                    }

                                    // Autoplay pill switch with ▶ / ❚❚ inside thumb (matches real YouTube)
                                    let (ap_r, ap_resp) = ui.allocate_exact_size(vec2(32.0, 18.0), Sense::click());
                                    let ap_bg = if state.autoplay { Color32::from_white_alpha(150) } else { Color32::from_white_alpha(65) };
                                    ui.painter().rect_filled(ap_r, CornerRadius::same(9), ap_bg);
                                    let knob_c = pos2(if state.autoplay { ap_r.right() - 9.0 } else { ap_r.left() + 9.0 }, ap_r.center().y);
                                    ui.painter().circle_filled(knob_c, 7.5, Color32::WHITE);
                                    let ap_glyph = if state.autoplay { "▶" } else { "❚❚" };
                                    ui.painter().text(knob_c, Align2::CENTER_CENTER, ap_glyph, egui::FontId::proportional(7.5), Color32::from_rgb(20, 20, 20));
                                    if ap_resp.on_hover_text(if state.autoplay { "Autoplay is on" } else { "Autoplay is off" }).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        overlay_interacted = true;
                                        state.autoplay = !state.autoplay;
                                    }
                                });
                            });
                    });
                });

                // 3. In-player translucent YouTube Glass Settings Panel (Main + Subtitles / Sleep timer / Speed / Quality / Audio)
                if state.settings_menu != SettingsMenu::Closed && show_watch_settings_panel(ui, rect, state, pos, now) {
                    overlay_interacted = true;
                }
            }

            if !overlay_interacted
                && let Some(player) = &state.player
            {
                if resp.double_clicked() {
                    if let Some(ptr) = resp.interact_pointer_pos() {
                        let rel_x = (ptr.x - rect.left()) / rect.width().max(1.0);
                        if rel_x < 0.30 {
                            let _ = player.seek_rel(-10.0);
                            state.seek_anim = Some((-10, now));
                        } else if rel_x > 0.70 {
                            let _ = player.seek_rel(10.0);
                            state.seek_anim = Some((10, now));
                        } else {
                            *nav = YtNav::ToggleFullscreen;
                        }
                    } else {
                        *nav = YtNav::ToggleFullscreen;
                    }
                } else if resp.clicked() {
                    if state.settings_menu != SettingsMenu::Closed {
                        state.settings_menu = SettingsMenu::Closed;
                    } else {
                        let now_playing = state.status.paused;
                        let _ = player.toggle_pause();
                        state.center_anim = Some((now_playing, now));
                    }
                }
            }
        }

        if let Some(err) = &state.error {
            ui.add_space(4.0);
            ui.colored_label(Color32::LIGHT_RED, format!("Playback error: {err}"));
        }

        ui.add_space(12.0);

        // Video title + YouTube-style Action Bar (monochrome white vector icons, no yellow emojis!)
        if let Some(w) = state.watch.clone() {
            if let Some((_, clean_title)) = state.dearrow_title.as_ref().filter(|(vid, _)| vid == &w.video_id && state.settings.dearrow) {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(clean_title).size(19.0).strong().color(Color32::WHITE))
                        .on_hover_text(format!("Original title: {}", w.title));
                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(62, 166, 255, 36))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(6, 2))
                        .show(ui, |ui| {
                            ui.label(RichText::new("DeArrow").size(10.5).strong().color(Color32::from_rgb(110, 190, 255)))
                                .on_hover_text(format!("Original title: {}", w.title));
                        });
                });
            } else {
                ui.label(RichText::new(&w.title).size(19.0).strong().color(Color32::WHITE));
            }
            ui.add_space(10.0);
            let narrow_actions = ui.available_width() < 560.0;
            let draw_like_dislike = |ui: &mut Ui, state: &mut YoutubeState, w: &WatchData| {
                // Unified YouTube Like | Dislike pill: pin exact inner width so a right-to-left
                // parent layout never stretches empty space inside the pill.
                let like_w = if w.like_count.is_empty() { 24.0 } else { 28.0 + w.like_count.len() as f32 * 7.8 };
                let dis_text = state.dislikes.filter(|&n| n > 0).map(fmt_compact);
                let dis_w = match &dis_text {
                    Some(dt) => 28.0 + dt.len() as f32 * 7.8,
                    None => 24.0,
                };
                let pill_inner_w = like_w + 8.0 + 1.0 + 8.0 + dis_w;
                egui::Frame::new()
                    .fill(Color32::from_white_alpha(22))
                    .corner_radius(CornerRadius::same(18))
                    .inner_margin(egui::Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        ui.set_min_width(pill_inner_w);
                        ui.set_max_width(pill_inner_w);
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            let (lr, lresp) = ui.allocate_exact_size(vec2(like_w, 24.0), Sense::click());
                            let like_col = if w.liked { Color32::from_rgb(62, 166, 255) } else { Color32::WHITE };
                            if w.liked {
                                yt_icon(ui, pos2(lr.left() + 10.0, lr.center().y), 19.0, "bytes://yt-icons/thumb_up_filled.png", include_bytes!("../../../assets/yt-icons/thumb_up_filled.png"), like_col);
                            } else {
                                yt_icon(ui, pos2(lr.left() + 10.0, lr.center().y), 19.0, "bytes://yt-icons/thumb_up.png", include_bytes!("../../../assets/yt-icons/thumb_up.png"), like_col);
                            }
                            if !w.like_count.is_empty() {
                                ui.painter().text(pos2(lr.left() + 26.0, lr.center().y), Align2::LEFT_CENTER, &w.like_count, egui::FontId::proportional(13.0), like_col);
                            }
                            if lresp.on_hover_text(if w.liked { "Unlike" } else { "I like this" }).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                let next = if w.liked { None } else { Some(true) };
                                if let Some(wm) = &mut state.watch {
                                    wm.liked = next == Some(true);
                                    if wm.liked {
                                        wm.disliked = false;
                                    }
                                }
                                backend.request(Req::YtRate { video_id: w.video_id.clone(), like: next });
                            }

                            let (div_r, _) = ui.allocate_exact_size(vec2(1.0, 18.0), Sense::hover());
                            ui.painter().line_segment([div_r.center_top(), div_r.center_bottom()], egui::Stroke::new(1.0, Color32::from_white_alpha(45)));

                            let (dr, dresp) = ui.allocate_exact_size(vec2(dis_w, 24.0), Sense::click());
                            let dis_col = if w.disliked { Color32::from_rgb(62, 166, 255) } else { Color32::WHITE };
                            if w.disliked {
                                yt_icon(ui, pos2(dr.left() + 10.0, dr.center().y), 19.0, "bytes://yt-icons/thumb_down_filled.png", include_bytes!("../../../assets/yt-icons/thumb_down_filled.png"), dis_col);
                            } else {
                                yt_icon(ui, pos2(dr.left() + 10.0, dr.center().y), 19.0, "bytes://yt-icons/thumb_down.png", include_bytes!("../../../assets/yt-icons/thumb_down.png"), dis_col);
                            }
                            if let Some(dt) = &dis_text {
                                ui.painter().text(pos2(dr.left() + 26.0, dr.center().y), Align2::LEFT_CENTER, dt, egui::FontId::proportional(13.0), dis_col);
                            }
                            if dresp.on_hover_text("I dislike this").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                let next = if w.disliked { None } else { Some(false) };
                                if let Some(wm) = &mut state.watch {
                                    wm.disliked = next == Some(false);
                                    if wm.disliked {
                                        wm.liked = false;
                                    }
                                }
                                backend.request(Req::YtRate { video_id: w.video_id.clone(), like: next });
                            }
                        });
                    });
            };

            let draw_share_btn = |ui: &mut Ui, state: &mut YoutubeState, w: &WatchData| {
                let (sh_r, sh_resp) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::click());
                ui.painter().circle_filled(
                    sh_r.center(),
                    18.0,
                    if sh_resp.hovered() || state.share_open { Color32::from_white_alpha(38) } else { Color32::from_white_alpha(22) },
                );
                yt_icon(ui, sh_r.center(), 20.0, "bytes://yt-icons/share.png", include_bytes!("../../../assets/yt-icons/share.png"), Color32::WHITE);
                if sh_resp.on_hover_text("Share").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    state.share_target = Some((w.video_id.clone(), false));
                    state.share_open = true;
                }
            };

            let draw_save_btn = |ui: &mut Ui, state: &mut YoutubeState, w: &WatchData| {
                let (bm_r, bm_resp) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::click());
                ui.painter().circle_filled(
                    bm_r.center(),
                    18.0,
                    if bm_resp.hovered() || state.save_dialog.is_some() { Color32::from_white_alpha(38) } else { Color32::from_white_alpha(22) },
                );
                paint_bookmark_icon(ui.painter(), bm_r.center(), state.save_dialog.is_some());
                if bm_resp.on_hover_text("Save").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    let thumb = format!("https://i.ytimg.com/vi/{}/mqdefault.jpg", w.video_id);
                    state.open_save_dialog(w.video_id.clone(), thumb, bm_r.left_bottom(), backend);
                }
            };

            let draw_download_btn = |ui: &mut Ui, state: &mut YoutubeState, w: &WatchData| {
                let (dl_r, dl_resp) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::click());
                ui.painter().circle_filled(
                    dl_r.center(),
                    18.0,
                    if dl_resp.hovered() { Color32::from_white_alpha(38) } else { Color32::from_white_alpha(22) },
                );
                yt_icon(ui, dl_r.center(), 20.0, "bytes://yt-icons/download.png", include_bytes!("../../../assets/yt-icons/download.png"), Color32::WHITE);
                if dl_resp.on_hover_text("Download").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    state.start_download(w.video_id.clone(), w.title.clone(), backend);
                }
            };

            let draw_more_btn = |ui: &mut Ui, state: &mut YoutubeState| {
                ui.scope(|ui| {
                    let v = ui.visuals_mut();
                    v.widgets.inactive.weak_bg_fill = Color32::from_white_alpha(22);
                    v.widgets.hovered.weak_bg_fill = Color32::from_white_alpha(36);
                    v.widgets.open.weak_bg_fill = Color32::from_white_alpha(40);
                    v.widgets.inactive.bg_stroke = egui::Stroke::NONE;
                    v.widgets.hovered.bg_stroke = egui::Stroke::NONE;
                    v.widgets.inactive.corner_radius = CornerRadius::same(18);
                    v.widgets.hovered.corner_radius = CornerRadius::same(18);
                    v.widgets.open.corner_radius = CornerRadius::same(18);
                    ui.spacing_mut().button_padding = vec2(10.0, 8.0);
                    ui.menu_button(RichText::new("⋯").size(16.0).color(Color32::WHITE), |ui| {
                        ui.set_min_width(190.0);
                        if ui.button("⧉  Picture-in-Picture (OS PiP)").clicked() {
                            toggle_os_pip(ui.ctx(), state);
                            ui.close();
                        }
                        if ui.selectable_label(state.stats_for_nerds, "Stats for nerds").clicked() {
                            state.stats_for_nerds = !state.stats_for_nerds;
                            ui.close();
                        }
                    });
                });
            };

            ui.horizontal(|ui| {
                if let Some(av) = &w.channel_avatar {
                    let (ar, aresp) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::click());
                    paint_cover_image(ui, av, ar, 20.0);
                    if aresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                        && let Some(cid) = &w.channel_id
                    {
                        *nav = YtNav::Channel(cid.clone());
                    }
                    ui.add_space(10.0);
                }
                ui.vertical(|ui| {
                    if ui.add(egui::Label::new(RichText::new(&w.channel_name).size(15.0).strong().color(Color32::WHITE)).sense(Sense::click())).clicked()
                        && let Some(cid) = &w.channel_id
                    {
                        *nav = YtNav::Channel(cid.clone());
                    }
                    if !w.subscriber_count.is_empty() {
                        ui.label(RichText::new(&w.subscriber_count).size(12.0).color(Color32::from_gray(170)));
                    }
                });
                if let Some(cid) = &w.channel_id {
                    ui.add_space(14.0);
                    let sub_btn = egui::Button::new(
                        RichText::new(if w.subscribed { "Subscribed" } else { "Subscribe" })
                            .strong()
                            .size(13.5)
                            .color(if w.subscribed { Color32::WHITE } else { Color32::BLACK }),
                    )
                    .fill(if w.subscribed { Color32::from_white_alpha(26) } else { Color32::WHITE })
                    .corner_radius(CornerRadius::same(18))
                    .min_size(vec2(98.0, 36.0));
                    if ui.add(sub_btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        backend.request(Req::YtSubscribe { channel_id: cid.clone(), on: !w.subscribed });
                    }
                }
                if !narrow_actions {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        draw_more_btn(ui, state);
                        draw_download_btn(ui, state, &w);
                        draw_save_btn(ui, state, &w);
                        draw_share_btn(ui, state, &w);
                        draw_like_dislike(ui, state, &w);
                    });
                }
            });
            if narrow_actions {
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    draw_like_dislike(ui, state, &w);
                    draw_share_btn(ui, state, &w);
                    draw_save_btn(ui, state, &w);
                    draw_download_btn(ui, state, &w);
                    draw_more_btn(ui, state);
                });
            }

            // YouTube-style full-width dark rounded description box with Views/Date + clickable timestamps
            ui.add_space(10.0);
            let desc_w = ui.available_width();
            egui::Frame::new()
                .fill(Color32::from_white_alpha(14))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.set_min_width((desc_w - 24.0).max(160.0));
                    ui.vertical(|ui| {
                        let meta = [w.views_text.as_str(), w.published_text.as_str()]
                            .into_iter()
                            .filter(|s| !s.is_empty())
                            .collect::<Vec<_>>()
                            .join("  •  ");
                        if !meta.is_empty() {
                            ui.label(RichText::new(meta).strong().color(Color32::WHITE));
                            ui.add_space(4.0);
                        }
                        if !w.description.is_empty() {
                            let lines: Vec<&str> = w.description.lines().collect();
                            let shown = if state.show_desc { lines.len() } else { 3.min(lines.len()) };
                            for line in lines.iter().take(shown) {
                                render_description_line(ui, line, state.player.as_ref());
                            }
                            if lines.len() > 3 {
                                ui.add_space(4.0);
                                let lbl = if state.show_desc { "Show less" } else { "...more" };
                                if ui.add(egui::Label::new(RichText::new(lbl).strong().color(Color32::WHITE)).sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                    state.show_desc = !state.show_desc;
                                }
                            }
                        }
                    });
                });

            // Chapters strip
            if !w.chapters.is_empty() {
                ui.add_space(8.0);
                egui::ScrollArea::horizontal().id_salt("yt-chapters").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for ch in &w.chapters {
                            if ui.button(format!("{} {}", fmt_secs(ch.start_secs), ch.title)).clicked()
                                && let Some(player) = &state.player
                            {
                                let _ = player.seek_abs(ch.start_secs);
                            }
                        }
                    });
                });
            }

            // Native YouTube Comments section (fetched via www.youtube.com/youtubei/v1/next)
            ui.add_space(18.0);
            if state.comments_requested_for.as_deref() != Some(w.video_id.as_str())
                && let Some(tok) = w.comments_token.clone()
            {
                state.comments_requested_for = Some(w.video_id.clone());
                state.comments_loading = true;
                backend.request(Req::YtComments {
                    video_id: w.video_id.clone(),
                    continuation: tok,
                    append: false,
                });
            }

            let hdr = if !state.comments.total_text.is_empty() {
                state.comments.total_text.clone()
            } else if !state.comments.comments.is_empty() {
                format!("{} Comments", state.comments.comments.len())
            } else {
                "Comments".into()
            };
            ui.label(RichText::new(hdr).size(17.5).strong().color(Color32::WHITE));
            ui.add_space(12.0);

            if state.comments_loading && state.comments.comments.is_empty() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new("Loading comments...").weak());
                });
            } else if state.comments.comments.is_empty() {
                ui.label(RichText::new("Comments are unavailable or turned off for this video.").weak());
            } else {
                let mut comment_actions: Vec<String> = Vec::new();
                let mut reply_fetches: Vec<(String, String, bool)> = Vec::new();
                let mut toggle_open: Option<String> = None;

                for idx in 0..state.comments.comments.len() {
                    let cid = state.comments.comments[idx].id.clone();
                    let rtok = state.comments.comments[idx].replies_token.clone();
                    let replies_count = state.comments.comments[idx].replies.clone();
                    let is_open = state.open_replies.contains(&cid);
                    let is_loading_rep = state.loading_replies.contains(&cid);

                    ui.horizontal_top(|ui| {
                        let (av_r, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
                        if let Some(av) = &state.comments.comments[idx].avatar {
                            paint_cover_image(ui, av, av_r, 19.0);
                        } else {
                            ui.painter().circle_filled(av_r.center(), 19.0, Color32::from_gray(45));
                        }
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            {
                                let c = &mut state.comments.comments[idx];
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(&c.author).size(13.0).strong().color(Color32::from_gray(238)));
                                    if !c.published.is_empty() {
                                        ui.label(RichText::new(&c.published).size(12.0).color(Color32::from_gray(155)));
                                    }
                                });
                                ui.add_space(2.0);
                                if !c.text.is_empty() {
                                    render_description_line(ui, &c.text, state.player.as_ref());
                                }
                                if let Some(att_url) = &c.attachment_url {
                                    ui.add_space(6.0);
                                    let (att_r, att_resp) = ui.allocate_exact_size(vec2(220.0, 138.0), Sense::click());
                                    paint_comment_media(ui, att_url, att_r, 10.0);
                                    if att_resp.on_hover_text("Open attachment").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        ui.ctx().open_url(egui::OpenUrl::new_tab(att_url.clone()));
                                    }
                                }
                                ui.add_space(6.0);
                                // Interactive YouTube comment action bar: Thumbs Up + count, Thumbs Down
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 8.0;
                                    let (lu_r, lu_resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                                    if lu_resp.hovered() {
                                        ui.painter().circle_filled(lu_r.center(), 13.0, Color32::from_white_alpha(20));
                                    }
                                    if c.liked {
                                        yt_icon(ui, lu_r.center(), 17.0, "bytes://yt-icons/thumb_up_filled.png", include_bytes!("../../../assets/yt-icons/thumb_up_filled.png"), Color32::WHITE);
                                    } else {
                                        yt_icon(ui, lu_r.center(), 17.0, "bytes://yt-icons/thumb_up.png", include_bytes!("../../../assets/yt-icons/thumb_up.png"), Color32::from_gray(205));
                                    }
                                    if lu_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        c.liked = !c.liked;
                                        if c.liked {
                                            c.disliked = false;
                                            if let Some(act) = c.like_action.clone() {
                                                comment_actions.push(act);
                                            }
                                        } else if let Some(act) = c.unlike_action.clone() {
                                            comment_actions.push(act);
                                        }
                                    }
                                    let like_txt = if c.liked && !c.likes_liked.is_empty() {
                                        c.likes_liked.as_str()
                                    } else {
                                        c.likes.as_str()
                                    };
                                    if !like_txt.is_empty() && like_txt != "0" {
                                        ui.label(RichText::new(like_txt).size(12.0).color(if c.liked { Color32::WHITE } else { Color32::from_gray(175) }));
                                    }
                                    let (ld_r, ld_resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                                    if ld_resp.hovered() {
                                        ui.painter().circle_filled(ld_r.center(), 13.0, Color32::from_white_alpha(20));
                                    }
                                    if c.disliked {
                                        yt_icon(ui, ld_r.center(), 17.0, "bytes://yt-icons/thumb_down_filled.png", include_bytes!("../../../assets/yt-icons/thumb_down_filled.png"), Color32::WHITE);
                                    } else {
                                        yt_icon(ui, ld_r.center(), 17.0, "bytes://yt-icons/thumb_down.png", include_bytes!("../../../assets/yt-icons/thumb_down.png"), Color32::from_gray(205));
                                    }
                                    if ld_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        c.disliked = !c.disliked;
                                        if c.disliked {
                                            c.liked = false;
                                            if let Some(act) = c.dislike_action.clone() {
                                                comment_actions.push(act);
                                            }
                                        } else if let Some(act) = c.undislike_action.clone() {
                                            comment_actions.push(act);
                                        }
                                    }
                                });
                            }
                            if !replies_count.is_empty() && replies_count != "0" {
                                ui.add_space(4.0);
                                let arrow = if is_open { "⌃" } else { "⌄" };
                                let rep_lbl = if replies_count == "1" {
                                    format!("1 reply  {arrow}")
                                } else {
                                    format!("{replies_count} replies  {arrow}")
                                };
                                let btn = egui::Button::new(RichText::new(rep_lbl).size(12.8).strong().color(Color32::from_rgb(62, 166, 255)))
                                    .fill(Color32::TRANSPARENT)
                                    .frame(false);
                                if ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                    toggle_open = Some(cid.clone());
                                    if !is_open && !state.comment_replies.contains_key(&cid)
                                        && let Some(tok) = rtok.clone()
                                    {
                                        reply_fetches.push((cid.clone(), tok, false));
                                    }
                                }
                                if is_open {
                                    ui.add_space(6.0);
                                    if is_loading_rep && state.comment_replies.get(&cid).is_none_or(|p| p.comments.is_empty()) {
                                        ui.horizontal(|ui| {
                                            ui.spinner();
                                            ui.label(RichText::new("Loading replies...").size(12.0).weak());
                                        });
                                    } else if let Some(rep_page) = state.comment_replies.get_mut(&cid) {
                                        for rep in &mut rep_page.comments {
                                            ui.horizontal_top(|ui| {
                                                let (rav_r, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
                                                if let Some(av) = &rep.avatar {
                                                    paint_cover_image(ui, av, rav_r, 13.0);
                                                } else {
                                                    ui.painter().circle_filled(rav_r.center(), 13.0, Color32::from_gray(45));
                                                }
                                                ui.add_space(8.0);
                                                ui.vertical(|ui| {
                                                    ui.horizontal(|ui| {
                                                        ui.label(RichText::new(&rep.author).size(12.5).strong().color(Color32::from_gray(235)));
                                                        if !rep.published.is_empty() {
                                                            ui.label(RichText::new(&rep.published).size(11.5).color(Color32::from_gray(150)));
                                                        }
                                                    });
                                                    render_description_line(ui, &rep.text, state.player.as_ref());
                                                    ui.horizontal(|ui| {
                                                        ui.spacing_mut().item_spacing.x = 6.0;
                                                        let (rlu_r, rlu_resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
                                                        if rlu_resp.hovered() {
                                                            ui.painter().circle_filled(rlu_r.center(), 11.0, Color32::from_white_alpha(20));
                                                        }
                                                        if rep.liked {
                                                            yt_icon(ui, rlu_r.center(), 15.0, "bytes://yt-icons/thumb_up_filled.png", include_bytes!("../../../assets/yt-icons/thumb_up_filled.png"), Color32::WHITE);
                                                        } else {
                                                            yt_icon(ui, rlu_r.center(), 15.0, "bytes://yt-icons/thumb_up.png", include_bytes!("../../../assets/yt-icons/thumb_up.png"), Color32::from_gray(200));
                                                        }
                                                        if rlu_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                                            rep.liked = !rep.liked;
                                                            if rep.liked {
                                                                rep.disliked = false;
                                                                if let Some(act) = rep.like_action.clone() {
                                                                    comment_actions.push(act);
                                                                }
                                                            } else if let Some(act) = rep.unlike_action.clone() {
                                                                comment_actions.push(act);
                                                            }
                                                        }
                                                        let rlike = if rep.liked && !rep.likes_liked.is_empty() { rep.likes_liked.as_str() } else { rep.likes.as_str() };
                                                        if !rlike.is_empty() && rlike != "0" {
                                                            ui.label(RichText::new(rlike).size(11.5).color(if rep.liked { Color32::WHITE } else { Color32::from_gray(170) }));
                                                        }
                                                        let (rld_r, rld_resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
                                                        if rld_resp.hovered() {
                                                            ui.painter().circle_filled(rld_r.center(), 11.0, Color32::from_white_alpha(20));
                                                        }
                                                        if rep.disliked {
                                                            yt_icon(ui, rld_r.center(), 15.0, "bytes://yt-icons/thumb_down_filled.png", include_bytes!("../../../assets/yt-icons/thumb_down_filled.png"), Color32::WHITE);
                                                        } else {
                                                            yt_icon(ui, rld_r.center(), 15.0, "bytes://yt-icons/thumb_down.png", include_bytes!("../../../assets/yt-icons/thumb_down.png"), Color32::from_gray(200));
                                                        }
                                                        if rld_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                                            rep.disliked = !rep.disliked;
                                                            if rep.disliked {
                                                                rep.liked = false;
                                                                if let Some(act) = rep.dislike_action.clone() {
                                                                    comment_actions.push(act);
                                                                }
                                                            } else if let Some(act) = rep.undislike_action.clone() {
                                                                comment_actions.push(act);
                                                            }
                                                        }
                                                    });
                                                });
                                            });
                                            ui.add_space(8.0);
                                        }
                                        if let Some(more_tok) = rep_page.continuation.clone() {
                                            if is_loading_rep {
                                                ui.spinner();
                                            } else if ui
                                                .add(egui::Button::new(RichText::new("Show more replies").size(12.2).strong().color(Color32::from_rgb(62, 166, 255))).frame(false))
                                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                                .clicked()
                                            {
                                                reply_fetches.push((cid.clone(), more_tok, true));
                                            }
                                        }
                                    }
                                }
                            }
                        });
                    });
                    ui.add_space(14.0);
                }
                if let Some(cid) = toggle_open
                    && !state.open_replies.remove(&cid)
                {
                    state.open_replies.insert(cid);
                }
                for act in comment_actions {
                    backend.request(Req::YtCommentAction(act));
                }
                for (cid, tok, append) in reply_fetches {
                    state.loading_replies.insert(cid.clone());
                    backend.request(Req::YtCommentReplies { comment_id: cid, continuation: tok, append });
                }
                if let Some(tok) = state.comments.continuation.clone() {
                    let (sentinel, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
                    if state.comments_loading {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(RichText::new("Loading more comments...").size(12.5).color(Color32::from_gray(165)));
                        });
                    } else if ui.is_rect_visible(sentinel.expand(480.0)) {
                        state.comments_loading = true;
                        backend.request(Req::YtComments {
                            video_id: w.video_id.clone(),
                            continuation: tok,
                            append: true,
                        });
                    }
                }
            }
        }
    };

    let draw_up_next = |ui: &mut Ui, state: &mut YoutubeState, nav: &mut YtNav| {
        // Live Chat (active livestreams) & Top Chat Replay (archived livestream VODs)
        if !state.live_chat_closed
            && let Some(tok) = state.live_chat_token.clone()
        {
            let is_live_now = state.plan.as_ref().is_some_and(|p| p.is_live) || state.watch.as_ref().is_some_and(|w| w.is_live);
            let now = ui.input(|i| i.time);
            if now - state.live_chat_last_poll >= 3.5 {
                state.live_chat_last_poll = now;
                if is_live_now {
                    backend.request(Req::YtLiveChat(tok));
                } else {
                    let offset_ms = (state.status.position.max(0.0) * 1000.0) as u64;
                    backend.request(Req::YtLiveChatReplay { continuation: tok, offset_ms });
                }
            }
            egui::Frame::new()
                .fill(Color32::from_rgb(15, 15, 16))
                .stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(28)))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let title = if is_live_now { "Top chat  ⌄" } else { "Top chat replay  ⌄" };
                        ui.label(RichText::new(title).size(15.0).color(Color32::WHITE));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(egui::Button::new(RichText::new("✕").size(14.5).color(Color32::from_gray(205))).frame(false))
                                .on_hover_text("Hide chat")
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                state.live_chat_closed = true;
                            }
                        });
                    });
                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical()
                        .id_salt("yt-live-chat")
                        .min_scrolled_height(380.0)
                        .max_height(420.0)
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            if state.live_chat.is_empty() {
                                ui.add_space(36.0);
                                ui.vertical_centered(|ui| {
                                    ui.spinner();
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new(if is_live_now { "Connecting to live chat..." } else { "Loading chat replay..." })
                                            .size(12.5)
                                            .color(Color32::from_gray(155)),
                                    );
                                });
                                ui.add_space(36.0);
                            } else {
                                for m in &state.live_chat {
                                    if let Some(amt) = &m.superchat_amount {
                                        egui::Frame::new()
                                            .fill(Color32::from_rgb(30, 88, 175))
                                            .corner_radius(CornerRadius::same(8))
                                            .inner_margin(egui::Margin::symmetric(10, 6))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    let (av_r, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
                                                    if let Some(av) = &m.avatar {
                                                        paint_cover_image(ui, av, av_r, 12.0);
                                                    } else {
                                                        ui.painter().circle_filled(av_r.center(), 12.0, Color32::from_gray(60));
                                                    }
                                                    ui.add_space(6.0);
                                                    ui.vertical(|ui| {
                                                        ui.label(RichText::new(format!("{}  •  {amt}", m.author)).size(12.5).strong().color(Color32::WHITE));
                                                        if !m.text.is_empty() {
                                                            ui.label(RichText::new(&m.text).size(12.5).color(Color32::from_gray(245)));
                                                        }
                                                    });
                                                });
                                            });
                                        ui.add_space(6.0);
                                    } else {
                                        ui.horizontal_top(|ui| {
                                            let (av_r, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
                                            if let Some(av) = &m.avatar {
                                                paint_cover_image(ui, av, av_r, 12.0);
                                            } else {
                                                ui.painter().circle_filled(av_r.center(), 12.0, Color32::from_gray(50));
                                            }
                                            ui.add_space(8.0);
                                            let mut job = egui::text::LayoutJob::default();
                                            let author_color = if m.is_owner {
                                                Color32::from_rgb(255, 214, 0)
                                            } else {
                                                Color32::from_gray(165)
                                            };
                                            job.append(
                                                &m.author,
                                                0.0,
                                                egui::TextFormat {
                                                    font_id: egui::FontId::proportional(12.5),
                                                    color: author_color,
                                                    ..Default::default()
                                                },
                                            );
                                            job.append(
                                                "  ",
                                                0.0,
                                                egui::TextFormat {
                                                    font_id: egui::FontId::proportional(12.5),
                                                    color: Color32::TRANSPARENT,
                                                    ..Default::default()
                                                },
                                            );
                                            job.append(
                                                &m.text,
                                                0.0,
                                                egui::TextFormat {
                                                    font_id: egui::FontId::proportional(12.8),
                                                    color: Color32::from_gray(240),
                                                    ..Default::default()
                                                },
                                            );
                                            ui.add(egui::Label::new(job).wrap());
                                        });
                                        ui.add_space(6.0);
                                    }
                                }
                            }
                        });
                    ui.add_space(6.0);
                    egui::Frame::new()
                        .fill(Color32::from_rgb(28, 28, 30))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(egui::Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            let notice = if is_live_now {
                                "Welcome to live chat! Remember to guard your privacy and abide by our community guidelines."
                            } else {
                                "Live chat replay is on. Messages that appeared when the stream was live will show up here."
                            };
                            ui.label(RichText::new(notice).size(11.5).color(Color32::from_gray(175)));
                        });
                });
            ui.add_space(10.0);
        }

        // Interactive Watch Queue card (visible whenever >= 1 video is queued)
        if !state.queue.is_empty() {
            egui::Frame::new()
                .fill(Color32::from_white_alpha(12))
                .stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(20)))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let qtitle = state.queue_title.as_deref().unwrap_or("Queue");
                        let cur_n = (state.queue_idx + 1).min(state.queue.len());
                        ui.strong(format!("{qtitle} ({cur_n}/{})", state.queue.len()));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            if ui.small_button("Clear").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                state.queue.clear();
                                state.queue_idx = 0;
                                state.queue_title = None;
                            }
                            let loop_lbl = if state.queue_loop {
                                RichText::new("🔁").color(Color32::from_rgb(62, 166, 255))
                            } else {
                                RichText::new("🔁").color(Color32::from_gray(175))
                            };
                            if ui.small_button(loop_lbl).on_hover_text(if state.queue_loop { "Loop queue: On" } else { "Loop queue: Off" }).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                state.queue_loop = !state.queue_loop;
                            }
                        });
                    });
                    ui.add_space(6.0);
                    let mut move_up: Option<usize> = None;
                    let mut move_down: Option<usize> = None;
                    let mut remove_idx: Option<usize> = None;
                    let q_len = state.queue.len();
                    egui::ScrollArea::vertical().id_salt("yt-watch-queue").max_height(240.0).show(ui, |ui| {
                        let q_clone = state.queue.clone();
                        for (idx, card) in q_clone.iter().enumerate() {
                            let active = idx == state.queue_idx;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                ui.label(RichText::new(if active { "▶" } else { "•" }).small().color(if active { Color32::from_rgb(255, 60, 60) } else { Color32::from_gray(120) }));
                                let (trect, tresp) = ui.allocate_exact_size(vec2(82.0, 46.0), Sense::click());
                                paint_cover_image(ui, &card.thumbnail, trect, 5.0);
                                if tresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                    state.queue_idx = idx;
                                    *nav = YtNav::Watch(card.video_id.clone());
                                }
                                let info_w = (ui.available_width() - 68.0).max(60.0);
                                ui.allocate_ui(vec2(info_w, 46.0), |ui| {
                                    ui.set_min_width(info_w);
                                    ui.set_max_width(info_w);
                                    ui.vertical(|ui| {
                                        let lbl = if active { RichText::new(&card.title).strong().size(12.2).color(Color32::WHITE) } else { RichText::new(&card.title).size(12.2).color(Color32::from_gray(225)) };
                                        if ui.add(egui::Label::new(lbl).truncate().sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                            state.queue_idx = idx;
                                            *nav = YtNav::Watch(card.video_id.clone());
                                        }
                                        ui.add(egui::Label::new(RichText::new(&card.channel_name).size(11.0).color(Color32::from_gray(155))).truncate());
                                    });
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing.x = 2.0;
                                    if ui.add(egui::Button::new(RichText::new("✕").size(11.0).color(Color32::from_gray(180))).frame(false)).on_hover_text("Remove").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        remove_idx = Some(idx);
                                    }
                                    if idx + 1 < q_len && ui.add(egui::Button::new(RichText::new("↓").size(11.0).color(Color32::from_gray(180))).frame(false)).on_hover_text("Move down").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        move_down = Some(idx);
                                    }
                                    if idx > 0 && ui.add(egui::Button::new(RichText::new("↑").size(11.0).color(Color32::from_gray(180))).frame(false)).on_hover_text("Move up").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        move_up = Some(idx);
                                    }
                                });
                            });
                            ui.add_space(4.0);
                        }
                    });
                    if let Some(i) = move_up
                        && i > 0
                    {
                        state.queue.swap(i, i - 1);
                        if state.queue_idx == i {
                            state.queue_idx = i - 1;
                        } else if state.queue_idx == i - 1 {
                            state.queue_idx = i;
                        }
                    }
                    if let Some(i) = move_down
                        && i + 1 < state.queue.len()
                    {
                        state.queue.swap(i, i + 1);
                        if state.queue_idx == i {
                            state.queue_idx = i + 1;
                        } else if state.queue_idx == i + 1 {
                            state.queue_idx = i;
                        }
                    }
                    if let Some(i) = remove_idx
                        && i < state.queue.len()
                    {
                        state.queue.remove(i);
                        if state.queue.is_empty() {
                            state.queue_idx = 0;
                            state.queue_title = None;
                        } else if state.queue_idx >= state.queue.len() {
                            state.queue_idx = state.queue.len() - 1;
                        }
                    }
                });
            ui.add_space(10.0);
        }

        ui.horizontal(|ui| {
            ui.strong("Up Next");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.checkbox(&mut state.autoplay, "Autoplay");
            });
        });
        ui.add_space(8.0);
        // Inline hover preview in Up Next (tracked frame-wide by finish_hover_frame).
        let allow_up_hover = state.settings.video_previews && state.save_dialog.is_none() && !ui.ctx().any_popup_open();

        if let Some(up_list) = state.watch.as_ref().map(|w| w.up_next.clone()) {
            let row_w = (ui.available_width() - 6.0).max(240.0);
            let thumb_w = (row_w * 0.44).clamp(132.0, 168.0).floor();
            let thumb_h = (thumb_w * 9.0 / 16.0).floor();
            let info_w = (row_w - thumb_w - 8.0 - 26.0).max(80.0);
            for card in &up_list {
                if state.hidden_videos.contains(&card.video_id)
                    || card.channel_id.as_ref().is_some_and(|cid| state.hidden_channels.contains(cid))
                {
                    continue;
                }
                let row_origin = ui.cursor().min;
                let row_rect = Rect::from_min_size(row_origin, vec2(row_w, thumb_h));
                let is_hov = allow_up_hover && ui.rect_contains_pointer(row_rect);
                if is_hov {
                    state.hover_seen_this_frame = Some(card.video_id.clone());
                    let hrect = row_rect.expand2(vec2(5.0, 4.0));
                    ui.painter().rect_filled(hrect, CornerRadius::same(10), Color32::from_rgba_unmultiplied(110, 82, 70, 54));
                    ui.painter().rect_stroke(hrect, CornerRadius::same(10), egui::Stroke::new(1.0, Color32::from_white_alpha(16)), egui::StrokeKind::Inside);
                }
                let is_playing_preview = is_hov
                    && state.hover_loaded_id.as_deref() == Some(card.video_id.as_str())
                    && state.hover_player.is_some();

                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let (trect, tresp) = ui.allocate_exact_size(vec2(thumb_w, thumb_h), Sense::click());
                    paint_cover_image(ui, &card.thumbnail, trect, 8.0);
                    let mut preview_pos: Option<(f64, f64)> = None;
                    if is_playing_preview
                        && let Some(hp) = &state.hover_player
                    {
                        hp.paint(ui, trect, use_opengl);
                        let st = hp.status();
                        if st.position > 1.0 && st.duration > 1.0 {
                            preview_pos = Some((st.position, st.duration));
                        }
                    }
                    // Duration / LIVE badge overlaid in bottom-right of thumbnail
                    let badge = if card.is_live { "LIVE" } else { card.duration_text.as_str() };
                    if !badge.is_empty() {
                        let bg = if card.is_live { Color32::from_rgb(204, 0, 0) } else { Color32::from_black_alpha(205) };
                        let g = ui.painter().layout_no_wrap(badge.to_owned(), egui::FontId::proportional(10.5), Color32::WHITE);
                        let br = Rect::from_min_size(pos2(trect.right() - g.size().x - 12.0, trect.bottom() - g.size().y - 8.0), g.size() + vec2(8.0, 4.0));
                        ui.painter().rect_filled(br, CornerRadius::same(4), bg);
                        ui.painter().galley(br.min + vec2(4.0, 2.0), g, Color32::WHITE);
                    }
                    // Hover Overlay Controls (Quick Actions): Watch later + Add to queue in top-right of thumbnail
                    let mut overlay_clicked = false;
                    if is_hov {
                        let wl_rect = Rect::from_min_size(pos2(trect.right() - 30.0, trect.top() + 5.0), vec2(25.0, 25.0));
                        let q_rect = Rect::from_min_size(pos2(trect.right() - 30.0, trect.top() + 34.0), vec2(25.0, 25.0));
                        let wl_resp = ui.interact(wl_rect, ui.scope_id().with(("up-wl", &card.video_id)), Sense::click());
                        let q_resp = ui.interact(q_rect, ui.scope_id().with(("up-q", &card.video_id)), Sense::click());
                        ui.painter().rect_filled(wl_rect, CornerRadius::same(6), Color32::from_black_alpha(if wl_resp.hovered() { 235 } else { 190 }));
                        yt_icon(ui, wl_rect.center(), 15.0, "bytes://yt-icons/watch_later.png", include_bytes!("../../../assets/yt-icons/watch_later.png"), Color32::WHITE);
                        ui.painter().rect_filled(q_rect, CornerRadius::same(6), Color32::from_black_alpha(if q_resp.hovered() { 235 } else { 190 }));
                        crate::ui::widgets::icon_at(ui, q_rect.center(), crate::theme::icon::LIST_PLUS, 14.0, Color32::WHITE);
                        if wl_resp.on_hover_text("Watch later").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            overlay_clicked = true;
                            state.last_saved_thumb = Some((card.video_id.clone(), card.thumbnail.clone()));
                            backend.request(Req::YtSaveToPlaylist { playlist_id: "WL".into(), video_id: card.video_id.clone() });
                        }
                        if q_resp.on_hover_text("Add to queue").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            overlay_clicked = true;
                            state.queue.push(card.clone());
                            state.saved_toast = Some("Added to queue".into());
                        }
                    }
                    if !overlay_clicked && tresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        // Seamless click-through: preserve inline preview timestamp when opening
                        if let Some((p, d)) = preview_pos
                            && !state.incognito
                        {
                            state.watch_progress.insert(card.video_id.clone(), (p, d));
                        }
                        state.stop_hover();
                        *nav = YtNav::Watch(card.video_id.clone());
                    }
                    ui.add_space(8.0);
                    ui.allocate_ui(vec2(info_w, thumb_h), |ui| {
                        ui.set_min_width(info_w);
                        ui.set_max_width(info_w);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 3.0;
                            let short_title = truncate_ellipsis(&card.title, 46);
                            let title_resp = ui
                                .add(
                                    egui::Label::new(RichText::new(&short_title).size(13.2).strong().color(Color32::from_gray(242)))
                                        .wrap()
                                        .sense(Sense::click()),
                                )
                                .on_hover_text(&card.title)
                                .on_hover_cursor(egui::CursorIcon::PointingHand);
                            if title_resp.clicked() {
                                if let Some((p, d)) = preview_pos
                                    && !state.incognito
                                {
                                    state.watch_progress.insert(card.video_id.clone(), (p, d));
                                }
                                state.stop_hover();
                                *nav = YtNav::Watch(card.video_id.clone());
                            }
                            if !card.channel_name.is_empty() {
                                let ch_resp = ui.add(
                                    egui::Label::new(RichText::new(&card.channel_name).size(12.0).color(Color32::from_gray(176)))
                                        .truncate()
                                        .sense(Sense::click()),
                                );
                                if let Some(cid) = &card.channel_id
                                    && ch_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                                {
                                    state.stop_hover();
                                    *nav = YtNav::Channel(cid.clone());
                                }
                            }
                            let sub = [card.views_text.as_str(), card.published_text.as_str()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("  •  ");
                            if !sub.is_empty() {
                                ui.add(egui::Label::new(RichText::new(sub).size(11.8).color(Color32::from_gray(162))).truncate());
                            }
                        });
                    });
                    let menu_anchor = pos2(row_rect.right() - 316.0, row_rect.bottom() + 4.0);
                    ui.scope(|ui| {
                        let v = ui.visuals_mut();
                        v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                        v.widgets.inactive.bg_stroke = egui::Stroke::NONE;
                        v.widgets.hovered.weak_bg_fill = Color32::from_white_alpha(22);
                        v.widgets.hovered.bg_stroke = egui::Stroke::NONE;
                        v.widgets.active.weak_bg_fill = Color32::from_white_alpha(30);
                        v.widgets.open.weak_bg_fill = Color32::from_white_alpha(28);
                        v.widgets.inactive.corner_radius = CornerRadius::same(14);
                        v.widgets.hovered.corner_radius = CornerRadius::same(14);
                        v.widgets.active.corner_radius = CornerRadius::same(14);
                        v.widgets.open.corner_radius = CornerRadius::same(14);
                        ui.spacing_mut().button_padding = vec2(5.0, 2.0);
                        ui.menu_button(RichText::new("⋮").size(16.0).color(Color32::from_gray(215)), |ui| {
                            ui.set_min_width(210.0);
                            ui.set_max_width(225.0);
                            if card_menu_item(ui, crate::theme::icon::LIST_PLUS, "Add to queue").clicked() {
                                state.queue.push(card.clone());
                                state.saved_toast = Some("Added to queue".into());
                                ui.close();
                            }
                            if card_menu_item(ui, crate::theme::icon::HISTORY, "Save to Watch later").clicked() {
                                state.last_saved_thumb = Some((card.video_id.clone(), card.thumbnail.clone()));
                                backend.request(Req::YtSaveToPlaylist { playlist_id: "WL".into(), video_id: card.video_id.clone() });
                                ui.close();
                            }
                            if card_menu_item(ui, crate::theme::icon::LIST_MUSIC, "Save to playlist").clicked() {
                                state.open_save_dialog(card.video_id.clone(), card.thumbnail.clone(), menu_anchor, backend);
                                ui.close();
                            }
                            if card_menu_item(ui, crate::theme::icon::CHEVRON_RIGHT, "Share").clicked() {
                                ui.ctx().copy_text(format!("https://youtu.be/{}", card.video_id));
                                state.saved_toast = Some("Link copied to clipboard".into());
                                ui.close();
                            }
                            ui.separator();
                            if card_menu_item(ui, crate::theme::icon::X, "Not interested").clicked() {
                                state.hidden_videos.insert(card.video_id.clone());
                                ui.close();
                            }
                        });
                    });
                });
                ui.add_space(8.0);
            }
            // Infinite Up Next scroll: automatically load more recommendations as user scrolls down
            if let Some((vid_id, tok)) = state
                .watch
                .as_ref()
                .and_then(|w| w.up_next_continuation.as_ref().map(|t| (w.video_id.clone(), t.clone())))
            {
                let (sentinel, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
                if state.up_next_loading {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(RichText::new("Loading more videos...").size(12.0).color(Color32::from_gray(160)));
                    });
                } else if ui.is_rect_visible(sentinel.expand(520.0)) {
                    state.up_next_loading = true;
                    backend.request(Req::YtUpNext {
                        video_id: vid_id,
                        continuation: tok,
                    });
                }
            }
        }
    };

    if two_col {
        ui.horizontal_top(|ui| {
            ui.allocate_ui(vec2(left_w, ui.available_height()), |ui| {
                ui.vertical(|ui| draw_left(ui, state, &mut nav));
            });
            ui.add_space(12.0);
            ui.allocate_ui(vec2(right_w, ui.available_height()), |ui| {
                ui.vertical(|ui| draw_up_next(ui, state, &mut nav));
            });
        });
    } else {
        ui.vertical(|ui| {
            draw_left(ui, state, &mut nav);
            ui.add_space(12.0);
            draw_up_next(ui, state, &mut nav);
        });
    }

    nav
}

fn render_description_line(ui: &mut Ui, line: &str, player: Option<&VideoPlayer>) {
    if line.is_empty() {
        ui.add_space(4.0);
        return;
    }
    let has_ts = line.split_whitespace().any(|w| parse_timestamp(w).is_some());
    if !has_ts {
        ui.label(line);
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for word in line.split_whitespace() {
            if let Some(secs) = parse_timestamp(word) {
                if ui.add(egui::Label::new(RichText::new(word).color(Color32::from_rgb(62, 166, 255))).sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                    && let Some(p) = player
                {
                    let _ = p.seek_abs(secs);
                }
            } else {
                ui.label(word);
            }
        }
    });
}

fn parse_timestamp(token: &str) -> Option<f64> {
    let clean = token.trim_matches(|c: char| !c.is_ascii_digit() && c != ':');
    let parts: Vec<&str> = clean.split(':').collect();
    match parts.as_slice() {
        [m, s] if s.len() == 2 => {
            let mm: u64 = m.parse().ok()?;
            let ss: u64 = s.parse().ok()?;
            (ss < 60).then_some((mm * 60 + ss) as f64)
        }
        [h, m, s] if m.len() == 2 && s.len() == 2 => {
            let hh: u64 = h.parse().ok()?;
            let mm: u64 = m.parse().ok()?;
            let ss: u64 = s.parse().ok()?;
            (mm < 60 && ss < 60).then_some((hh * 3600 + mm * 60 + ss) as f64)
        }
        _ => None,
    }
}


/// Edge-to-edge full-screen YouTube video surface (hides sidebar, topbar, description, and Up Next).
/// Press `F`, `Esc`, double-click, or click the exit-fullscreen button to return to the Watch page.
pub fn show_fullscreen(ui: &mut egui::Ui, state: &mut YoutubeState, use_opengl: bool) -> YtNav {
    let mut nav = YtNav::None;
    let ctx = ui.ctx().clone();
    let now = ctx.input(|i| i.time);

    let typing = ctx.egui_wants_keyboard_input();
    if ctx.input(|i| i.key_pressed(egui::Key::Escape) || (!typing && i.key_pressed(egui::Key::F))) {
        state.settings_menu = SettingsMenu::Closed;
        return YtNav::ToggleFullscreen;
    }

    // Full YouTube playback shortcuts in fullscreen
    if !typing
        && let Some(player) = &state.player
    {
        let dur = state.status.duration;
        let mut osd_msg: Option<String> = None;
        let mut toggled_play: Option<bool> = None;
        let mut toggle_cc = false;
        let mut vol_osd_set: Option<(u32, bool)> = None;
        ctx.input(|i| {
            let shift = i.modifiers.shift;
            if i.key_pressed(egui::Key::Space) || i.key_pressed(egui::Key::K) {
                let _ = player.toggle_pause();
                toggled_play = Some(state.status.paused);
            }
            if i.key_pressed(egui::Key::J) {
                let _ = player.seek_rel(-10.0);
                osd_msg = Some("⏪ -10s".into());
            } else if i.key_pressed(egui::Key::ArrowLeft) {
                let _ = player.seek_rel(-5.0);
                osd_msg = Some("⏪ -5s".into());
            }
            if i.key_pressed(egui::Key::L) {
                let _ = player.seek_rel(10.0);
                osd_msg = Some("⏩ +10s".into());
            } else if i.key_pressed(egui::Key::ArrowRight) {
                let _ = player.seek_rel(5.0);
                osd_msg = Some("⏩ +5s".into());
            }
            for (digit, key) in [
                (0, egui::Key::Num0), (1, egui::Key::Num1), (2, egui::Key::Num2),
                (3, egui::Key::Num3), (4, egui::Key::Num4), (5, egui::Key::Num5),
                (6, egui::Key::Num6), (7, egui::Key::Num7), (8, egui::Key::Num8),
                (9, egui::Key::Num9),
            ] {
                if i.key_pressed(key) && dur > 1.0 {
                    let target = dur * (digit as f64 * 0.1);
                    let _ = player.seek_abs(target);
                    osd_msg = Some(format!("{}%  ({})", digit * 10, fmt_secs(target)));
                }
            }
            if i.key_pressed(egui::Key::Comma) {
                if shift {
                    let next = (state.status.speed - 0.25).clamp(0.25, 2.0);
                    let _ = player.set_speed(next);
                    osd_msg = Some(format!("{next:.2}x"));
                } else {
                    let _ = player.frame_back_step();
                    osd_msg = Some("◀ Frame".into());
                }
            }
            if i.key_pressed(egui::Key::Period) {
                if shift {
                    let next = (state.status.speed + 0.25).clamp(0.25, 2.0);
                    let _ = player.set_speed(next);
                    osd_msg = Some(format!("{next:.2}x"));
                } else {
                    let _ = player.frame_step();
                    osd_msg = Some("Frame ▶".into());
                }
            }
            if i.key_pressed(egui::Key::X) {
                let next = if (state.status.speed - 2.0).abs() < 0.05 { 1.0 } else { 2.0 };
                let _ = player.set_speed(next);
                osd_msg = Some(if next > 1.5 { "2x".into() } else { "1x (Normal)".into() });
            }
            if i.key_pressed(egui::Key::ArrowUp) {
                let v = (state.status.volume + 5.0).clamp(0.0, 100.0);
                let _ = player.set_muted(false);
                let _ = player.set_volume(v);
                vol_osd_set = Some((v.round() as u32, v <= 0.1));
            } else if i.key_pressed(egui::Key::ArrowDown) {
                let v = (state.status.volume - 5.0).clamp(0.0, 100.0);
                let _ = player.set_volume(v);
                vol_osd_set = Some((v.round() as u32, state.status.muted || v <= 0.1));
            }
            if i.key_pressed(egui::Key::M) {
                let next = !state.status.muted;
                let _ = player.set_muted(next);
                let pct = if next { 0 } else { state.status.volume.round() as u32 };
                vol_osd_set = Some((pct, next));
            }
            if i.key_pressed(egui::Key::C) {
                toggle_cc = true;
            }
        });
        if toggle_cc
            && let Some(plan) = state.plan.clone()
            && !plan.captions.is_empty()
        {
            if state.active_caption_idx.is_some() {
                state.active_caption_idx = None;
                let _ = player.set_subtitle(None);
                osd_msg = Some("CC Off".into());
            } else {
                state.active_caption_idx = Some(0);
                let c = &plan.captions[0];
                let _ = player.add_subtitle(&c.url, &c.name, &c.lang_code);
                osd_msg = Some(format!("CC: {}", c.name));
            }
        }
        if let Some(now_playing) = toggled_play {
            state.center_anim = Some((now_playing, now));
        }
        if let Some((pct, muted)) = vol_osd_set {
            state.volume_osd = Some((pct, muted, now + 0.95));
        }
        if let Some(m) = osd_msg {
            state.show_osd(m, now);
        }
    }

    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(Color32::BLACK))
        .show(ui, |ui| {
            let rect = ui.max_rect().intersect(ctx.content_rect());
            if !rect.is_positive() {
                return;
            }
            let resp = ui.interact(rect, egui::Id::unique("yt-fullscreen-video"), Sense::click());
            if let Some(player) = &state.player {
                player.paint(ui, rect, use_opengl);
            }

            // Centered Play/Pause ripple animation
            if let Some((is_play, started)) = state.center_anim {
                let t = ((now - started) / 0.45) as f32;
                if (0.0..1.0).contains(&t) {
                    let ease = 1.0 - (1.0 - t).powi(2);
                    let r = 30.0 + ease * 24.0;
                    let alpha = (1.0 - t).clamp(0.0, 1.0);
                    ui.painter().circle_filled(rect.center(), r, Color32::from_black_alpha((175.0 * alpha) as u8));
                    let glyph = if is_play { crate::theme::icon::PLAY } else { crate::theme::icon::PAUSE };
                    crate::ui::widgets::icon_at(ui, rect.center(), glyph, 28.0 + ease * 10.0, Color32::from_white_alpha((255.0 * alpha) as u8));
                    ui.ctx().request_repaint();
                } else if t >= 1.0 {
                    state.center_anim = None;
                }
            }

            // Floating OSD badge
            if let Some((msg, until)) = &state.osd {
                let rem = *until - now;
                if rem > 0.0 {
                    let alpha = (rem / 0.25).clamp(0.0, 1.0) as f32;
                    let galley = ui.painter().layout_no_wrap(msg.clone(), egui::FontId::proportional(16.0), Color32::WHITE);
                    let pill_r = Rect::from_center_size(pos2(rect.center().x, rect.top() + 56.0), galley.size() + vec2(28.0, 14.0));
                    ui.painter().rect_filled(pill_r, CornerRadius::same(18), Color32::from_black_alpha((185.0 * alpha) as u8));
                    ui.painter().galley(pill_r.min + vec2(14.0, 7.0), galley, Color32::from_white_alpha((255.0 * alpha) as u8));
                    ui.ctx().request_repaint();
                } else {
                    state.osd = None;
                }
            }

            paint_volume_osd(ui, rect, state, now);

            let mut overlay_interacted = false;
            let is_live_fs = state.plan.as_ref().is_some_and(|p| p.is_live) || state.watch.as_ref().is_some_and(|w| w.is_live);
            let is_ended_fs = !is_live_fs
                && state.status.duration > 1.0
                && (state.status.eof || state.status.position >= state.status.duration - 0.5);
            if is_ended_fs && paint_end_screen_overlay(ui, rect, state, &mut nav) {
                overlay_interacted = true;
            }
            let hovering_fs = ui.rect_contains_pointer(rect);
            let fs_ctrl_zone = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 82.0), rect.right_bottom());
            let hovering_fs_controls = ui.rect_contains_pointer(fs_ctrl_zone);
            let mouse_idle_fs = update_player_pointer_idle(ui, rect, state, now);
            let show_controls = is_ended_fs
                || state.status.paused
                || state.settings_menu != SettingsMenu::Closed
                || (hovering_fs && (!mouse_idle_fs || hovering_fs_controls));
            if !show_controls {
                ui.ctx().set_cursor_icon(egui::CursorIcon::None);
            }
            if show_controls {
                let status = state.status.clone();
                let dur = status.duration.max(1.0);
                let mut pos = status.position.clamp(0.0, dur);
                let is_live = state.plan.as_ref().is_some_and(|p| p.is_live) || state.watch.as_ref().is_some_and(|w| w.is_live);

                // Top title fade + title
                if let Some(title) = state.watch.as_ref().map(|w| w.title.as_str()).filter(|s| !s.is_empty()) {
                    crate::ui::shell::smooth_vgradient(
                        ui.painter(),
                        Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + 80.0)),
                        Color32::from_black_alpha(180),
                        Color32::TRANSPARENT,
                    );
                    ui.painter().text(
                        pos2(rect.left() + 20.0, rect.top() + 28.0),
                        Align2::LEFT_CENTER,
                        title,
                        egui::FontId::proportional(17.0),
                        Color32::WHITE,
                    );
                }

                // Bottom fade gradient
                crate::ui::shell::smooth_vgradient(
                    ui.painter(),
                    Rect::from_min_max(pos2(rect.left(), rect.bottom() - 108.0), rect.right_bottom()),
                    Color32::TRANSPARENT,
                    Color32::from_black_alpha(215),
                );

                // Full-width red seekbar
                let bar_rect = Rect::from_min_max(pos2(rect.left() + 18.0, rect.bottom() - 68.0), pos2(rect.right() - 18.0, rect.bottom() - 50.0));
                let bar_resp = ui.interact(bar_rect, egui::Id::unique("yt-fs-seek"), Sense::click_and_drag());
                let bar_hot = bar_resp.hovered() || bar_resp.dragged();
                let half_h = if bar_hot { 3.0 } else { 2.0 };
                let cy = bar_rect.center().y;
                let track = Rect::from_min_max(pos2(bar_rect.left(), cy - half_h), pos2(bar_rect.right(), cy + half_h));
                ui.painter().rect_filled(track, CornerRadius::same(2), Color32::from_white_alpha(80));
                for seg in &state.sponsor_segments {
                    let x0 = track.left() + ((seg.start / dur).clamp(0.0, 1.0) as f32) * track.width();
                    let x1 = track.left() + ((seg.end / dur).clamp(0.0, 1.0) as f32) * track.width();
                    ui.painter().rect_filled(Rect::from_min_max(pos2(x0, track.top()), pos2(x1, track.bottom())), CornerRadius::same(1), Color32::from_rgb(0, 212, 0));
                }
                let frac = if is_live { 1.0 } else { (pos / dur).clamp(0.0, 1.0) as f32 };
                let played_x = track.left() + frac * track.width();
                ui.painter().rect_filled(Rect::from_min_max(track.left_top(), pos2(played_x, track.bottom())), CornerRadius::same(2), Color32::from_rgb(255, 20, 45));
                if !is_live {
                    ui.painter().circle_filled(pos2(played_x, cy), if bar_hot { 7.0 } else { 5.0 }, Color32::from_rgb(255, 20, 45));
                    if bar_hot
                        && let Some(ptr) = bar_resp.hover_pos()
                    {
                        let hover_sec = ((ptr.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0) as f64 * dur;
                        let tip = fmt_secs(hover_sec);
                        let cx = ptr.x.clamp(track.left() + 84.0, track.right() - 84.0);
                        if let Some(spec) = state.plan.as_ref().and_then(|p| p.storyboard_spec.as_deref()) {
                            paint_storyboard_preview(ui, spec, hover_sec, dur, pos2(cx, track.top() - 8.0), &tip);
                        }
                    }
                    if (bar_resp.clicked() || bar_resp.dragged())
                        && let Some(ptr) = bar_resp.interact_pointer_pos()
                        && let Some(player) = &state.player
                    {
                        overlay_interacted = true;
                        let target = ((ptr.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0) as f64 * dur;
                        pos = target;
                        let _ = player.seek_abs(target);
                    }
                }

                // Controls row
                let ctrl_rect = Rect::from_min_max(pos2(rect.left() + 18.0, rect.bottom() - 48.0), pos2(rect.right() - 18.0, rect.bottom() - 10.0));
                if ui.rect_contains_pointer(ctrl_rect) {
                    overlay_interacted = true;
                }
                let mut cui = ui.new_child(egui::UiBuilder::new().max_rect(ctrl_rect));
                cui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    if let Some(player) = &state.player {
                        if is_ended_fs {
                            if circle_replay_btn(ui, "Replay").clicked() {
                                overlay_interacted = true;
                                state.eof_handled = false;
                                let _ = player.seek_abs(0.0);
                                let _ = player.set_paused(false);
                            }
                        } else {
                            let pp = if status.paused { crate::theme::icon::PLAY } else { crate::theme::icon::PAUSE };
                            if circle_overlay_btn(ui, pp, if status.paused { "Play (K)" } else { "Pause (K)" }).clicked() {
                                overlay_interacted = true;
                                let _ = player.toggle_pause();
                            }
                        }
                        let vol_g = if status.muted || status.volume <= 0.1 { crate::theme::icon::VOLUME_X } else { crate::theme::icon::VOLUME_2 };
                        if circle_overlay_btn(ui, vol_g, "Mute (M)").clicked() {
                            overlay_interacted = true;
                            let _ = player.set_muted(!status.muted);
                        }
                        egui::Frame::new()
                            .fill(Color32::from_black_alpha(140))
                            .corner_radius(CornerRadius::same(19))
                            .inner_margin(egui::Margin::symmetric(14, 9))
                            .show(ui, |ui| {
                                let tstr = if is_live { "● LIVE".into() } else { format!("{} / {}", fmt_secs(pos), fmt_secs(status.duration)) };
                                ui.label(RichText::new(tstr).size(13.0).color(Color32::WHITE));
                            });
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::Frame::new()
                            .fill(Color32::from_black_alpha(140))
                            .corner_radius(CornerRadius::same(19))
                            .inner_margin(egui::Margin::symmetric(12, 5))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 10.0;
                                    let (ex_r, ex_resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                                    if ex_resp.hovered() {
                                        ui.painter().circle_filled(ex_r.center(), 14.0, Color32::from_white_alpha(24));
                                    }
                                    yt_icon(ui, ex_r.center(), 20.0, "bytes://yt-icons/fullscreen_exit.png", include_bytes!("../../../assets/yt-icons/fullscreen_exit.png"), Color32::WHITE);
                                    if ex_resp.on_hover_text("Exit full screen (f)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        overlay_interacted = true;
                                        state.settings_menu = SettingsMenu::Closed;
                                        nav = YtNav::ToggleFullscreen;
                                    }
                                    let (sg_r, sg_resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                                    if sg_resp.hovered() || state.settings_menu != SettingsMenu::Closed {
                                        ui.painter().circle_filled(sg_r.center(), 14.0, Color32::from_white_alpha(28));
                                    }
                                    yt_icon(ui, sg_r.center(), 20.0, "bytes://yt-icons/settings.png", include_bytes!("../../../assets/yt-icons/settings.png"), Color32::WHITE);
                                    if sg_resp.on_hover_text("Settings").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        overlay_interacted = true;
                                        state.settings_menu = if state.settings_menu == SettingsMenu::Closed { SettingsMenu::Main } else { SettingsMenu::Closed };
                                    }
                                    if let Some(plan) = state.plan.clone()
                                        && !plan.captions.is_empty()
                                        && let Some(player) = &state.player
                                    {
                                        let cc_on = state.active_caption_idx.is_some();
                                        let (cc_r, cc_resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                                        paint_yt_cc_icon(ui.painter(), cc_r.center(), cc_on);
                                        if cc_resp.on_hover_text("Subtitles/closed captions (c)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                            overlay_interacted = true;
                                            if cc_on {
                                                state.active_caption_idx = None;
                                                let _ = player.set_subtitle(None);
                                            } else {
                                                state.active_caption_idx = Some(0);
                                                let c = &plan.captions[0];
                                                let _ = player.add_subtitle(&c.url, &c.name, &c.lang_code);
                                            }
                                        }
                                    }
                                });
                            });
                    });
                });

                if state.settings_menu != SettingsMenu::Closed && show_watch_settings_panel(ui, rect, state, pos, now) {
                    overlay_interacted = true;
                }
            }

            if !overlay_interacted
                && let Some(player) = &state.player
            {
                if resp.double_clicked() {
                    state.settings_menu = SettingsMenu::Closed;
                    nav = YtNav::ToggleFullscreen;
                } else if resp.clicked() {
                    if state.settings_menu != SettingsMenu::Closed {
                        state.settings_menu = SettingsMenu::Closed;
                    } else {
                        let now_playing = state.status.paused;
                        let _ = player.toggle_pause();
                        state.center_anim = Some((now_playing, now));
                    }
                }
            }
        });

    nav
}

/// Toggle OS-level Always-on-Top Picture-in-Picture window mode.
/// YouTube's in-player floating translucent dark-glass Settings panel (Main + sub-views).
/// Returns `true` if the pointer is inside or interacted with the panel.
pub(super) fn show_watch_settings_panel(ui: &mut Ui, vid_rect: Rect, state: &mut YoutubeState, pos: f64, now: f64) -> bool {
    let panel_w = 278.0;
    let panel_h: f32 = match state.settings_menu {
        SettingsMenu::Main => 286.0_f32,
        SettingsMenu::SleepTimer => 270.0,
        SettingsMenu::Speed => 270.0,
        SettingsMenu::Quality => 270.0,
        SettingsMenu::Subtitles | SettingsMenu::AudioTrack => 210.0,
        SettingsMenu::Closed => return false,
    }
    .min((vid_rect.height() - 80.0).max(160.0));

    let panel_rect = Rect::from_min_size(
        pos2((vid_rect.right() - panel_w - 12.0).max(vid_rect.left() + 8.0), (vid_rect.bottom() - panel_h - 62.0).max(vid_rect.top() + 8.0)),
        vec2(panel_w, panel_h),
    );
    let status = state.status.clone();

    let toggle_row = |ui: &mut Ui, icon_txt: &str, label: &str, on: bool| -> bool {
        let w = ui.available_width();
        let (r, resp) = ui.allocate_exact_size(vec2(w, 34.0), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(8), Color32::from_white_alpha(20));
        }
        ui.painter().text(pos2(r.left() + 14.0, r.center().y), Align2::CENTER_CENTER, icon_txt, egui::FontId::proportional(14.0), Color32::from_gray(235));
        ui.painter().text(pos2(r.left() + 34.0, r.center().y), Align2::LEFT_CENTER, label, egui::FontId::proportional(13.0), Color32::WHITE);
        let sw = Rect::from_center_size(pos2(r.right() - 22.0, r.center().y), vec2(32.0, 17.0));
        ui.painter().rect_filled(sw, CornerRadius::same(9), if on { Color32::from_white_alpha(150) } else { Color32::from_white_alpha(55) });
        let kx = if on { sw.right() - 8.5 } else { sw.left() + 8.5 };
        ui.painter().circle_filled(pos2(kx, sw.center().y), 7.0, Color32::WHITE);
        resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
    };

    let nav_row = |ui: &mut Ui, icon_txt: &str, label: &str, value: &str| -> bool {
        let w = ui.available_width();
        let (r, resp) = ui.allocate_exact_size(vec2(w, 34.0), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(8), Color32::from_white_alpha(20));
        }
        ui.painter().text(pos2(r.left() + 14.0, r.center().y), Align2::CENTER_CENTER, icon_txt, egui::FontId::proportional(14.0), Color32::from_gray(235));
        ui.painter().text(pos2(r.left() + 34.0, r.center().y), Align2::LEFT_CENTER, label, egui::FontId::proportional(13.0), Color32::WHITE);
        ui.painter().text(pos2(r.right() - 20.0, r.center().y), Align2::RIGHT_CENTER, value, egui::FontId::proportional(12.5), Color32::from_gray(195));
        ui.painter().text(pos2(r.right() - 9.0, r.center().y), Align2::CENTER_CENTER, "›", egui::FontId::proportional(15.0), Color32::from_gray(195));
        resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
    };

    let sub_header = |ui: &mut Ui, title: &str| -> bool {
        let w = ui.available_width();
        let (r, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(8), Color32::from_white_alpha(18));
        }
        ui.painter().text(pos2(r.left() + 12.0, r.center().y), Align2::CENTER_CENTER, "‹", egui::FontId::proportional(18.0), Color32::WHITE);
        ui.painter().text(pos2(r.left() + 30.0, r.center().y), Align2::LEFT_CENTER, title, egui::FontId::proportional(13.5), Color32::WHITE);
        ui.add_space(2.0);
        let (sep, _) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
        ui.painter().line_segment([sep.left_center(), sep.right_center()], egui::Stroke::new(1.0, Color32::from_white_alpha(24)));
        ui.add_space(4.0);
        resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
    };

    let check_row = |ui: &mut Ui, label: &str, selected: bool| -> bool {
        let w = ui.available_width();
        let (r, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(8), Color32::from_white_alpha(20));
        }
        if selected {
            ui.painter().text(pos2(r.left() + 14.0, r.center().y), Align2::CENTER_CENTER, "✓", egui::FontId::proportional(14.0), Color32::WHITE);
        }
        ui.painter().text(pos2(r.left() + 32.0, r.center().y), Align2::LEFT_CENTER, label, egui::FontId::proportional(13.0), Color32::WHITE);
        resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
    };

    let area_resp = egui::Area::new(egui::Id::unique("yt-watch-settings-area"))
        .order(egui::Order::Foreground)
        .fixed_pos(panel_rect.min)
        .constrain(true)
        .show(ui.ctx(), |ui| {
            egui::Frame::NONE
                .fill(Color32::from_rgba_unmultiplied(18, 18, 18, 232))
                .stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(20)))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    ui.set_min_size(vec2(panel_w - 16.0, panel_h - 16.0));
                    ui.set_max_size(vec2(panel_w - 16.0, panel_h - 16.0));
                    ui.vertical(|ui| match state.settings_menu {
        SettingsMenu::Main => {
            egui::ScrollArea::vertical().id_salt("yt-settings-main").show(ui, |ui| {
                if toggle_row(ui, "◉", "Stable Volume", state.stable_volume) {
                    state.stable_volume = !state.stable_volume;
                    if let Some(p) = &state.player {
                        let _ = p.set_stable_volume(state.stable_volume);
                    }
                }
                if toggle_row(ui, "☼", "Ambient mode", state.ambient_mode) {
                    state.ambient_mode = !state.ambient_mode;
                }
                if toggle_row(ui, "🎧", "Audio-only mode", state.audio_only) {
                    state.audio_only = !state.audio_only;
                    if let Some(p) = &state.player {
                        let _ = p.set_video_enabled(!state.audio_only);
                    }
                    state.show_osd(if state.audio_only { "Audio-only mode" } else { "Video restored" }, now);
                }
                let cc_val = state
                    .active_caption_idx
                    .and_then(|idx| state.plan.as_ref()?.captions.get(idx))
                    .map(|c| c.name.clone())
                    .unwrap_or_else(|| "Off".into());
                if nav_row(ui, "CC", "Subtitles/CC", &cc_val) {
                    state.settings_menu = SettingsMenu::Subtitles;
                }
                let sleep_val = if let Some(end_t) = state.sleep_timer_end {
                    let mins = ((end_t - now).max(0.0) / 60.0).ceil() as u64;
                    format!("{mins}m")
                } else {
                    state.sleep_timer_label.clone().unwrap_or_else(|| "Off".into())
                };
                if nav_row(ui, "☾", "Sleep timer", &sleep_val) {
                    state.settings_menu = SettingsMenu::SleepTimer;
                }
                let sp_val = if (status.speed - 1.0).abs() < 0.01 { "Normal".into() } else { format!("{:.2}x", status.speed) };
                if nav_row(ui, "⏱", "Playback speed", &sp_val) {
                    state.settings_menu = SettingsMenu::Speed;
                }
                let cur_q_lbl = state
                    .plan
                    .as_ref()
                    .and_then(|p| p.videos.get(state.active_quality_idx))
                    .map(|v| v.label.clone())
                    .unwrap_or_else(|| "Auto".into());
                let q_val = if state.auto_quality { format!("Auto ({cur_q_lbl})") } else { cur_q_lbl };
                if nav_row(ui, "≡", "Quality", &q_val) {
                    state.settings_menu = SettingsMenu::Quality;
                }
                if let Some(plan) = &state.plan
                    && plan.audios.len() > 1
                {
                    let aud_val = plan.audios.get(state.active_audio_idx).and_then(|a| a.lang.as_deref()).unwrap_or("Original");
                    if nav_row(ui, "♪", "Audio track", aud_val) {
                        state.settings_menu = SettingsMenu::AudioTrack;
                    }
                }
                if toggle_row(ui, "ⓘ", "Stats for nerds", state.stats_for_nerds) {
                    state.stats_for_nerds = !state.stats_for_nerds;
                }
            });
        }
        SettingsMenu::Subtitles => {
            if sub_header(ui, "Subtitles/CC") {
                state.settings_menu = SettingsMenu::Main;
                return;
            }
            egui::ScrollArea::vertical().id_salt("yt-settings-cc").show(ui, |ui| {
                if check_row(ui, "Off", state.active_caption_idx.is_none()) {
                    state.active_caption_idx = None;
                    if let Some(p) = &state.player {
                        let _ = p.set_subtitle(None);
                    }
                    state.settings_menu = SettingsMenu::Closed;
                }
                if let Some(plan) = state.plan.clone() {
                    for (i, c) in plan.captions.iter().enumerate() {
                        if check_row(ui, &c.name, state.active_caption_idx == Some(i)) {
                            state.active_caption_idx = Some(i);
                            if let Some(p) = &state.player {
                                let _ = p.add_subtitle(&c.url, &c.name, &c.lang_code);
                                let _ = p.set_caption_style(state.settings.caption_scale as f64, state.settings.caption_bg_opacity);
                            }
                            state.settings_menu = SettingsMenu::Closed;
                        }
                    }
                }
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(4.0);
                ui.label(RichText::new("Text size").size(11.5).color(Color32::from_gray(165)));
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(5.0, 4.0);
                    for (sc, lbl) in [(0.75_f32, "75%"), (1.0, "100%"), (1.25, "125%"), (1.5, "150%")] {
                        let sel = (state.settings.caption_scale - sc).abs() < 0.05;
                        let btn = egui::Button::new(RichText::new(lbl).size(11.5).color(if sel { Color32::BLACK } else { Color32::WHITE }))
                            .fill(if sel { Color32::WHITE } else { Color32::from_white_alpha(22) })
                            .corner_radius(CornerRadius::same(10));
                        if ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            state.settings.caption_scale = sc;
                            state.settings.save();
                            if let Some(p) = &state.player {
                                let _ = p.set_caption_style(sc as f64, state.settings.caption_bg_opacity);
                            }
                        }
                    }
                });
                ui.add_space(4.0);
                ui.label(RichText::new("Background").size(11.5).color(Color32::from_gray(165)));
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(5.0, 4.0);
                    for (op, lbl) in [(0.0_f32, "None"), (0.5, "50%"), (0.75, "75%"), (1.0, "100%")] {
                        let sel = (state.settings.caption_bg_opacity - op).abs() < 0.05;
                        let btn = egui::Button::new(RichText::new(lbl).size(11.5).color(if sel { Color32::BLACK } else { Color32::WHITE }))
                            .fill(if sel { Color32::WHITE } else { Color32::from_white_alpha(22) })
                            .corner_radius(CornerRadius::same(10));
                        if ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            state.settings.caption_bg_opacity = op;
                            state.settings.save();
                            if let Some(p) = &state.player {
                                let _ = p.set_caption_style(state.settings.caption_scale as f64, op);
                            }
                        }
                    }
                });
            });
        }
        SettingsMenu::SleepTimer => {
            if sub_header(ui, "Sleep timer") {
                state.settings_menu = SettingsMenu::Main;
                return;
            }
            egui::ScrollArea::vertical().id_salt("yt-settings-sleep").show(ui, |ui| {
                if check_row(ui, "Off", state.sleep_timer_end.is_none() && !state.sleep_end_of_video) {
                    state.sleep_timer_end = None;
                    state.sleep_timer_label = None;
                    state.sleep_end_of_video = false;
                    state.settings_menu = SettingsMenu::Closed;
                }
                for mins in [10_u64, 15, 20, 30, 45, 60] {
                    let lbl = format!("{mins} minutes");
                    let sel = state.sleep_timer_label.as_deref() == Some(lbl.as_str());
                    if check_row(ui, &lbl, sel) {
                        state.sleep_timer_end = Some(now + (mins as f64) * 60.0);
                        state.sleep_timer_label = Some(lbl);
                        state.sleep_end_of_video = false;
                        state.show_osd(format!("Sleep timer: {mins}m"), now);
                        state.settings_menu = SettingsMenu::Closed;
                    }
                }
            });
        }
        SettingsMenu::Speed => {
            if sub_header(ui, "Playback speed") {
                state.settings_menu = SettingsMenu::Main;
                return;
            }
            egui::ScrollArea::vertical().id_salt("yt-settings-speed").show(ui, |ui| {
                for sp in [0.25_f64, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0] {
                    let lbl = if (sp - 1.0).abs() < 0.01 { "Normal".into() } else { format!("{sp}x") };
                    if check_row(ui, &lbl, (status.speed - sp).abs() < 0.01) {
                        if let Some(p) = &state.player {
                            let _ = p.set_speed(sp);
                        }
                        state.settings_menu = SettingsMenu::Closed;
                    }
                }
            });
        }
        SettingsMenu::Quality => {
            if sub_header(ui, "Quality") {
                state.settings_menu = SettingsMenu::Main;
                return;
            }
            egui::ScrollArea::vertical().id_salt("yt-settings-quality").show(ui, |ui| {
                if let Some(plan) = state.plan.clone() {
                    let cur_lbl = plan.videos.get(state.active_quality_idx).map(|v| v.label.as_str()).unwrap_or("Auto");
                    let auto_lbl = format!("Auto ({cur_lbl})");
                    if check_row(ui, &auto_lbl, state.auto_quality) {
                        state.auto_quality = true;
                        let target = state.auto_target_height();
                        state.active_quality_idx = plan.pick_quality_index(target);
                        let new_lbl = plan.videos.get(state.active_quality_idx).map(|v| v.label.as_str()).unwrap_or("Auto");
                        state.show_osd(format!("Quality: Auto ({new_lbl})"), now);
                        state.start_current_plan(pos);
                        state.settings_menu = SettingsMenu::Closed;
                    }
                    for (i, v) in plan.videos.iter().enumerate() {
                        let lbl = format!("{} ({})", v.label, v.codec.label());
                        if check_row(ui, &lbl, !state.auto_quality && i == state.active_quality_idx) {
                            state.auto_quality = false;
                            state.active_quality_idx = i;
                            state.preferred_height = v.quality_tier();
                            state.show_osd(format!("Quality: {}", v.label), now);
                            state.start_current_plan(pos);
                            state.settings_menu = SettingsMenu::Closed;
                        }
                    }
                }
            });
        }
        SettingsMenu::AudioTrack => {
            if sub_header(ui, "Audio track") {
                state.settings_menu = SettingsMenu::Main;
                return;
            }
            egui::ScrollArea::vertical().id_salt("yt-settings-audio").show(ui, |ui| {
                if let Some(plan) = state.plan.clone() {
                    for (i, a) in plan.audios.iter().enumerate() {
                        let lbl = a.lang.as_deref().unwrap_or("Original");
                        if check_row(ui, lbl, i == state.active_audio_idx) {
                            state.active_audio_idx = i;
                            state.start_current_plan(pos);
                            state.settings_menu = SettingsMenu::Closed;
                        }
                    }
                }
            });
        }
        SettingsMenu::Closed => {}
                    });
                });
        });

    ui.ctx().pointer_latest_pos().is_some_and(|p| area_resp.response.rect.contains(p))
}

/// Frosted circular Replay button (`↺` with centered play triangle) matching YouTube's end-of-video control.
fn circle_replay_btn(ui: &mut Ui, tip: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::click());
    let bg = if resp.hovered() { Color32::from_black_alpha(185) } else { Color32::from_black_alpha(140) };
    ui.painter().circle_filled(r.center(), 19.0, bg);
    let c = r.center();
    let rad = 7.5;
    let stroke = egui::Stroke::new(1.8, Color32::WHITE);
    let mut pts = Vec::with_capacity(28);
    for i in 0..=26 {
        let frac = i as f32 / 26.0;
        let ang = -std::f32::consts::FRAC_PI_2 - 0.55 - frac * (std::f32::consts::TAU - 1.15);
        pts.push(pos2(c.x + ang.cos() * rad, c.y + ang.sin() * rad));
    }
    ui.painter().add(egui::Shape::line(pts, stroke));
    let tip_p = pos2(c.x + (-std::f32::consts::FRAC_PI_2 - 0.55).cos() * rad, c.y + (-std::f32::consts::FRAC_PI_2 - 0.55).sin() * rad);
    ui.painter().line_segment([tip_p, tip_p + vec2(0.0, -4.2)], stroke);
    ui.painter().line_segment([tip_p, tip_p + vec2(4.2, 0.4)], stroke);
    ui.painter().add(egui::Shape::convex_polygon(
        vec![c + vec2(-2.0, -3.0), c + vec2(-2.0, 3.0), c + vec2(3.2, 0.0)],
        Color32::WHITE,
        egui::Stroke::NONE,
    ));
    resp.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// YouTube-style end-screen overlay showing up to 3 recommended videos in a centered row
/// over a dark scrim once playback reaches the end of the video.
fn paint_end_screen_overlay(ui: &mut Ui, rect: Rect, state: &YoutubeState, nav: &mut YtNav) -> bool {
    let Some(watch) = state.watch.as_ref() else { return false };
    let cards: Vec<&VideoCard> = watch
        .up_next
        .iter()
        .filter(|v| !state.hidden_videos.contains(&v.video_id) && !state.hidden_channels.contains(&v.channel_name))
        .take(3)
        .collect();
    if cards.is_empty() {
        return false;
    }

    ui.painter().rect_filled(rect, CornerRadius::same(12), Color32::from_black_alpha(210));

    let pad_x = 22.0;
    let gap = 14.0;
    let cols = cards.len();
    let usable_w = (rect.width() - pad_x * 2.0 - gap * (cols.saturating_sub(1) as f32)).max(120.0);
    let card_w = (usable_w / cols as f32).clamp(130.0, 260.0);
    let thumb_h = (card_w * 9.0 / 16.0).floor();
    let card_h = thumb_h + 72.0;
    let total_w = card_w * cols as f32 + gap * (cols.saturating_sub(1) as f32);
    let start_x = rect.center().x - total_w * 0.5;
    let avail_top = rect.top() + 18.0;
    let avail_bot = (rect.bottom() - 72.0).max(avail_top + card_h);
    let start_y = ((avail_top + avail_bot - card_h) * 0.5).max(avail_top);

    let mut interacted = false;
    for (idx, v) in cards.iter().enumerate() {
        let x = start_x + idx as f32 * (card_w + gap);
        let card_r = Rect::from_min_size(pos2(x, start_y), vec2(card_w, card_h));
        let card_resp = ui
            .interact(card_r, egui::Id::unique(("yt-endscreen-card", idx, &v.video_id)), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);

        if card_resp.hovered() {
            ui.painter().rect_filled(card_r.expand(5.0), CornerRadius::same(10), Color32::from_white_alpha(20));
        }

        let thumb_r = Rect::from_min_size(card_r.min, vec2(card_w, thumb_h));
        paint_cover_image(ui, &v.thumbnail, thumb_r, 8.0);
        if card_resp.hovered() {
            ui.painter().rect_stroke(thumb_r, CornerRadius::same(8), egui::Stroke::new(1.5, Color32::from_white_alpha(180)), egui::StrokeKind::Inside);
        }

        if !v.duration_text.is_empty() {
            let g = ui.painter().layout_no_wrap(v.duration_text.clone(), egui::FontId::proportional(11.0), Color32::WHITE);
            let badge_sz = g.size() + vec2(8.0, 4.0);
            let badge_r = Rect::from_min_size(pos2(thumb_r.right() - badge_sz.x - 6.0, thumb_r.bottom() - badge_sz.y - 6.0), badge_sz);
            ui.painter().rect_filled(badge_r, CornerRadius::same(4), Color32::from_black_alpha(205));
            ui.painter().galley(badge_r.min + vec2(4.0, 2.0), g, Color32::WHITE);
        }

        let text_r = Rect::from_min_max(pos2(card_r.left(), thumb_r.bottom() + 7.0), card_r.max);
        let mut tui = ui.new_child(egui::UiBuilder::new().max_rect(text_r));
        tui.set_clip_rect(text_r);
        tui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let title_str = if v.title.chars().count() > 48 {
                format!("{}…", v.title.chars().take(47).collect::<String>())
            } else {
                v.title.clone()
            };
            ui.add(
                egui::Label::new(RichText::new(title_str).strong().size(12.5).color(Color32::WHITE))
                    .wrap()
                    .selectable(false),
            );
            if !v.channel_name.is_empty() {
                ui.add(
                    egui::Label::new(RichText::new(&v.channel_name).size(11.5).color(Color32::from_gray(180)))
                        .truncate()
                        .selectable(false),
                );
            }
            let meta = match (v.views_text.is_empty(), v.published_text.is_empty()) {
                (false, false) => format!("{} • {}", v.views_text, v.published_text),
                (false, true) => v.views_text.clone(),
                (true, false) => v.published_text.clone(),
                (true, true) => String::new(),
            };
            if !meta.is_empty() {
                ui.add(
                    egui::Label::new(RichText::new(meta).size(11.0).color(Color32::from_gray(155)))
                        .truncate()
                        .selectable(false),
                );
            }
        });

        if card_resp.clicked() {
            *nav = YtNav::Watch(v.video_id.clone());
            interacted = true;
        }
    }

    let scrim_area = Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - 68.0));
    if ui.rect_contains_pointer(scrim_area) && ui.input(|i| i.pointer.primary_clicked()) {
        interacted = true;
    }
    interacted
}

/// Track pointer movement inside the video player; returns `true` once the cursor has
/// been stationary for >2.5 seconds (so controls + cursor auto-hide like real YouTube).
fn update_player_pointer_idle(ui: &Ui, rect: Rect, state: &mut YoutubeState, now: f64) -> bool {
    const IDLE_SECS: f64 = 2.5;
    let ptr = ui.ctx().pointer_latest_pos();
    let clicked = ui.input(|i| i.pointer.any_pressed() || i.pointer.any_down());
    let Some(p) = ptr else { return true };
    if !rect.contains(p) {
        return true;
    }
    let moved = state.last_mouse_pos.is_none_or(|prev| prev.distance(p) > 2.0);
    if moved || clicked || state.last_mouse_move <= 0.0 {
        state.last_mouse_pos = Some(p);
        state.last_mouse_move = now;
    }
    let elapsed = now - state.last_mouse_move;
    if elapsed >= IDLE_SECS {
        true
    } else {
        if !state.status.paused {
            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64((IDLE_SECS - elapsed + 0.05).max(0.05)));
        }
        false
    }
}

/// YouTube-style Volume Up/Down OSD: sleek top-center percentage box (`95%`) +
/// centered translucent dark circle with a crisp white speaker icon.
fn paint_volume_osd(ui: &Ui, rect: Rect, state: &mut YoutubeState, now: f64) {
    let Some((pct, muted, until)) = state.volume_osd else { return };
    let rem = until - now;
    if rem <= 0.0 {
        state.volume_osd = None;
        return;
    }
    let alpha = (rem / 0.25).clamp(0.0, 1.0) as f32;
    let bg_a = (190.0 * alpha) as u8;
    let fg = Color32::from_white_alpha((255.0 * alpha) as u8);

    // 1. Top-center translucent percentage badge (`95%`)
    let lbl = format!("{pct}%");
    let galley = ui.painter().layout_no_wrap(lbl, egui::FontId::proportional(15.0), fg);
    let box_sz = galley.size() + vec2(26.0, 14.0);
    let box_r = Rect::from_center_size(pos2(rect.center().x, rect.top() + 34.0), box_sz);
    ui.painter().rect_filled(box_r, CornerRadius::same(4), Color32::from_black_alpha(bg_a));
    ui.painter().galley(box_r.min + vec2(13.0, 7.0), galley, fg);

    // 2. Centered translucent dark circle with white YouTube speaker icon
    let c = rect.center();
    ui.painter().circle_filled(c, 32.0, Color32::from_black_alpha((175.0 * alpha) as u8));
    if muted || pct == 0 {
        yt_icon(ui, c, 28.0, "bytes://yt-icons/volume_mute.png", include_bytes!("../../../assets/yt-icons/volume_mute.png"), fg);
    } else {
        yt_icon(ui, c, 28.0, "bytes://yt-icons/volume_on.png", include_bytes!("../../../assets/yt-icons/volume_on.png"), fg);
    }
    ui.ctx().request_repaint();
}
