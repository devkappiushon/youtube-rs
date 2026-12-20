#![allow(dead_code)]

use egui::{Align2, Color32, CornerRadius, Rect, RichText, Sense, Ui, pos2, vec2};

use crate::backend::{Backend, Req};

use super::*;

mod layout;
mod description;
mod settings;

pub(super) fn merge_feed(feed: &mut FeedPage, index: &mut usize, page: &FeedPage) {
    // Explicit refresh clears the queue first. Otherwise keep the current clip,
    // including any navigation that happened while a page was in flight.
    append_unique(feed, page);
    let discard = index.saturating_sub(200).min(feed.videos.len());
    feed.videos.drain(..discard);
    *index -= discard;
}

fn preload_depth(bps: u64, stalled: bool) -> usize {
    match bps {
        _ if stalled => 0,
        0 => 2,
        1..250_000 => 0,
        250_000..600_000 => 1,
        600_000..1_500_000 => 3,
        _ => short_cache::AHEAD,
    }
}

fn wheel_step(events: &[egui::Event], pointer: Option<egui::Pos2>, bounds: Rect, panel: Option<Rect>) -> isize {
    let Some(pos) = pointer else { return 0 };
    if !bounds.contains(pos) || panel.is_some_and(|rect| rect.contains(pos)) {
        return 0;
    }
    events.iter().find_map(|event| {
        let egui::Event::MouseWheel { delta, modifiers, source, .. } = event else { return None };
        if modifiers.any() || *source == egui::MouseWheelSource::Momentum || delta.y.abs() <= delta.x.abs() {
            return None;
        }
        Some(if delta.y < 0.0 { 1 } else { -1 })
    }).unwrap_or(0)
}

