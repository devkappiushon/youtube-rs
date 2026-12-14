#![allow(dead_code)]

use egui::{Align2, Color32, CornerRadius, Rect, RichText, Sense, Ui, pos2, vec2};

use crate::backend::{Backend, Req};

use super::*;

/// - Far-right vertically centered Up/Down navigation arrows.
pub fn show_shorts_player(ui: &mut Ui, state: &mut YoutubeState, backend: &Backend, use_opengl: bool) -> YtNav {
    let mut nav = YtNav::None;
    if state.shorts.videos.is_empty() {
        if state.loading_feed {
            skeleton_grid(ui, 1);
        } else {
            ui.label("No Shorts found.");
        }
        return nav;
    }

    let total = state.shorts.videos.len();
    if state.shorts_idx >= total {
        state.shorts_idx = 0;
    }

    // Keyboard shortcuts & debounced mouse-wheel scroll switch Shorts (real YouTube behavior).
    let now_s = ui.input(|i| i.time);
    if !ui.ctx().egui_wants_keyboard_input() {
        ui.input(|i| {
            let wheel_y = i.smooth_scroll_delta.y;
            if now_s - state.shorts_last_wheel > 0.35 && !state.shorts_comments_open {
                if wheel_y < -28.0 && state.shorts_idx + 1 < total {
                    state.shorts_idx += 1;
                    state.shorts_last_wheel = now_s;
                } else if wheel_y > 28.0 && state.shorts_idx > 0 {
                    state.shorts_idx -= 1;
                    state.shorts_last_wheel = now_s;
                }
            }
            if i.key_pressed(egui::Key::ArrowDown) && state.shorts_idx + 1 < total {
                state.shorts_idx += 1;
            } else if i.key_pressed(egui::Key::ArrowUp) && state.shorts_idx > 0 {
                state.shorts_idx -= 1;
            }
            if let Some(player) = &state.player {
                if i.key_pressed(egui::Key::Space) || i.key_pressed(egui::Key::K) {
                    let _ = player.toggle_pause();
                }
                if i.key_pressed(egui::Key::M) {
                    let _ = player.set_muted(!state.status.muted);
                }
            }
            if i.key_pressed(egui::Key::C) {
                state.shorts_comments_open = !state.shorts_comments_open;
            }
        });
    }

    let current = state.shorts.videos[state.shorts_idx].clone();
    if state.active_video_id.as_deref() != Some(current.video_id.as_str()) {
        state.open_watch(&current.video_id, backend);
    }
    // Pre-cache the next 2 Shorts in the background so scrolling plays instantaneously (no 5-6s wait).
    let prefetch_ids: Vec<String> = (1..=2)
        .filter_map(|ahead| state.shorts.videos.get(state.shorts_idx + ahead).map(|v| v.video_id.clone()))
        .collect();
    for pid in prefetch_ids {
        state.prefetch_short(&pid, backend);
    }
    if state.status.eof
        && let Some(player) = &state.player
    {
        let _ = player.seek_abs(0.0);
        let _ = player.set_paused(false);
    }

    // Determine real video aspect ratio from libmpv or PlaybackPlan (default 9:16).
    let aspect = if state.status.video_w > 0 && state.status.video_h > 0 {
        (state.status.video_w as f32 / state.status.video_h as f32).clamp(0.45, 1.78)
    } else if let Some(v) = state.plan.as_ref().and_then(|p| p.videos.get(state.active_quality_idx))
        && v.width > 0
        && v.height > 0
    {
        (v.width as f32 / v.height as f32).clamp(0.45, 1.78)
    } else {
        9.0 / 16.0
    };
    let is_slim = aspect <= 0.72;

    let avail_w = ui.available_width();
    let avail_h = (ui.ctx().content_rect().height() - 102.0).clamp(440.0, 780.0);
    let vid_h = avail_h;
    // Always reserve enough room on the right for the action column (70px),
    // the far-right Up/Down navigation arrows (56px), and any open side panel (Comments or Description).
    let side_panel_open = state.shorts_comments_open || state.show_desc;
    let comments_panel_w = 360.0_f32.min((avail_w * 0.36).max(270.0));
    let right_gutter = 160.0 + if side_panel_open { comments_panel_w + 22.0 } else { 0.0 };
    let max_vid_w = (avail_w - right_gutter - if is_slim && !side_panel_open { 220.0 } else { 20.0 }).max(240.0);
    let vid_w = (vid_h * aspect).clamp(240.0, max_vid_w);

    let full_rect = Rect::from_min_size(ui.cursor().min, vec2(avail_w, vid_h));
    let _ = ui.allocate_exact_size(vec2(avail_w, vid_h), Sense::hover());

    // Center the video within the usable area left of the right gutter.
    let usable_right = full_rect.right() - right_gutter;
    let center_x = (full_rect.left() + usable_right) * 0.5;
    let vid_x = (center_x - vid_w * 0.5).clamp(full_rect.left() + 8.0, (usable_right - vid_w).max(full_rect.left() + 8.0));
    let vid_rect = Rect::from_min_size(pos2(vid_x, full_rect.top()), vec2(vid_w, vid_h));
    let vid_resp = ui.interact(vid_rect, egui::Id::unique("yt-shorts-surface"), Sense::click());

    // Draw video surface (paint crisp thumbnail behind video while first frame buffers for instant visual feedback)
    ui.painter().rect_filled(vid_rect, CornerRadius::same(14), Color32::BLACK);
    if !current.thumbnail.is_empty() && (!state.status.active || state.status.video_w == 0 || state.status.buffering) {
        paint_cover_image(ui, &current.thumbnail, vid_rect, 14.0);
    }
    if let Some(player) = &state.player {
        player.paint(ui, vid_rect, use_opengl);
        if vid_resp.clicked() {
            let _ = player.toggle_pause();
        }
    }

    // ---- Top frosted circular controls inside video: Play/Pause, Mute + Volume slider, and `⋮` menu
    let top_bar_rect = Rect::from_min_size(vid_rect.min + vec2(12.0, 12.0), vec2(vid_w - 24.0, 40.0));
    let mut top_ui = ui.new_child(egui::UiBuilder::new().max_rect(top_bar_rect));
    top_ui.horizontal(|ui| {
        if let Some(player) = &state.player {
            let pp = if state.status.paused { crate::theme::icon::PLAY } else { crate::theme::icon::PAUSE };
            if circle_overlay_btn(ui, pp, if state.status.paused { "Play (K)" } else { "Pause (K)" }).clicked() {
                let _ = player.toggle_pause();
            }
            ui.add_space(6.0);
            // Compact frosted circular Mute button that expands a thin white slider on hover (like YouTube Shorts)
            let vol = state.status.volume;
            let vol_w = if state.volume_expanded { 114.0 } else { 38.0 };
            let (vol_rect, _) = ui.allocate_exact_size(vec2(vol_w, 38.0), Sense::hover());
            let vol_hovered = ui.rect_contains_pointer(vol_rect.expand(4.0));
            ui.painter().rect_filled(vol_rect, CornerRadius::same(19), Color32::from_black_alpha(135));
            let mute_r = Rect::from_min_size(vol_rect.min, vec2(38.0, 38.0));
            let mute_resp = ui.interact(mute_r, egui::Id::unique("yt-shorts-mute"), Sense::click());
            if state.status.muted || vol <= 0.1 {
                yt_icon(ui, mute_r.center(), 19.0, "bytes://yt-icons/volume_mute.png", include_bytes!("../../../assets/yt-icons/volume_mute.png"), Color32::WHITE);
            } else {
                yt_icon(ui, mute_r.center(), 19.0, "bytes://yt-icons/volume_on.png", include_bytes!("../../../assets/yt-icons/volume_on.png"), Color32::WHITE);
            }
            if mute_resp.on_hover_text("Mute (m)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                let _ = player.set_muted(!state.status.muted);
            }
            let mut dragging_vol = false;
            if state.volume_expanded {
                let sl_hit = Rect::from_min_max(pos2(vol_rect.left() + 38.0, vol_rect.top() + 6.0), pos2(vol_rect.right() - 12.0, vol_rect.bottom() - 6.0));
                let sl_resp = ui.interact(sl_hit, egui::Id::unique("yt-shorts-vol-slider"), Sense::click_and_drag());
                dragging_vol = sl_resp.dragged();
                let vfrac = if state.status.muted { 0.0 } else { (vol / 100.0).clamp(0.0, 1.0) as f32 };
                let tr = Rect::from_min_max(pos2(sl_hit.left(), sl_hit.center().y - 1.5), pos2(sl_hit.right(), sl_hit.center().y + 1.5));
                ui.painter().rect_filled(tr, CornerRadius::same(2), Color32::from_white_alpha(80));
                let kx = tr.left() + tr.width() * vfrac;
                ui.painter().rect_filled(Rect::from_min_max(tr.left_top(), pos2(kx, tr.bottom())), CornerRadius::same(2), Color32::WHITE);
                ui.painter().circle_filled(pos2(kx, tr.center().y), 5.5, Color32::WHITE);
                if (sl_resp.clicked() || sl_resp.dragged())
                    && let Some(ptr) = sl_resp.interact_pointer_pos()
                {
                    let nv = ((ptr.x - tr.left()) / tr.width().max(1.0)).clamp(0.0, 1.0) as f64 * 100.0;
                    let _ = player.set_muted(false);
                    let _ = player.set_volume(nv);
                }
            }
            state.volume_expanded = vol_hovered || dragging_vol;
        }
        // Top-right `⋮` Playback Settings menu (matching YouTube Shorts' real 3-dot panel)
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let pos = state.status.position;
            ui.menu_button(RichText::new("⋮").size(18.0).color(Color32::WHITE), |ui| {
                ui.set_min_width(225.0);
                if ui.button("☰  Description").clicked() {
                    state.show_desc = !state.show_desc;
                    if state.show_desc {
                        state.shorts_comments_open = false;
                    }
                    ui.close();
                }
                if ui.selectable_label(state.ambient_mode, "☼  Ambient mode").clicked() {
                    state.ambient_mode = !state.ambient_mode;
                }
                ui.menu_button("🔖  Save to playlist", |ui| {
                    if ui.button("Watch later").clicked() {
                        backend.request(Req::YtSaveToPlaylist { playlist_id: "WL".into(), video_id: current.video_id.clone() });
                        ui.close();
                    }
                    if !state.playlists.playlists.is_empty() {
                        ui.separator();
                        for pl in &state.playlists.playlists {
                            if ui.button(&pl.title).clicked() {
                                backend.request(Req::YtSaveToPlaylist { playlist_id: pl.id.clone(), video_id: current.video_id.clone() });
                                ui.close();
                            }
                        }
                    }
                });
                // Captions submenu
                if let Some(plan) = state.plan.clone()
                    && !plan.captions.is_empty()
                    && let Some(player) = &state.player
                {
                    let cc_cur = state
                        .active_caption_idx
                        .and_then(|i| plan.captions.get(i))
                        .map(|c| c.name.as_str())
                        .unwrap_or("Off");
                    ui.menu_button(format!("CC  Captions ({cc_cur})"), |ui| {
                        if ui.selectable_label(state.active_caption_idx.is_none(), "Off").clicked() {
                            state.active_caption_idx = None;
                            let _ = player.set_subtitle(None);
                            ui.close();
                        }
                        for (i, c) in plan.captions.iter().enumerate() {
                            if ui.selectable_label(state.active_caption_idx == Some(i), &c.name).clicked() {
                                state.active_caption_idx = Some(i);
                                let _ = player.add_subtitle(&c.url, &c.name, &c.lang_code);
                                ui.close();
                            }
                        }
                    });
                }
                if ui.button("⛶  Full screen").clicked() {
                    nav = YtNav::ToggleFullscreen;
                    ui.close();
                }
                // Audio Track submenu
                if let Some(plan) = state.plan.clone()
                    && plan.audios.len() > 1
                {
                    let cur_aud = plan.audios.get(state.active_audio_idx).and_then(|a| a.lang.as_deref()).unwrap_or("Original");
                    ui.menu_button(format!("🔊  Audio Track ({cur_aud})"), |ui| {
                        for (i, a) in plan.audios.iter().enumerate() {
                            let lbl = a.lang.as_deref().unwrap_or("Original");
                            if ui.selectable_label(i == state.active_audio_idx, lbl).clicked() {
                                state.active_audio_idx = i;
                                state.start_current_plan(pos);
                                ui.close();
                            }
                        }
                    });
                }
                // Quality submenu
                if let Some(plan) = state.plan.clone()
                    && !plan.videos.is_empty()
                {
                    let cur_lbl = plan.videos.get(state.active_quality_idx).map(|v| v.label.as_str()).unwrap_or("Auto");
                    let cur_q = if state.auto_quality { format!("Auto ({cur_lbl})") } else { cur_lbl.to_owned() };
                    ui.menu_button(format!("⚙  Quality ({cur_q})"), |ui| {
                        let auto_lbl = format!("Auto ({cur_lbl})");
                        if ui.selectable_label(state.auto_quality, auto_lbl).clicked() {
                            state.auto_quality = true;
                            let target = state.auto_target_height();
                            state.active_quality_idx = plan.pick_quality_index(target);
                            let new_lbl = plan.videos.get(state.active_quality_idx).map(|v| v.label.as_str()).unwrap_or("Auto");
                            state.show_osd(format!("Quality: Auto ({new_lbl})"), ui.ctx().input(|i| i.time));
                            state.start_current_plan(pos);
                            ui.close();
                        }
                        for (i, v) in plan.videos.iter().enumerate() {
                            let lbl = format!("{} ({})", v.label, v.codec.label());
                            if ui.selectable_label(!state.auto_quality && i == state.active_quality_idx, lbl).clicked() {
                                state.auto_quality = false;
                                state.active_quality_idx = i;
                                state.preferred_height = v.quality_tier();
                                state.show_osd(format!("Quality: {}", v.label), ui.ctx().input(|i| i.time));
                                state.start_current_plan(pos);
                                ui.close();
                            }
                        }
                    });
                }
                // Playback speed submenu
                if let Some(player) = &state.player {
                    let sp_cur = if (state.status.speed - 1.0).abs() < 0.01 { "Normal".into() } else { format!("{:.2}x", state.status.speed) };
                    ui.menu_button(format!("⏱  Playback speed ({sp_cur})"), |ui| {
                        for sp in [0.5_f64, 0.75, 1.0, 1.25, 1.5, 2.0] {
                            let lbl = if (sp - 1.0).abs() < 0.01 { "Normal".into() } else { format!("{sp}x") };
                            if ui.selectable_label((state.status.speed - sp).abs() < 0.01, lbl).clicked() {
                                let _ = player.set_speed(sp);
                                ui.close();
                            }
                        }
                    });
                }
                ui.separator();
                if ui.button("⬇  Download Short").clicked() {
                    state.start_download(current.video_id.clone(), current.title.clone(), backend);
                    ui.close();
                }
                if ui.button("↗  Open in full Watch page").clicked() {
                    nav = YtNav::Watch(current.video_id.clone());
                    ui.close();
                }
            });
        });
    });

    // ---- Thin interactive red progress bar along bottom edge of video
    let dur = state.status.duration.max(1.0);
    let frac = (state.status.position / dur).clamp(0.0, 1.0) as f32;
    let seek_hit = Rect::from_min_max(pos2(vid_rect.left() + 8.0, vid_rect.bottom() - 12.0), pos2(vid_rect.right() - 8.0, vid_rect.bottom()));
    let seek_resp = ui.interact(seek_hit, egui::Id::unique("yt-shorts-seek"), Sense::click_and_drag());
    let bar_h = if seek_resp.hovered() || seek_resp.dragged() { 4.5 } else { 2.5 };
    let track = Rect::from_min_max(pos2(seek_hit.left(), vid_rect.bottom() - bar_h - 2.0), pos2(seek_hit.right(), vid_rect.bottom() - 2.0));
    ui.painter().rect_filled(track, CornerRadius::same(2), Color32::from_white_alpha(60));
    ui.painter().rect_filled(
        Rect::from_min_max(track.left_top(), pos2(track.left() + track.width() * frac, track.bottom())),
        CornerRadius::same(2),
        Color32::from_rgb(255, 35, 35),
    );
    if (seek_resp.clicked() || seek_resp.dragged())
        && let Some(ptr) = seek_resp.interact_pointer_pos()
        && let Some(player) = &state.player
    {
        let target = ((ptr.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0) as f64 * dur;
        let _ = player.seek_abs(target);
    }

    // ---- Channel, Subscribe & Title details (matching real YouTube Shorts):
    // When side panel is closed & room exists on the left -> cleanly outside bottom-left;
    // When Comments/Description panel is open or window is narrow -> neatly overlaid inside bottom of video with smooth gradient.
    let details_rect = if is_slim && !side_panel_open && (vid_rect.left() - full_rect.left()) >= 220.0 {
        Rect::from_min_max(
            pos2(full_rect.left() + 12.0, vid_rect.bottom() - 115.0),
            pos2(vid_rect.left() - 16.0, vid_rect.bottom() - 8.0),
        )
    } else {
        let grad_r = Rect::from_min_max(pos2(vid_rect.left(), vid_rect.bottom() - 135.0), vid_rect.right_bottom());
        crate::ui::shell::smooth_vgradient(ui.painter(), grad_r, Color32::TRANSPARENT, Color32::from_black_alpha(205));
        Rect::from_min_max(
            pos2(vid_rect.left() + 14.0, vid_rect.bottom() - 106.0),
            pos2(vid_rect.right() - 14.0, vid_rect.bottom() - 14.0),
        )
    };
    let watch_info = state.watch.clone();
    let mut det_ui = ui.new_child(egui::UiBuilder::new().max_rect(details_rect));
    det_ui.vertical(|ui| {
        ui.horizontal(|ui| {
            let av = watch_info.as_ref().and_then(|w| w.channel_avatar.as_deref()).or(current.channel_avatar.as_deref());
            if let Some(av_url) = av {
                let (ar, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
                paint_cover_image(ui, av_url, ar, 15.0);
                ui.add_space(6.0);
            }
            let cname = watch_info
                .as_ref()
                .map(|w| w.channel_name.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or(current.channel_name.as_str());
            if !cname.is_empty()
                && ui.add(egui::Label::new(RichText::new(cname).strong().color(Color32::WHITE)).sense(Sense::click())).clicked()
                && let Some(cid) = watch_info.as_ref().and_then(|w| w.channel_id.clone()).or(current.channel_id.clone())
            {
                nav = YtNav::Channel(cid);
            }
            if let Some(w) = &watch_info
                && let Some(cid) = &w.channel_id
            {
                ui.add_space(6.0);
                let sub_btn = egui::Button::new(RichText::new(if w.subscribed { "Subscribed" } else { "Subscribe" }).small().strong().color(if w.subscribed { Color32::WHITE } else { Color32::BLACK }))
                    .fill(if w.subscribed { Color32::from_white_alpha(32) } else { Color32::WHITE })
                    .corner_radius(CornerRadius::same(14));
                if ui.add(sub_btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    backend.request(Req::YtSubscribe { channel_id: cid.clone(), on: !w.subscribed });
                }
            }
        });
        ui.add_space(6.0);
        let title = watch_info
            .as_ref()
            .map(|w| w.title.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(current.title.as_str());
        ui.add(egui::Label::new(RichText::new(title).size(14.5).strong().color(Color32::WHITE)).wrap());
    });

    // ---- Adjacent Right Action Column (70px wide, guaranteed clear of far-right Up/Down arrows)
    let action_x = vid_rect.right() + 14.0;
    let action_rect = Rect::from_min_size(pos2(action_x, (vid_rect.bottom() - 400.0).max(vid_rect.top())), vec2(74.0, 395.0));
    let mut act_ui = ui.new_child(egui::UiBuilder::new().max_rect(action_rect));
    act_ui.vertical_centered(|ui| {
        let liked = watch_info.as_ref().is_some_and(|w| w.liked);
        let disliked = watch_info.as_ref().is_some_and(|w| w.disliked);
        let like_lbl = watch_info.as_ref().map(|w| w.like_count.as_str()).filter(|s| !s.is_empty()).unwrap_or("Like");
        let like_resp = if liked {
            shorts_icon_btn(ui, "bytes://yt-icons/thumb_up_filled.png", include_bytes!("../../../assets/yt-icons/thumb_up_filled.png"), like_lbl, true)
        } else {
            shorts_icon_btn(ui, "bytes://yt-icons/thumb_up.png", include_bytes!("../../../assets/yt-icons/thumb_up.png"), like_lbl, false)
        };
        if like_resp.clicked() {
            let next = if liked { None } else { Some(true) };
            if let Some(wm) = &mut state.watch {
                wm.liked = !liked;
                if wm.liked {
                    wm.disliked = false;
                }
            }
            backend.request(Req::YtRate { video_id: current.video_id.clone(), like: next });
        }
        ui.add_space(10.0);
        let dislike_lbl = state.dislikes.filter(|&n| n > 0).map(fmt_compact).unwrap_or_else(|| "Dislike".into());
        let dislike_resp = if disliked {
            shorts_icon_btn(ui, "bytes://yt-icons/thumb_down_filled.png", include_bytes!("../../../assets/yt-icons/thumb_down_filled.png"), &dislike_lbl, true)
        } else {
            shorts_icon_btn(ui, "bytes://yt-icons/thumb_down.png", include_bytes!("../../../assets/yt-icons/thumb_down.png"), &dislike_lbl, false)
        };
        if dislike_resp.clicked() {
            let next = if disliked { None } else { Some(false) };
            if let Some(wm) = &mut state.watch {
                wm.disliked = !disliked;
                if wm.disliked {
                    wm.liked = false;
                }
            }
            backend.request(Req::YtRate { video_id: current.video_id.clone(), like: next });
        }
        ui.add_space(10.0);
        let cmt_resp = shorts_icon_btn(ui, "bytes://yt-icons/comment_filled.png", include_bytes!("../../../assets/yt-icons/comment_filled.png"), "Comments", state.shorts_comments_open);
        if cmt_resp.clicked() {
            state.shorts_comments_open = !state.shorts_comments_open;
            if state.shorts_comments_open {
                state.show_desc = false;
            }
        }
        ui.add_space(8.0);
        // Save / Bookmark button
        let (sv_r, sv_resp) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::click());
        let sv_bg = if state.save_dialog.is_some() {
            Color32::WHITE
        } else if sv_resp.hovered() {
            Color32::from_white_alpha(40)
        } else {
            Color32::from_white_alpha(24)
        };
        ui.painter().circle_filled(sv_r.center(), 24.0, sv_bg);
        paint_bookmark_icon(ui.painter(), sv_r.center(), state.save_dialog.is_some());
        ui.add_space(2.0);
        ui.add(egui::Label::new(RichText::new("Save").size(12.0).color(Color32::from_gray(232))).extend());
        if sv_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            let thumb = format!("https://i.ytimg.com/vi/{}/oar2.jpg", current.video_id);
            state.open_save_dialog(current.video_id.clone(), thumb, sv_r.left_top() - vec2(320.0, 0.0), backend);
        }
        ui.add_space(8.0);
        if shorts_icon_btn(ui, "bytes://yt-icons/share_filled.png", include_bytes!("../../../assets/yt-icons/share_filled.png"), "Share", state.share_open).clicked() {
            state.share_target = Some((current.video_id.clone(), true));
            state.share_open = true;
        }
    });

    // Auto-fetch more Shorts when approaching the end of the loaded list.
    if state.shorts_idx + 3 >= total
        && !state.loading_feed
        && let Some(tok) = state.shorts.continuation.clone()
        && state.last_continuation.as_deref() != Some(tok.as_str())
    {
        state.last_continuation = Some(tok.clone());
        state.loading_feed = true;
        backend.request(Req::YtShorts(Some(tok)));
    }

    // ---- Far-right vertically centered Up / Down navigation arrows (direct hit rects, never clipped)
    let up_rect = Rect::from_center_size(pos2(full_rect.right() - 32.0, full_rect.center().y - 32.0), vec2(48.0, 48.0));
    let dn_rect = Rect::from_center_size(pos2(full_rect.right() - 32.0, full_rect.center().y + 32.0), vec2(48.0, 48.0));

    let can_up = state.shorts_idx > 0;
    let up_resp = ui.interact(up_rect, egui::Id::unique("yt-shorts-nav-up"), if can_up { Sense::click() } else { Sense::hover() });
    let up_bg = if !can_up {
        Color32::from_white_alpha(8)
    } else if up_resp.hovered() {
        Color32::from_white_alpha(46)
    } else {
        Color32::from_white_alpha(22)
    };
    ui.painter().circle_filled(up_rect.center(), 24.0, up_bg);
    ui.painter().text(
        up_rect.center(),
        Align2::CENTER_CENTER,
        "↑",
        egui::FontId::proportional(20.0),
        if can_up { Color32::WHITE } else { Color32::from_gray(95) },
    );
    if can_up && up_resp.on_hover_text("Previous Short (↑)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        state.shorts_idx = state.shorts_idx.saturating_sub(1);
        let next_id = state.shorts.videos[state.shorts_idx].video_id.clone();
        state.open_watch(&next_id, backend);
        ui.ctx().request_repaint();
    }

    let can_dn = state.shorts_idx + 1 < total;
    let dn_resp = ui.interact(dn_rect, egui::Id::unique("yt-shorts-nav-down"), if can_dn { Sense::click() } else { Sense::hover() });
    let dn_bg = if !can_dn {
        Color32::from_white_alpha(8)
    } else if dn_resp.hovered() {
        Color32::from_white_alpha(46)
    } else {
        Color32::from_white_alpha(22)
    };
    ui.painter().circle_filled(dn_rect.center(), 24.0, dn_bg);
    ui.painter().text(
        dn_rect.center(),
        Align2::CENTER_CENTER,
        "↓",
        egui::FontId::proportional(20.0),
        if can_dn { Color32::WHITE } else { Color32::from_gray(95) },
    );
    if can_dn && dn_resp.on_hover_text("Next Short (↓)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        state.shorts_idx += 1;
        let next_id = state.shorts.videos[state.shorts_idx].video_id.clone();
        state.open_watch(&next_id, backend);
        ui.ctx().request_repaint();
    }

    // Native YouTube Shorts Comments side panel (floating beside the Short, matching real YouTube)
    if state.shorts_comments_open {
        let vid_id = current.video_id.clone();
        if state.comments_requested_for.as_deref() != Some(vid_id.as_str())
            && let Some(tok) = state.watch.as_ref().and_then(|w| w.comments_token.clone())
        {
            state.comments_requested_for = Some(vid_id.clone());
            state.comments_loading = true;
            backend.request(Req::YtComments {
                video_id: vid_id.clone(),
                continuation: tok,
                append: false,
            });
        }
        let panel_w = comments_panel_w;
        let panel_h = (vid_h - 16.0).max(320.0);
        let desired_x = vid_rect.right() + 84.0;
        let max_x = (full_rect.right() - panel_w - 60.0).max(full_rect.left() + 8.0);
        let panel_pos = pos2(desired_x.min(max_x), full_rect.top() + 8.0);
        egui::Area::new(egui::Id::unique("yt-shorts-comments-panel"))
            .order(egui::Order::Foreground)
            .fixed_pos(panel_pos)
            .constrain(true)
            .show(ui.ctx(), |ui| {
                egui::Frame::NONE
                    .fill(Color32::from_rgb(20, 20, 22))
                    .stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(26)))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(14))
                    .show(ui, |ui| {
                        ui.set_min_size(vec2(panel_w - 28.0, panel_h - 28.0));
                        ui.set_max_size(vec2(panel_w - 28.0, panel_h - 28.0));
                        ui.horizontal(|ui| {
                            let hdr = if !state.comments.total_text.is_empty() {
                                state.comments.total_text.clone()
                            } else if !state.comments.comments.is_empty() {
                                format!("Comments ({})", state.comments.comments.len())
                            } else {
                                "Comments".into()
                            };
                            ui.label(RichText::new(hdr).size(15.5).strong().color(Color32::WHITE));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add(egui::Button::new(RichText::new("✕").size(15.0).color(Color32::from_gray(215))).frame(false))
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .clicked()
                                {
                                    state.shorts_comments_open = false;
                                }
                            });
                        });
                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(6.0);
                        egui::ScrollArea::vertical().id_salt("yt-shorts-comments-scroll").show(ui, |ui| {
                            if state.comments_loading && state.comments.comments.is_empty() {
                                ui.add_space(24.0);
                                ui.vertical_centered(|ui| {
                                    ui.spinner();
                                    ui.add_space(6.0);
                                    ui.label(RichText::new("Loading comments...").weak());
                                });
                            } else if state.comments.comments.is_empty() {
                                ui.add_space(24.0);
                                ui.vertical_centered(|ui| {
                                    ui.label(RichText::new("No comments yet.").weak());
                                });
                            } else {
                                let mut acts: Vec<String> = Vec::new();
                                for c in &mut state.comments.comments {
                                    ui.horizontal_top(|ui| {
                                        let (av_r, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
                                        if let Some(av) = &c.avatar {
                                            paint_cover_image(ui, av, av_r, 15.0);
                                        } else {
                                            ui.painter().circle_filled(av_r.center(), 15.0, Color32::from_gray(45));
                                        }
                                        ui.add_space(8.0);
                                        ui.vertical(|ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(RichText::new(&c.author).size(12.2).strong().color(Color32::from_gray(235)));
                                                if !c.published.is_empty() {
                                                    ui.label(RichText::new(&c.published).size(11.2).color(Color32::from_gray(150)));
                                                }
                                            });
                                            if !c.text.is_empty() {
                                                ui.add(egui::Label::new(RichText::new(&c.text).size(12.8).color(Color32::from_gray(240))).wrap());
                                            }
                                            if let Some(att_url) = &c.attachment_url {
                                                ui.add_space(5.0);
                                                let (att_r, att_resp) = ui.allocate_exact_size(vec2(180.0, 114.0), Sense::click());
                                                paint_comment_media(ui, att_url, att_r, 8.0);
                                                if att_resp.on_hover_text("Open attachment").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                                    ui.ctx().open_url(egui::OpenUrl::new_tab(att_url.clone()));
                                                }
                                            }
                                            ui.add_space(4.0);
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = 6.0;
                                                let (lr, lresp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
                                                if c.liked {
                                                    yt_icon(ui, lr.center(), 15.0, "bytes://yt-icons/thumb_up_filled.png", include_bytes!("../../../assets/yt-icons/thumb_up_filled.png"), Color32::WHITE);
                                                } else {
                                                    yt_icon(ui, lr.center(), 15.0, "bytes://yt-icons/thumb_up.png", include_bytes!("../../../assets/yt-icons/thumb_up.png"), Color32::from_gray(195));
                                                }
                                                if lresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                                    c.liked = !c.liked;
                                                    if c.liked {
                                                        c.disliked = false;
                                                        if let Some(a) = c.like_action.clone() {
                                                            acts.push(a);
                                                        }
                                                    } else if let Some(a) = c.unlike_action.clone() {
                                                        acts.push(a);
                                                    }
                                                }
                                                let ltxt = if c.liked && !c.likes_liked.is_empty() { c.likes_liked.as_str() } else { c.likes.as_str() };
                                                if !ltxt.is_empty() && ltxt != "0" {
                                                    ui.label(RichText::new(ltxt).size(11.5).color(Color32::from_gray(170)));
                                                }
                                            });
                                        });
                                    });
                                    ui.add_space(10.0);
                                }
                                for a in acts {
                                    backend.request(Req::YtCommentAction(a));
                                }
                                if let Some(tok) = state.comments.continuation.clone() {
                                    let (sentinel, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
                                    if state.comments_loading {
                                        ui.horizontal(|ui| {
                                            ui.spinner();
                                            ui.label(RichText::new("Loading more...").size(12.0).color(Color32::from_gray(165)));
                                        });
                                    } else if ui.is_rect_visible(sentinel.expand(320.0)) {
                                        state.comments_loading = true;
                                        backend.request(Req::YtComments { video_id: vid_id.clone(), continuation: tok, append: true });
                                    }
                                }
                            }
                        });
                    });
            });
    }

    // Floating Description side panel (occupies the same right-side slot as Comments so it never pushes the Short off-screen!)
    if state.show_desc && !state.shorts_comments_open {
        let panel_w = comments_panel_w;
        let panel_h = (vid_h - 16.0).max(320.0);
        let desired_x = vid_rect.right() + 84.0;
        let max_x = (full_rect.right() - panel_w - 60.0).max(full_rect.left() + 8.0);
        let panel_pos = pos2(desired_x.min(max_x), full_rect.top() + 8.0);
        egui::Area::new(egui::Id::unique("yt-shorts-desc-panel"))
            .order(egui::Order::Foreground)
            .fixed_pos(panel_pos)
            .constrain(true)
            .show(ui.ctx(), |ui| {
                egui::Frame::NONE
                    .fill(Color32::from_rgb(20, 20, 22))
                    .stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(26)))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(14))
                    .show(ui, |ui| {
                        ui.set_min_size(vec2(panel_w - 28.0, panel_h - 28.0));
                        ui.set_max_size(vec2(panel_w - 28.0, panel_h - 28.0));
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Description").size(15.5).strong().color(Color32::WHITE));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add(egui::Button::new(RichText::new("✕").size(15.0).color(Color32::from_gray(215))).frame(false))
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .clicked()
                                {
                                    state.show_desc = false;
                                }
                            });
                        });
                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(8.0);
                        egui::ScrollArea::vertical().id_salt("yt-shorts-desc-scroll").show(ui, |ui| {
                            if let Some(w) = &watch_info {
                                if !w.title.is_empty() {
                                    ui.add(egui::Label::new(RichText::new(&w.title).size(14.0).strong().color(Color32::WHITE)).wrap());
                                    ui.add_space(8.0);
                                }
                                let meta = [w.views_text.as_str(), w.published_text.as_str()]
                                    .into_iter()
                                    .filter(|s| !s.is_empty())
                                    .collect::<Vec<_>>()
                                    .join("  •  ");
                                if !meta.is_empty() {
                                    ui.label(RichText::new(meta).size(12.0).color(Color32::from_gray(165)));
                                    ui.add_space(8.0);
                                }
                                if !w.description.is_empty() {
                                    ui.add(egui::Label::new(RichText::new(&w.description).size(13.0).color(Color32::from_gray(225))).wrap());
                                } else {
                                    ui.label(RichText::new("No description.").weak());
                                }
                            } else {
                                ui.label(RichText::new("Loading description...").weak());
                            }
                        });
                    });
            });
    }

    nav
}

pub(super) fn circle_overlay_btn(ui: &mut Ui, glyph: char, tooltip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::click());
    let bg = if resp.hovered() { Color32::from_black_alpha(185) } else { Color32::from_black_alpha(130) };
    ui.painter().circle_filled(rect.center(), 19.0, bg);
    crate::ui::widgets::icon_at(ui, rect.center(), glyph, 16.0, Color32::WHITE);
    resp.on_hover_text(tooltip).on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn shorts_icon_btn(ui: &mut Ui, uri: &'static str, bytes: &'static [u8], label: &str, active: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::click());
    let bg = if active {
        Color32::WHITE
    } else if resp.hovered() {
        Color32::from_white_alpha(40)
    } else {
        Color32::from_white_alpha(24)
    };
    let fg = if active { Color32::BLACK } else { Color32::WHITE };
    ui.painter().circle_filled(rect.center(), 24.0, bg);
    yt_icon(ui, rect.center(), 22.0, uri, bytes, fg);
    ui.add_space(2.0);
    ui.add(egui::Label::new(RichText::new(label).size(12.0).color(Color32::from_gray(232))).extend());
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

