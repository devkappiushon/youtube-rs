#![allow(dead_code)]

use egui::{Align2, Color32, CornerRadius, Rect, RichText, Sense, Ui, Vec2, pos2, vec2};


use super::*;

/// or scrolling past the video player while a video is active.
pub fn show_mini_player(ctx: &egui::Context, state: &mut YoutubeState, use_opengl: bool) -> YtNav {
    let mut nav = YtNav::None;
    if !state.status.active {
        return nav;
    }
    let Some(vid_id) = state.active_video_id.clone() else { return nav };

    // Global PiP keyboard shortcuts (work whether cursor is inside or outside the PiP window)
    if !ctx.egui_wants_keyboard_input()
        && let Some(player) = &state.player
    {
        ctx.input_mut(|i| {
            let no_mod = !i.modifiers.ctrl && !i.modifiers.command && !i.modifiers.alt;
            if no_mod && i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft) {
                let _ = player.seek_rel(-5.0);
            } else if no_mod && i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight) {
                let _ = player.seek_rel(5.0);
            } else if no_mod && i.consume_key(egui::Modifiers::NONE, egui::Key::J) {
                let _ = player.seek_rel(-10.0);
            } else if no_mod && i.consume_key(egui::Modifiers::NONE, egui::Key::L) {
                let _ = player.seek_rel(10.0);
            } else if no_mod && (i.consume_key(egui::Modifiers::NONE, egui::Key::K) || i.consume_key(egui::Modifiers::NONE, egui::Key::Space)) {
                let _ = player.toggle_pause();
            } else if no_mod && i.consume_key(egui::Modifiers::NONE, egui::Key::M) {
                let _ = player.set_muted(!state.status.muted);
            } else if no_mod && (i.consume_key(egui::Modifiers::NONE, egui::Key::I) || i.consume_key(egui::Modifiers::NONE, egui::Key::P)) {
                nav = YtNav::Watch(vid_id.clone());
            } else if no_mod && i.consume_key(egui::Modifiers::NONE, egui::Key::F) {
                nav = YtNav::ToggleFullscreen;
            }
        });
    }
    let card_w = 368.0_f32;
    let vid_h = 207.0_f32; // exact 16:9
    let status = state.status.clone();
    let dur = status.duration.max(0.0);
    let pos = status.position.clamp(0.0, dur.max(0.001));
    let is_live = state.plan.as_ref().is_some_and(|p| p.is_live);
    let title = state
        .watch
        .as_ref()
        .map(|w| w.title.clone())
        .or_else(|| state.plan.as_ref().map(|p| p.title.clone()))
        .unwrap_or_else(|| "Now playing".into());
    let channel = state
        .watch
        .as_ref()
        .map(|w| w.channel_name.clone())
        .or_else(|| state.plan.as_ref().map(|p| p.author.clone()))
        .unwrap_or_default();

    let screen = ctx.content_rect();
    let default_pos = pos2((screen.right() - card_w - 18.0).max(screen.left() + 12.0), (screen.bottom() - (vid_h + 62.0) - 18.0).max(screen.top() + 12.0));

    egui::Area::new(egui::Id::unique("yt-corner-mini"))
        .order(egui::Order::Foreground)
        .default_pos(default_pos)
        .movable(true)
        .constrain(true)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(Color32::from_rgb(24, 24, 24))
                .stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(26)))
                .corner_radius(CornerRadius::same(14))
                .shadow(egui::Shadow {
                    offset: [0, 8],
                    blur: 24,
                    spread: 2,
                    color: Color32::from_black_alpha(165),
                })
                .inner_margin(egui::Margin::ZERO)
                .show(ui, |ui| {
                    ui.set_width(card_w);
                    ui.set_max_width(card_w);
                    ui.spacing_mut().item_spacing = Vec2::ZERO;

                    // 1. 16:9 live video surface (Sense::hover so dragging moves the PiP and overlay buttons receive clicks cleanly)
                    let (vrect, _vresp) = ui.allocate_exact_size(vec2(card_w, vid_h), Sense::hover());
                    ui.painter().rect_filled(
                        vrect,
                        CornerRadius { nw: 14, ne: 14, sw: 0, se: 0 },
                        Color32::BLACK,
                    );
                    if let Some(player) = &state.player {
                        player.paint(ui, vrect, use_opengl);
                    }

                    let hovered = ui.rect_contains_pointer(vrect);
                    let show_overlay = hovered || status.paused;

                    if show_overlay {
                        // Subtle dark vignette over the video when hovered or paused
                        ui.painter().rect_filled(
                            vrect,
                            CornerRadius { nw: 14, ne: 14, sw: 0, se: 0 },
                            Color32::from_black_alpha(if hovered { 105 } else { 75 }),
                        );

                        // Top-left: Expand back to Watch page
                        let exp_r = Rect::from_min_size(pos2(vrect.left() + 10.0, vrect.top() + 10.0), vec2(30.0, 30.0));
                        let exp_resp = ui.interact(exp_r, ui.scope_id().with("mini-expand"), Sense::click());
                        ui.painter().circle_filled(
                            exp_r.center(),
                            15.0,
                            Color32::from_black_alpha(if exp_resp.hovered() { 210 } else { 145 }),
                        );
                        ui.painter().text(exp_r.center(), Align2::CENTER_CENTER, "⤢", egui::FontId::proportional(15.0), Color32::WHITE);
                        if exp_resp.on_hover_text("Expand to Watch").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            nav = YtNav::Watch(vid_id.clone());
                        }

                        // Top-left + 38px: Fullscreen directly from PiP
                        let fs_r = Rect::from_min_size(pos2(vrect.left() + 46.0, vrect.top() + 10.0), vec2(30.0, 30.0));
                        let fs_resp = ui.interact(fs_r, ui.scope_id().with("mini-fs"), Sense::click());
                        ui.painter().circle_filled(
                            fs_r.center(),
                            15.0,
                            Color32::from_black_alpha(if fs_resp.hovered() { 210 } else { 145 }),
                        );
                        yt_icon(ui, fs_r.center(), 15.0, "bytes://yt-icons/fullscreen.png", include_bytes!("../../../assets/yt-icons/fullscreen.png"), Color32::WHITE);
                        if fs_resp.on_hover_text("Full screen").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            nav = YtNav::ToggleFullscreen;
                        }

                        // Top-right: Close miniplayer
                        let cls_r = Rect::from_min_size(pos2(vrect.right() - 40.0, vrect.top() + 10.0), vec2(30.0, 30.0));
                        let cls_resp = ui.interact(cls_r, ui.scope_id().with("mini-close"), Sense::click());
                        ui.painter().circle_filled(
                            cls_r.center(),
                            15.0,
                            Color32::from_black_alpha(if cls_resp.hovered() { 210 } else { 145 }),
                        );
                        ui.painter().text(cls_r.center(), Align2::CENTER_CENTER, "✕", egui::FontId::proportional(13.5), Color32::WHITE);
                        if cls_resp.on_hover_text("Close miniplayer").on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                            && let Some(player) = &state.player
                        {
                            player.stop();
                        }

                        // Center: Large circular Play / Pause button
                        let pp_r = Rect::from_center_size(vrect.center(), vec2(46.0, 46.0));
                        let pp_resp = ui.interact(pp_r, ui.scope_id().with("mini-pp"), Sense::click());
                        ui.painter().circle_filled(
                            pp_r.center(),
                            23.0,
                            Color32::from_black_alpha(if pp_resp.hovered() { 215 } else { 155 }),
                        );
                        let pp_glyph = if status.paused { crate::theme::icon::PLAY } else { crate::theme::icon::PAUSE };
                        crate::ui::widgets::icon_at(ui, pp_r.center(), pp_glyph, 20.0, Color32::WHITE);
                        if pp_resp
                            .on_hover_text(if status.paused { "Play" } else { "Pause" })
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                            && let Some(player) = &state.player
                        {
                            let _ = player.toggle_pause();
                        }

                        // Bottom-right timestamp / LIVE pill
                        let time_badge = if is_live {
                            "● LIVE".to_owned()
                        } else if dur > 0.0 {
                            format!("{} / {}", fmt_secs(pos), fmt_secs(dur))
                        } else {
                            String::new()
                        };
                        if !time_badge.is_empty() {
                            let bg = if is_live { Color32::from_rgb(204, 0, 0) } else { Color32::from_black_alpha(190) };
                            let g = ui.painter().layout_no_wrap(time_badge, egui::FontId::proportional(11.0), Color32::WHITE);
                            let br = Rect::from_min_size(pos2(vrect.right() - g.size().x - 16.0, vrect.bottom() - g.size().y - 12.0), g.size() + vec2(8.0, 4.0));
                            ui.painter().rect_filled(br, CornerRadius::same(4), bg);
                            ui.painter().galley(br.min + vec2(4.0, 2.0), g, Color32::WHITE);
                        }
                    }

                    // Interactive YouTube red progress bar along the bottom edge of the video
                    if !is_live && dur > 0.5 {
                        let bar_h = if hovered { 5.0 } else { 3.0 };
                        let hit_rect = Rect::from_min_max(pos2(vrect.left(), vrect.bottom() - 10.0), pos2(vrect.right(), vrect.bottom()));
                        let bar_rect = Rect::from_min_max(pos2(vrect.left(), vrect.bottom() - bar_h), pos2(vrect.right(), vrect.bottom()));
                        let seek_resp = ui.interact(hit_rect, ui.scope_id().with("mini-seek"), Sense::click_and_drag());
                        let frac = (pos / dur).clamp(0.0, 1.0) as f32;
                        ui.painter().rect_filled(bar_rect, CornerRadius::ZERO, Color32::from_white_alpha(65));
                        let played_rect = Rect::from_min_size(bar_rect.min, vec2(bar_rect.width() * frac, bar_rect.height()));
                        ui.painter().rect_filled(played_rect, CornerRadius::ZERO, Color32::from_rgb(255, 0, 51));
                        if hovered || seek_resp.dragged() {
                            ui.painter().circle_filled(pos2(played_rect.right(), bar_rect.center().y), 5.5, Color32::from_rgb(255, 0, 51));
                        }
                        if (seek_resp.clicked() || seek_resp.dragged())
                            && let Some(ptr) = seek_resp.interact_pointer_pos()
                            && let Some(player) = &state.player
                        {
                            let f = ((ptr.x - bar_rect.left()) / bar_rect.width().max(1.0)).clamp(0.0, 1.0) as f64;
                            let _ = player.seek_abs(f * dur);
                        }
                    }

                    // 2. Clean bottom metadata & quick-controls strip
                    egui::Frame::NONE
                        .inner_margin(egui::Margin::symmetric(12, 10))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                // Left: Title + Channel name (click to return to Watch page)
                                let text_w = (card_w - 24.0 - 148.0).max(110.0);
                                let info_resp = ui
                                    .allocate_ui(vec2(text_w, 36.0), |ui| {
                                        ui.set_min_width(text_w);
                                        ui.set_max_width(text_w);
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 2.0;
                                            let tr = ui.add(
                                                egui::Label::new(RichText::new(&title).size(13.2).strong().color(Color32::WHITE))
                                                    .truncate()
                                                    .sense(Sense::click()),
                                            );
                                            let cr = if !channel.is_empty() {
                                                Some(ui.add(
                                                    egui::Label::new(RichText::new(&channel).size(11.8).color(Color32::from_gray(165)))
                                                        .truncate()
                                                        .sense(Sense::click()),
                                                ))
                                            } else {
                                                None
                                            };
                                            tr.clicked() || cr.is_some_and(|r| r.clicked())
                                        })
                                        .inner
                                    })
                                    .inner;
                                if info_resp {
                                    nav = YtNav::Watch(vid_id.clone());
                                }

                                // Right: Compact circular Play/Pause, Mute, Expand, Fullscreen, Close buttons
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing.x = 3.0;
                                    let mini_btn = |ui: &mut Ui, glyph: &str, tip: &str| -> bool {
                                        let (r, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                                        if resp.hovered() {
                                            ui.painter().circle_filled(r.center(), 13.0, Color32::from_white_alpha(26));
                                        }
                                        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph, egui::FontId::proportional(13.5), Color32::from_gray(235));
                                        resp.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                                    };
                                    let mini_icon = |ui: &mut Ui, glyph: char, tip: &str| -> bool {
                                        let (r, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                                        if resp.hovered() {
                                            ui.painter().circle_filled(r.center(), 13.0, Color32::from_white_alpha(26));
                                        }
                                        crate::ui::widgets::icon_at(ui, r.center(), glyph, 14.5, Color32::from_gray(235));
                                        resp.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                                    };
                                    if mini_btn(ui, "✕", "Close miniplayer")
                                        && let Some(player) = &state.player
                                    {
                                        player.stop();
                                    }
                                    let (bfs_r, bfs_resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                                    if bfs_resp.hovered() {
                                        ui.painter().circle_filled(bfs_r.center(), 13.0, Color32::from_white_alpha(26));
                                    }
                                    yt_icon(ui, bfs_r.center(), 14.5, "bytes://yt-icons/fullscreen.png", include_bytes!("../../../assets/yt-icons/fullscreen.png"), Color32::from_gray(235));
                                    if bfs_resp.on_hover_text("Full screen").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        nav = YtNav::ToggleFullscreen;
                                    }
                                    if mini_btn(ui, "⤢", "Expand to Watch") {
                                        nav = YtNav::Watch(vid_id.clone());
                                    }
                                    if let Some(player) = &state.player {
                                        let mute_glyph = if status.muted { crate::theme::icon::VOLUME_X } else { crate::theme::icon::VOLUME_2 };
                                        if mini_icon(ui, mute_glyph, if status.muted { "Unmute" } else { "Mute" }) {
                                            let _ = player.set_muted(!status.muted);
                                        }
                                        let pp_glyph = if status.paused { crate::theme::icon::PLAY } else { crate::theme::icon::PAUSE };
                                        if mini_icon(ui, pp_glyph, if status.paused { "Play" } else { "Pause" }) {
                                            let _ = player.toggle_pause();
                                        }
                                    }
                                });
                            });
                        });
                });
        });
    nav
}