pub fn show_shorts_player(ui: &mut Ui, state: &mut YoutubeState, backend: &Backend, use_opengl: bool) -> YtNav {
    let mut nav = YtNav::None;
    if state.shorts.videos.is_empty() {
        if state.loading_feed {
            layout::Layout::loading(ui);
        } else {
            ui.vertical_centered(|ui| {
                ui.label(crate::tr!("yt-no-shorts"));
                if ui.button(crate::tr!("yt-retry")).clicked() {
                    state.loading_feed = true;
                    backend.request(Req::YtShorts(None));
                }
            });
        }
        return nav;
    }

    let total = state.shorts.videos.len();
    if state.shorts_idx >= total {
        state.shorts_idx = 0;
    }

    let now_s = ui.input(|i| i.time);
    let can_navigate = !ui.ctx().any_popup_open() && state.save_dialog.is_none()
        && !state.share_open && !state.shortcuts_open;
    if can_navigate && !ui.ctx().text_edit_focused() {
        ui.input(|i| {
            if i.key_pressed(egui::Key::ArrowDown) && state.shorts_idx + 1 < total {
                state.shorts_idx += 1;
                state.shorts_last_wheel = now_s;
            } else if i.key_pressed(egui::Key::ArrowUp) && state.shorts_idx > 0 {
                state.shorts_idx -= 1;
                state.shorts_last_wheel = now_s;
            }
            if let Some(player) = &state.player {
                if i.key_pressed(egui::Key::Space) || i.key_pressed(egui::Key::K) {
                    let _ = player.toggle_pause();
                }
                if let Some(delta) = watch::seek_shortcut(i) {
                    let _ = player.seek_rel(f64::from(delta));
                    watch::record_seek(&mut state.seek_anim, delta, now_s);
                }
                if i.key_pressed(egui::Key::M) {
                    let _ = player.set_muted(!state.status.muted);
                }
            }
            if i.key_pressed(egui::Key::Escape) {
                state.shorts_comments_open = false;
                state.show_desc = false;
            }
            if i.key_pressed(egui::Key::C) {
                state.shorts_comments_open = !state.shorts_comments_open;
                state.show_desc = false;
            }
        });
    }

    let mut current = state.shorts.videos[state.shorts_idx].clone();
    if state.active_video_id.as_deref() != Some(current.video_id.as_str()) {
        state.open_watch(&current.video_id, backend);
    }
    let target = state.target_height();
    if state.settings.data_saver {
        state.short_cache.clear();
    } else {
        let ahead = preload_depth(state.last_net_bps, state.status.buffering || state.error.is_some());
        state.short_cache.update(&state.shorts.videos[state.shorts_idx + 1..], backend, target, ahead);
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
    let panel_open = state.shorts_comments_open || state.show_desc;
    let layout = layout::Layout::allocate(ui, aspect, panel_open);
    // Reserve wheel events inside the panel for the comments/description
    // scroll area. Outside it a wheel notch still navigates the feed.
    if can_navigate {
        let bounds = ui.clip_rect().intersect(ui.max_rect());
        let step = ui.input(|i| wheel_step(&i.events, i.pointer.hover_pos(), bounds, panel_open.then_some(layout.panel)));
        if step != 0 {
            ui.input_mut(|i| i.smooth_scroll_delta.y = 0.0);
            let ready = now_s - state.shorts_last_wheel > 0.35;
            state.shorts_last_wheel = now_s;
            let next = state.shorts_idx.saturating_add_signed(step).min(total - 1);
            if ready && next != state.shorts_idx {
                state.shorts_idx = next;
                let id = state.shorts.videos[next].video_id.clone();
                state.open_watch(&id, backend);
                ui.ctx().request_discard("Short changed");
                ui.ctx().request_repaint();
                return nav;
            }
        }
    }
    let vid_rect = layout.video;
    state.warm_next(ui, vid_rect, use_opengl);
    let vid_w = vid_rect.width();
    let vid_resp = ui.interact(vid_rect, egui::Id::unique("yt-shorts-surface"), Sense::click());

    // Draw video surface (paint crisp thumbnail behind video while first frame buffers for instant visual feedback)
    ui.painter().rect_filled(vid_rect, CornerRadius::same(14), Color32::BLACK);
    if let Some(player) = &state.player {
        // Register the render callback even before libmpv reports frame dimensions.
        player.paint(ui, vid_rect, use_opengl);
        if vid_resp.clicked() && state.error.is_none() && !state.loading_watch {
            let _ = player.toggle_pause();
        }
    }
    if !current.thumbnail.is_empty() && (!state.status.active || state.status.video_w == 0) {
        paint_cover_image(ui, &current.thumbnail, vid_rect, 14.0);
    }

    // Fade the new frame in without moving the overlay hit targets.
    let key = ui.scope_id().with("shorts-first-frame");
    let ready = state.status.video_w > 0 && !state.loading_watch;
    let elapsed = ui.ctx().data_mut(|data| {
        let mut frame = data.get_temp::<(String, f64)>(key).unwrap_or_default();
        if frame.0 != current.video_id || !ready {
            frame = (current.video_id.clone(), now_s);
            data.insert_temp(key, frame.clone());
        }
        now_s - frame.1
    });
    if ready && elapsed < 0.18 {
        ui.painter().rect_filled(vid_rect, 14, Color32::from_black_alpha((135.0 * (1.0 - elapsed / 0.18)) as u8));
        ui.ctx().request_repaint();
    }

    // ---- Top frosted circular controls inside video: Play/Pause, Mute + Volume slider, and `⋮` menu
    let top_bar_rect = Rect::from_min_size(vid_rect.min + vec2(12.0, 12.0), vec2(vid_w - 24.0, 40.0));
    let mut top_ui = ui.new_child(egui::UiBuilder::new().max_rect(top_bar_rect));
    if vid_w < 170.0 {
        top_ui.spacing_mut().item_spacing.x = 0.0;
    }
    top_ui.horizontal(|ui| {
        if let Some(player) = &state.player {
            let pp = if state.status.paused { crate::theme::icon::PLAY } else { crate::theme::icon::PAUSE };
            if circle_overlay_btn(ui, pp, if state.status.paused { crate::tr!("yt-play-key") } else { crate::tr!("yt-pause-key") }).clicked() {
                let _ = player.toggle_pause();
            }
            if vid_w >= 170.0 { ui.add_space(6.0); }
            // Compact frosted circular Mute button that expands a thin white slider on hover (like YouTube Shorts)
            let vol = state.status.volume;
            let expanded = state.volume_expanded && vid_w >= 240.0;
            let vol_w = if expanded { 114.0 } else { 38.0 };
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
            if mute_resp.on_hover_text(crate::tr!("yt-mute-key")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                let _ = player.set_muted(!state.status.muted);
            }
            let mut dragging_vol = false;
            if expanded {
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
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let more = circle_overlay_btn(ui, crate::theme::icon::ELLIPSIS_VERTICAL, crate::tr!("ui-more-options"));
            nav = settings::show(&more, state, backend, &current, layout.panel.left() > vid_rect.right() && (state.show_desc || state.shorts_comments_open));
        });
    });

    watch::paint_seek_feedback(ui, vid_rect, &mut state.seek_anim, now_s);
    state.playback_notice(ui, vid_rect);
    if (state.status.buffering || state.loading_watch || state.status.video_w == 0)
        && state.error.is_none() && !state.reconnecting()
    {
        ui.painter().circle_filled(vid_rect.center(), 24.0, Color32::from_black_alpha(155));
        let spinner = Rect::from_center_size(vid_rect.center(), vec2(32.0, 32.0));
        egui::Spinner::new().color(Color32::WHITE).paint_at(ui, spinner);
        ui.interact(spinner, ui.scope_id().with("shorts-buffering"), Sense::hover()).on_hover_text(crate::tr!("yt-buffering"));
    }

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
    if let Some(ptr) = seek_resp.hover_pos().or_else(|| seek_resp.interact_pointer_pos()) {
        watch::timeline_preview(ui, state, track, ptr.x, dur);
    }
    if (seek_resp.clicked() || seek_resp.dragged())
        && let Some(ptr) = seek_resp.interact_pointer_pos()
        && let Some(player) = &state.player
    {
        let target = ((ptr.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0) as f64 * dur;
        let _ = player.seek_abs(target);
    }

    let details_rect = layout.details;
    // Reel sequence cards often contain only an ID and thumbnail. The player
    // response already has the title and author before Watch details arrive.
    if let Some(plan) = state.plan.as_ref().filter(|p| p.video_id == current.video_id) {
        if current.title.is_empty() {
            current.title.clone_from(&plan.title);
        }
        if current.channel_name.is_empty() {
            current.channel_name.clone_from(&plan.author);
        }
        if current.channel_id.is_none() && !plan.channel_id.is_empty() {
            current.channel_id = Some(plan.channel_id.clone());
        }
    }
    let watch_info = state.watch.clone();
    let mut det_ui = ui.new_child(egui::UiBuilder::new().max_rect(details_rect));
    det_ui.shrink_clip_rect(details_rect);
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
            let subscription = watch_info.as_ref().and_then(|w| w.channel_id.as_ref().map(|id| (id, w.subscribed)));
            let (channel, subscribe) = channel_row(ui, cname, subscription.map(|(_, on)| on));
            if channel.clicked()
                && let Some(cid) = watch_info.as_ref().and_then(|w| w.channel_id.clone()).or(current.channel_id.clone())
            {
                nav = YtNav::Channel(cid);
            }
            if subscribe && let Some((cid, on)) = subscription {
                backend.request(Req::YtSubscribe { channel_id: cid.clone(), on: !on });
            }
        });
        ui.add_space(6.0);
        let title = watch_info
            .as_ref()
            .map(|w| w.title.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(current.title.as_str());
        if ui.add(egui::Label::new(RichText::new(title).size(16.0).strong().color(Color32::WHITE)).truncate().sense(Sense::click()))
            .on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
        {
            state.shorts_comments_open = false;
            state.show_desc = true;
        }
    });

    let mut act_ui = ui.new_child(egui::UiBuilder::new().max_rect(layout.actions));
    act_ui.spacing_mut().item_spacing.y = 2.0;
    act_ui.vertical_centered(|ui| {
        let liked = watch_info.as_ref().is_some_and(|w| w.liked);
        let disliked = watch_info.as_ref().is_some_and(|w| w.disliked);
        let like_lbl = watch_info.as_ref().map(|w| w.like_count.as_str()).filter(|s| !s.is_empty()).unwrap_or(crate::tr!("ui-like"));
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
        let dislike_lbl = state.dislikes.filter(|&n| n > 0).map(fmt_compact).unwrap_or_else(|| crate::tr!("yt-short-dislike").into());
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
        let cmt_resp = shorts_icon_btn(ui, "bytes://yt-icons/comment_filled.png", include_bytes!("../../../assets/yt-icons/comment_filled.png"), crate::tr!("shorts-comments"), state.shorts_comments_open).on_hover_text(crate::tr!("yt-short-comments"));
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
        ui.add(egui::Label::new(RichText::new(crate::tr!("yt-short-save")).size(12.0).color(Color32::from_gray(232))).extend());
        if sv_resp.on_hover_text(crate::tr!("shorts-save")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            let thumb = format!("https://i.ytimg.com/vi/{}/oar2.jpg", current.video_id);
            state.open_save_dialog(current.video_id.clone(), thumb, sv_r.left_top() - vec2(320.0, 0.0), backend);
        }
        ui.add_space(8.0);
        if shorts_icon_btn(ui, "bytes://yt-icons/share_filled.png", include_bytes!("../../../assets/yt-icons/share_filled.png"), crate::tr!("ui-share"), state.share_open).clicked() {
            state.share_target = Some((current.video_id.clone(), true));
            state.share_open = true;
        }
    });

    // Auto-fetch more Shorts when approaching the end of the loaded list.
    if state.shorts_idx + 2 * short_cache::AHEAD + 1 >= total
        && !state.loading_feed
        && let Some(tok) = state.shorts.continuation.clone()
        && state.last_continuation.as_deref() != Some(tok.as_str())
    {
        state.last_continuation = Some(tok.clone());
        state.loading_feed = true;
        backend.request(Req::YtShorts(Some(tok)));
    }

    let up_rect = layout.up;
    let dn_rect = layout.down;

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
    if can_up && up_resp.on_hover_text(crate::tr!("yt-prev-short")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        state.shorts_idx = state.shorts_idx.saturating_sub(1);
        let next_id = state.shorts.videos[state.shorts_idx].video_id.clone();
        state.open_watch(&next_id, backend);
        ui.ctx().request_repaint();
        return nav;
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
    if can_dn && dn_resp.on_hover_text(crate::tr!("yt-next-short")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        state.shorts_idx += 1;
        let next_id = state.shorts.videos[state.shorts_idx].video_id.clone();
        state.open_watch(&next_id, backend);
        ui.ctx().request_repaint();
        return nav;
    }

    if panel_open != (state.shorts_comments_open || state.show_desc) {
        ui.ctx().request_repaint();
        return nav;
    }
    let panel_w = layout.panel.width();
    let panel_h = layout.panel.height();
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
        ui.scope_builder(
            egui::UiBuilder::new().id_salt("yt-shorts-comments-panel").max_rect(layout.panel),
            |ui| {
                ui.shrink_clip_rect(layout.panel);
                egui::Frame::NONE
                    .fill(Color32::from_rgb(20, 20, 22))
                    .stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(26)))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(14))
                    .show(ui, |ui| {
                        ui.set_min_size(vec2(panel_w - 30.0, panel_h - 30.0));
                        ui.set_max_size(vec2(panel_w - 30.0, panel_h - 30.0));
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(crate::tr!("shorts-comments")).size(18.0).strong().color(Color32::WHITE));
                            let count = state.comments.total_text.split_whitespace().find(|part| part.starts_with(char::is_numeric));
                            if let Some(count) = count {
                                ui.label(RichText::new(count).size(14.0).color(Color32::from_gray(170)));
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add(egui::Button::new(RichText::new("✕").size(15.0).color(Color32::from_gray(215))).frame(false))
                                    .on_hover_text(crate::tr!("ui-close"))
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
                        egui::ScrollArea::vertical().id_salt(("yt-shorts-comments-scroll", &vid_id)).show(ui, |ui| {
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
                                            ui.set_width(ui.available_width());
                                            ui.horizontal(|ui| {
                                                ui.add(egui::Label::new(RichText::new(&c.author).size(12.2).strong().color(Color32::from_gray(235))).truncate());
                                                if !c.published.is_empty() {
                                                    ui.add(egui::Label::new(RichText::new(&c.published).size(11.2).color(Color32::from_gray(150))).truncate());
                                                }
                                            });
                                            if !c.text.is_empty() {
                                                ui.add(egui::Label::new(RichText::new(&c.text).size(12.8).color(Color32::from_gray(240))).wrap());
                                            }
                                            if let Some(att_url) = &c.attachment_url {
                                                ui.add_space(5.0);
                                                let (att_r, att_resp) = ui.allocate_exact_size(vec2(ui.available_width().min(180.0), 114.0), Sense::click());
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
            },
        );
    }

    if state.show_desc && !state.shorts_comments_open {
        state.show_desc = !description::show(ui, layout.panel, watch_info.as_ref(), &current);
    }

    nav
}

fn channel_row(ui: &mut Ui, name: &str, subscribed: Option<bool>) -> (egui::Response, bool) {
    // Reserve the translated button's width before letting the channel name consume the row.
    let button = subscribed.map(|on| {
        let label = if on { crate::tr!("ui-subscribed") } else { crate::tr!("ui-subscribe") };
        let text = RichText::new(label).small().strong().color(if on { Color32::WHITE } else { Color32::BLACK });
        let galley = egui::WidgetText::from(text).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Button);
        let width = galley.size().x + 2.0 * ui.spacing().button_padding.x;
        let button = egui::Button::new(galley)
            .fill(if on { Color32::from_white_alpha(32) } else { Color32::WHITE })
            .corner_radius(CornerRadius::same(14));
        (width, button)
    });
    let reserve = button.as_ref().map_or(0.0, |(width, _)| width + ui.spacing().item_spacing.x);
    let name_width = (ui.available_width() - reserve).max(0.0);
    let channel = ui.scope(|ui| {
        ui.set_max_width(name_width);
        ui.add(egui::Label::new(RichText::new(name).strong().color(Color32::WHITE)).truncate().sense(Sense::click()))
    }).inner;
    let clicked = button.is_some_and(|(_, button)| ui.add(button).on_hover_cursor(egui::CursorIcon::PointingHand).clicked());
    (channel, clicked)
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
    resp.on_hover_text(label).on_hover_cursor(egui::CursorIcon::PointingHand)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preload_depth_backs_off_on_slow_connections() {
        assert_eq!(preload_depth(0, false), 2);
        assert_eq!(preload_depth(90_000, false), 0);
        assert_eq!(preload_depth(2_000_000, false), 6);
        assert_eq!(preload_depth(2_000_000, true), 0);
    }

    #[test]
    fn late_recommendations_keep_the_clicked_short_and_deduplicate() {
        let card = |id: &str| VideoCard { video_id: id.into(), ..Default::default() };
        let mut feed = FeedPage { videos: vec![card("dune")], ..Default::default() };
        let mut idx = 0;
        let page = FeedPage { videos: vec![card("dogs"), card("dune")], ..Default::default() };
        merge_feed(&mut feed, &mut idx, &page);
        assert_eq!(feed.videos[idx].video_id, "dune");
        assert_eq!(feed.videos.len(), 2);
        idx = 1;
        merge_feed(&mut feed, &mut idx, &page);
        assert_eq!(feed.videos[idx].video_id, "dogs");
    }

    #[test]
    fn comments_own_only_wheel_events_over_the_panel() {
        let bounds = Rect::from_min_max(pos2(0., 0.), pos2(900., 600.));
        let panel = Rect::from_min_max(pos2(550., 0.), pos2(840., 600.));
        let events = [egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line, delta: vec2(0., -1.),
            phase: egui::TouchPhase::Move, modifiers: egui::Modifiers::NONE,
            source: egui::MouseWheelSource::Unknown,
        }];
        let step = |x| wheel_step(&events, Some(pos2(x, 200.)), bounds, Some(panel));
        assert_eq!(step(200.), 1);
        assert_eq!(step(700.), 0);
        assert_eq!(step(870.), 1);
        assert_eq!(step(-10.), 0);
    }

    #[test]
    fn long_channel_leaves_room_for_subscription() {
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |ui| {
            for width in [192.0, 320.0] {
                for on in [true, false] {
                    ui.scope(|ui| {
                        ui.set_width(width);
                        let right = ui.max_rect().right();
                        ui.horizontal(|ui| {
                            ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
                            let (name, _) = channel_row(ui, &"Channel قناة ".repeat(25), Some(on));
                            assert!(name.rect.width() > 0.0);
                            assert!(ui.min_rect().right() <= right + 1.0, "row {:?} exceeds {right}", ui.min_rect());
                            assert!(ui.min_rect().right() - name.rect.right() > 40.0);
                        });
                    });
                }
            }
        }).drop_without_applying_deltas();
    }
}