// ---------------------------------------------------------------------------- Shared 16:9 Grid

/// `crate::MIN_SIZE`), removes window decorations, and restores everything cleanly on exit.
pub fn toggle_os_pip(ctx: &egui::Context, state: &mut YoutubeState) {
    state.reset_overlay();
    state.os_pip = !state.os_pip;
    if state.os_pip {
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        state.pre_pip_window = Some((ctx.content_rect().size(), maximized));
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(vec2(240.0, 135.0)));
        ctx.send_viewport_cmd(egui::ViewportCommand::MaxInnerSize(vec2(1280.0, 720.0)));
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(egui::WindowLevel::AlwaysOnTop));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(480.0, 270.0)));
    } else {
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(egui::WindowLevel::Normal));
        ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(!crate::ui::titlebar::custom()));
        ctx.send_viewport_cmd(egui::ViewportCommand::MaxInnerSize(Vec2::INFINITY));
        ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(Vec2::from(crate::MIN_SIZE)));
        if let Some((size, maximized)) = state.pre_pip_window.take() {
            ctx.send_viewport_cmd(if maximized {
                egui::ViewportCommand::Maximized(true)
            } else {
                egui::ViewportCommand::InnerSize(size)
            });
        }
    }
}

/// Borderless, draggable Always-on-Top OS Picture-in-Picture surface with YouTube-style hover controls.
pub fn show_os_pip(ui: &mut egui::Ui, state: &mut YoutubeState, use_opengl: bool) {
    let ctx = ui.ctx().clone();
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        toggle_os_pip(&ctx, state);
        return;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Space) || i.key_pressed(egui::Key::K))
        && let Some(player) = &state.player
    {
        let _ = player.toggle_pause();
    }

    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(Color32::BLACK))
        .show(ui, |ui| {
            let rect = ui.max_rect().intersect(ctx.content_rect());
            if !rect.is_positive() {
                return;
            }
            let resp = ui.interact(rect, egui::Id::unique("yt-os-pip"), Sense::click_and_drag());
            if let Some(player) = &state.player {
                player.paint(ui, rect, use_opengl);
            }

            let status = state.status.clone();
            let mut control_clicked = false;
            let pointer_inside = ui.rect_contains_pointer(rect);

            if pointer_inside {
                // Smooth top & bottom scrims so PiP controls stay readable over bright video
                crate::ui::shell::smooth_vgradient(
                    ui.painter(),
                    Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + 56.0)),
                    Color32::from_black_alpha(180),
                    Color32::TRANSPARENT,
                );
                crate::ui::shell::smooth_vgradient(
                    ui.painter(),
                    Rect::from_min_max(pos2(rect.left(), rect.bottom() - 62.0), rect.max),
                    Color32::TRANSPARENT,
                    Color32::from_black_alpha(200),
                );

                // Top-right: Exit PiP (back to main window) + Close
                let exit_rect = Rect::from_min_size(pos2(rect.right() - 108.0, rect.top() + 8.0), vec2(66.0, 28.0));
                let exit_resp = ui.interact(exit_rect, egui::Id::unique("yt-os-pip-exit"), Sense::click());
                ui.painter().rect_filled(
                    exit_rect,
                    CornerRadius::same(14),
                    if exit_resp.hovered() { Color32::from_white_alpha(48) } else { Color32::from_black_alpha(165) },
                );
                ui.painter().text(exit_rect.center(), Align2::CENTER_CENTER, "↗ Expand", egui::FontId::proportional(11.5), Color32::WHITE);
                if exit_resp.on_hover_text("Back to window (Esc)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    toggle_os_pip(&ctx, state);
                    return;
                }

                let close_rect = Rect::from_min_size(pos2(rect.right() - 36.0, rect.top() + 8.0), vec2(28.0, 28.0));
                let close_resp = ui.interact(close_rect, egui::Id::unique("yt-os-pip-close"), Sense::click());
                ui.painter().circle_filled(
                    close_rect.center(),
                    14.0,
                    if close_resp.hovered() { Color32::from_rgb(210, 40, 40) } else { Color32::from_black_alpha(165) },
                );
                crate::ui::widgets::icon_at(ui, close_rect.center(), crate::theme::icon::X, 13.0, Color32::WHITE);
                if close_resp.on_hover_text("Close PiP").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    if let Some(p) = &state.player {
                        let _ = p.set_paused(true);
                    }
                    toggle_os_pip(&ctx, state);
                    return;
                }

                // Center transport controls: -10s, Play/Pause, +10s
                if let Some(player) = &state.player {
                    let c = rect.center();
                    let back_r = Rect::from_center_size(c - vec2(54.0, 0.0), vec2(36.0, 36.0));
                    let play_r = Rect::from_center_size(c, vec2(46.0, 46.0));
                    let fwd_r = Rect::from_center_size(c + vec2(54.0, 0.0), vec2(36.0, 36.0));

                    let br = ui.interact(back_r, egui::Id::unique("yt-pip-back"), Sense::click());
                    ui.painter().circle_filled(back_r.center(), 18.0, if br.hovered() { Color32::from_black_alpha(200) } else { Color32::from_black_alpha(135) });
                    crate::ui::widgets::icon_at(ui, back_r.center(), crate::theme::icon::SKIP_BACK, 16.0, Color32::WHITE);
                    if br.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        control_clicked = true;
                        let _ = player.seek_rel(-10.0);
                    }

                    let pr = ui.interact(play_r, egui::Id::unique("yt-pip-play"), Sense::click());
                    ui.painter().circle_filled(play_r.center(), 23.0, if pr.hovered() { Color32::from_black_alpha(215) } else { Color32::from_black_alpha(150) });
                    let pp = if status.paused { crate::theme::icon::PLAY } else { crate::theme::icon::PAUSE };
                    crate::ui::widgets::icon_at(ui, play_r.center(), pp, 22.0, Color32::WHITE);
                    if pr.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        control_clicked = true;
                        let _ = player.toggle_pause();
                    }

                    let fr = ui.interact(fwd_r, egui::Id::unique("yt-pip-fwd"), Sense::click());
                    ui.painter().circle_filled(fwd_r.center(), 18.0, if fr.hovered() { Color32::from_black_alpha(200) } else { Color32::from_black_alpha(135) });
                    crate::ui::widgets::icon_at(ui, fwd_r.center(), crate::theme::icon::SKIP_FORWARD, 16.0, Color32::WHITE);
                    if fr.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        control_clicked = true;
                        let _ = player.seek_rel(10.0);
                    }

                    // Bottom bar: Mute + Timestamp + interactive red seekbar
                    let mute_r = Rect::from_min_size(pos2(rect.left() + 10.0, rect.bottom() - 36.0), vec2(26.0, 22.0));
                    let mr = ui.interact(mute_r, egui::Id::unique("yt-pip-mute"), Sense::click());
                    let mg = if status.muted { crate::theme::icon::VOLUME_X } else { crate::theme::icon::VOLUME_2 };
                    crate::ui::widgets::icon_at(ui, mute_r.center(), mg, 15.0, Color32::WHITE);
                    if mr.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        control_clicked = true;
                        let _ = player.set_muted(!status.muted);
                    }

                    if status.duration > 1.0 {
                        let tstr = format!("{} / {}", fmt_secs(status.position), fmt_secs(status.duration));
                        ui.painter().text(
                            pos2(mute_r.right() + 6.0, mute_r.center().y),
                            Align2::LEFT_CENTER,
                            tstr,
                            egui::FontId::proportional(11.5),
                            Color32::from_gray(235),
                        );

                        let seek_hit = Rect::from_min_max(pos2(rect.left() + 8.0, rect.bottom() - 16.0), pos2(rect.right() - 8.0, rect.bottom()));
                        let sr = ui.interact(seek_hit, egui::Id::unique("yt-pip-seek"), Sense::click_and_drag());
                        let hot = sr.hovered() || sr.dragged();
                        let bh = if hot { 5.0 } else { 3.0 };
                        let by = rect.bottom() - 6.0;
                        let track = Rect::from_min_max(pos2(rect.left() + 10.0, by - bh * 0.5), pos2(rect.right() - 10.0, by + bh * 0.5));
                        let frac = (status.position / status.duration).clamp(0.0, 1.0) as f32;
                        ui.painter().rect_filled(track, CornerRadius::same(2), Color32::from_white_alpha(80));
                        ui.painter().rect_filled(
                            Rect::from_min_max(track.left_top(), pos2(track.left() + track.width() * frac, track.bottom())),
                            CornerRadius::same(2),
                            Color32::from_rgb(255, 24, 35),
                        );
                        if hot {
                            ui.painter().circle_filled(pos2(track.left() + track.width() * frac, track.center().y), 5.5, Color32::from_rgb(255, 24, 35));
                        }
                        if (sr.clicked() || sr.dragged())
                            && let Some(ptr) = sr.interact_pointer_pos()
                        {
                            control_clicked = true;
                            let target = ((ptr.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0) as f64 * status.duration;
                            let _ = player.seek_abs(target);
                        }
                    }
                }
            }

            // Drag the PiP window freely from anywhere on the video surface; double-click to expand.
            if !control_clicked {
                if resp.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                } else if resp.double_clicked() {
                    toggle_os_pip(&ctx, state);
                } else if resp.clicked()
                    && let Some(player) = &state.player
                {
                    let _ = player.toggle_pause();
                }
            }
        });
}

