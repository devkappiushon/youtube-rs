#![allow(dead_code)]

use egui::{Align2, Color32, CornerRadius, Rect, RichText, Sense, Ui, Vec2, pos2, vec2};

use crate::backend::{Backend, Req};

use super::*;

/// header `"Save to..."`, playlist rows with rounded cover thumbnails + privacy subtitle +
/// filled/outline bookmark icon on the right, and a `+ New playlist` pill button at the bottom.
pub fn show_save_dialog(ctx: &egui::Context, state: &mut YoutubeState, backend: &Backend) {
    let Some(mut dlg) = state.save_dialog.clone() else { return };
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        state.save_dialog = None;
        return;
    }

    let screen = ctx.content_rect();
    let pop_w = 320.0;
    let pop_h_est = 390.0;
    let x = dlg.anchor.x.clamp(screen.left() + 12.0, (screen.right() - pop_w - 12.0).max(screen.left() + 12.0));
    let y = dlg.anchor.y.clamp(screen.top() + 56.0, (screen.bottom() - pop_h_est - 12.0).max(screen.top() + 56.0));

    let mut close = false;
    let area_resp = egui::Area::new(egui::Id::unique("yt-save-to-dialog"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos2(x, y))
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgb(33, 33, 33))
                .corner_radius(CornerRadius::same(12))
                .stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(24)))
                .shadow(egui::Shadow {
                    offset: [0, 8],
                    blur: 24,
                    spread: 2,
                    color: Color32::from_black_alpha(160),
                })
                .inner_margin(egui::Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    ui.set_width(pop_w - 28.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Save to...").size(16.0).strong().color(Color32::WHITE));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("✕").size(14.0).color(Color32::from_gray(200)))
                                        .frame(false),
                                )
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                close = true;
                            }
                        });
                    });
                    ui.add_space(10.0);

                    // Build list: Watch later always first, then user playlists
                    let wl_thumb = state
                        .watch_later
                        .cover
                        .clone()
                        .unwrap_or_else(|| dlg.thumbnail.clone());
                    let mut entries: Vec<(String, String, String, String)> =
                        vec![("WL".into(), "Watch later".into(), "Private".into(), wl_thumb)];
                    for pl in &state.playlists.playlists {
                        if pl.id != "WL" && pl.id != "VLWL" {
                            let sub = if pl.subtitle.is_empty() { "Private".into() } else { pl.subtitle.clone() };
                            let th = if pl.thumbnail.is_empty() { dlg.thumbnail.clone() } else { pl.thumbnail.clone() };
                            entries.push((pl.id.clone(), pl.title.clone(), sub, th));
                        }
                    }

                    egui::ScrollArea::vertical()
                        .id_salt("yt-save-dialog-scroll")
                        .max_height(280.0)
                        .show(ui, |ui| {
                            if state.playlists.playlists.is_empty() && state.loading_feed {
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    ui.label(RichText::new("Loading playlists...").small().weak());
                                });
                                ui.add_space(6.0);
                            }
                            for (pid, title, subtitle, thumb) in &entries {
                                let saved = dlg.saved_playlists.contains(pid);
                                let row_w = ui.available_width();
                                let (rect, resp) = ui.allocate_exact_size(vec2(row_w, 52.0), Sense::click());
                                if resp.hovered() {
                                    ui.painter().rect_filled(rect, CornerRadius::same(8), Color32::from_white_alpha(18));
                                }
                                let t_rect = Rect::from_min_size(pos2(rect.left() + 4.0, rect.center().y - 18.0), vec2(48.0, 36.0));
                                paint_cover_image(ui, thumb, t_rect, 6.0);

                                let text_left = t_rect.right() + 12.0;
                                let bm_center = pos2(rect.right() - 16.0, rect.center().y);
                                let text_rect = Rect::from_min_max(
                                    pos2(text_left, rect.top() + 6.0),
                                    pos2(bm_center.x - 16.0, rect.bottom() - 6.0),
                                );
                                let mut t_ui = ui.new_child(egui::UiBuilder::new().max_rect(text_rect));
                                t_ui.vertical(|ui| {
                                    ui.add(egui::Label::new(RichText::new(title).size(13.5).color(Color32::WHITE)).truncate());
                                    ui.add(egui::Label::new(RichText::new(subtitle).size(11.5).color(Color32::from_gray(165))).truncate());
                                });

                                paint_bookmark_icon(ui.painter(), bm_center, saved);

                                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                    dlg.saved_playlists.insert(pid.clone());
                                    state.last_saved_thumb = Some((dlg.video_id.clone(), dlg.thumbnail.clone()));
                                    backend.request(Req::YtSaveToPlaylist {
                                        playlist_id: pid.clone(),
                                        video_id: dlg.video_id.clone(),
                                    });
                                }
                            }
                        });

                    ui.add_space(10.0);
                    if !dlg.creating_new {
                        let new_btn = egui::Button::new(RichText::new("+   New playlist").size(13.5).strong().color(Color32::WHITE))
                            .fill(Color32::from_white_alpha(26))
                            .corner_radius(CornerRadius::same(18))
                            .min_size(vec2(ui.available_width(), 36.0));
                        if ui.add(new_btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            dlg.creating_new = true;
                        }
                    } else {
                        ui.add(
                            egui::TextEdit::singleline(&mut dlg.new_title)
                                .hint_text("Playlist title")
                                .desired_width(ui.available_width()),
                        );
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let can_create = !dlg.new_title.trim().is_empty();
                                let create_btn = egui::Button::new(RichText::new("Create").strong().color(Color32::BLACK))
                                    .fill(if can_create { Color32::WHITE } else { Color32::from_gray(120) })
                                    .corner_radius(CornerRadius::same(16));
                                if ui.add_enabled(can_create, create_btn).clicked() {
                                    let t = dlg.new_title.trim().to_owned();
                                    state.last_saved_thumb = Some((dlg.video_id.clone(), dlg.thumbnail.clone()));
                                    backend.request(Req::YtCreatePlaylist {
                                        title: t,
                                        video_id: dlg.video_id.clone(),
                                    });
                                }
                                if ui.button("Cancel").clicked() {
                                    dlg.creating_new = false;
                                    dlg.new_title.clear();
                                }
                            });
                        });
                    }
                });
        });

    // Close when clicking outside the popover
    let clicked_outside = ctx.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !area_resp.response.rect.contains(p))
    });
    if close || clicked_outside {
        state.save_dialog = None;
    } else {
        state.save_dialog = Some(dlg);
    }
}

/// YouTube-style floating Keyboard Shortcuts cheat-sheet modal (`Shift+?`).
pub fn show_shortcuts_modal(ctx: &egui::Context, state: &mut YoutubeState) {
    if !state.shortcuts_open {
        return;
    }
    let screen = ctx.content_rect();
    let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));

    // Dimmed backdrop scrim
    egui::Area::new(egui::Id::unique("yt-shortcuts-scrim"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(r, CornerRadius::ZERO, Color32::from_black_alpha(155));
            if resp.clicked() {
                close = true;
            }
        });

    let modal_w = 680.0_f32.min(screen.width() - 32.0);
    let area_resp = egui::Area::new(egui::Id::unique("yt-shortcuts-modal"))
        .order(egui::Order::Tooltip)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(Color32::from_rgb(24, 24, 27))
                .stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(28)))
                .corner_radius(CornerRadius::same(16))
                .shadow(egui::Shadow {
                    offset: [0, 14],
                    blur: 36,
                    spread: 4,
                    color: Color32::from_black_alpha(180),
                })
                .inner_margin(egui::Margin::symmetric(24, 20))
                .show(ui, |ui| {
                    ui.set_width(modal_w - 48.0);
                    ui.set_max_width(modal_w - 48.0);

                    // Header row
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Keyboard shortcuts").size(18.0).strong().color(Color32::WHITE));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let (xr, xresp) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
                            if xresp.hovered() {
                                ui.painter().circle_filled(xr.center(), 15.0, Color32::from_white_alpha(24));
                            }
                            ui.painter().text(xr.center(), Align2::CENTER_CENTER, "✕", egui::FontId::proportional(14.0), Color32::from_gray(220));
                            if xresp.on_hover_text("Close (Esc)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                close = true;
                            }
                        });
                    });
                    ui.add_space(10.0);
                    let (sep_r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                    ui.painter().rect_filled(sep_r, CornerRadius::ZERO, Color32::from_white_alpha(20));
                    ui.add_space(14.0);

                    let section_hdr = |ui: &mut Ui, title: &str| {
                        ui.label(RichText::new(title).size(11.0).strong().color(Color32::from_gray(145)));
                        ui.add_space(6.0);
                    };

                    let row = |ui: &mut Ui, desc: &str, keys: &[&str]| {
                        ui.horizontal(|ui| {
                            ui.set_min_height(26.0);
                            ui.label(RichText::new(desc).size(13.0).color(Color32::from_gray(225)));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                for (idx, k) in keys.iter().rev().enumerate() {
                                    if idx > 0 {
                                        ui.label(RichText::new("/").size(11.0).color(Color32::from_gray(120)));
                                    }
                                    egui::Frame::NONE
                                        .fill(Color32::from_rgb(38, 38, 43))
                                        .stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(38)))
                                        .corner_radius(CornerRadius::same(6))
                                        .inner_margin(egui::Margin::symmetric(8, 3))
                                        .show(ui, |ui| {
                                            ui.label(RichText::new(*k).monospace().size(11.5).strong().color(Color32::from_gray(242)));
                                        });
                                }
                            });
                        });
                        ui.add_space(3.0);
                    };

                    ui.columns(2, |cols| {
                        // Left column: Playback
                        cols[0].add_space(2.0);
                        section_hdr(&mut cols[0], "PLAYBACK");
                        row(&mut cols[0], "Play / Pause", &["Space", "K"]);
                        row(&mut cols[0], "Seek -10s / +10s", &["J", "L"]);
                        row(&mut cols[0], "Seek -5s / +5s", &["←", "→"]);
                        row(&mut cols[0], "Jump to 0% – 90%", &["0 – 9"]);
                        row(&mut cols[0], "Frame step", &[",", "."]);
                        row(&mut cols[0], "Speed down / up", &["<", ">"]);
                        row(&mut cols[0], "Toggle 2x speed", &["X"]);
                        row(&mut cols[0], "Volume ±5%", &["↑", "↓"]);
                        row(&mut cols[0], "Mute / Unmute", &["M"]);
                        row(&mut cols[0], "Captions (CC)", &["C"]);

                        // Right column: Navigation & Shorts
                        cols[1].add_space(2.0);
                        section_hdr(&mut cols[1], "NAVIGATION & VIEWS");
                        row(&mut cols[1], "Focus search", &["/"]);
                        row(&mut cols[1], "Shortcuts menu", &["Shift + ?"]);
                        row(&mut cols[1], "Theater mode", &["T"]);
                        row(&mut cols[1], "Fullscreen", &["F"]);
                        row(&mut cols[1], "Miniplayer (PiP)", &["I", "P"]);
                        row(&mut cols[1], crate::tr!("yt-key-pin"), &["Alt + P"]);
                        row(&mut cols[1], "Next / Prev queue", &["Shift + N", "P"]);
                        row(&mut cols[1], "Back / Forward", &["Alt + ←", "→"]);
                        row(&mut cols[1], "Refresh page", &["Ctrl + R", "F5"]);
                        let mac = cfg!(target_os = "macos");
                        row(&mut cols[1], crate::tr!("yt-key-sidebar"), &[if mac { "⌘ + B" } else { "Ctrl + B" }]);
                        row(&mut cols[1], crate::tr!("yt-key-switch"), &[if mac { "⌘ + Shift + Y" } else { "Ctrl + Shift + Y" }]);

                        cols[1].add_space(10.0);
                        section_hdr(&mut cols[1], "SHORTS");
                        row(&mut cols[1], "Previous / Next", &["↑", "↓"]);
                        row(&mut cols[1], "Pause / Mute / Comments", &["Space", "M", "C"]);
                    });
                });
        });

    let _ = area_resp;
    if close {
        state.shortcuts_open = false;
    }
}

/// Real YouTube centered Share modal (WhatsApp, X, Facebook, Reddit, Email + rounded URL
/// box with Copy pill + optional "Start at {time}" checkbox for Watch videos).
pub fn show_share_modal(ctx: &egui::Context, state: &mut YoutubeState) {
    if !state.share_open {
        return;
    }
    let Some((vid, is_short)) = state.share_target.clone() else {
        state.share_open = false;
        return;
    };
    let sec = state.status.position.max(0.0) as u64;
    let url = if is_short {
        format!("https://youtube.com/shorts/{vid}")
    } else if state.share_with_time && sec > 0 {
        format!("https://youtu.be/{vid}?t={sec}")
    } else {
        format!("https://youtu.be/{vid}")
    };

    let mut open = true;
    egui::Window::new("yt-share-modal")
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .fixed_size(vec2(450.0, if is_short { 210.0 } else { 246.0 }))
        .frame(
            egui::Frame::NONE
                .fill(Color32::from_rgb(33, 33, 33))
                .stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(26)))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(egui::Margin::same(20)),
        )
        .show(ctx, |ui| {
            // Header: "Share" + ✕
            ui.horizontal(|ui| {
                ui.label(RichText::new("Share").size(16.0).strong().color(Color32::WHITE));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(egui::Button::new(RichText::new("✕").size(16.0).color(Color32::from_gray(220))).frame(false))
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        open = false;
                    }
                });
            });
            ui.add_space(16.0);

            // Colorful circular share targets row (WhatsApp, X, Facebook, Reddit, Email)
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                let targets = [
                    ("WhatsApp", "WA", Color32::from_rgb(37, 211, 102), format!("https://api.whatsapp.com/send?text={url}")),
                    ("X", "𝕏", Color32::from_rgb(10, 10, 10), format!("https://twitter.com/intent/tweet?url={url}")),
                    ("Facebook", "f", Color32::from_rgb(24, 119, 242), format!("https://www.facebook.com/sharer/sharer.php?u={url}")),
                    ("Reddit", "r/", Color32::from_rgb(255, 69, 0), format!("https://www.reddit.com/submit?url={url}")),
                    ("Email", "✉", Color32::from_rgb(118, 118, 118), format!("mailto:?body={url}")),
                ];
                for (name, glyph, bg, share_url) in targets {
                    ui.vertical_centered(|ui| {
                        let (r, resp) = ui.allocate_exact_size(vec2(52.0, 52.0), Sense::click());
                        ui.painter().circle_filled(r.center(), 26.0, bg);
                        if resp.hovered() {
                            ui.painter().circle_stroke(r.center(), 26.0, egui::Stroke::new(2.0, Color32::from_white_alpha(120)));
                        }
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph, egui::FontId::proportional(20.0), Color32::WHITE);
                        ui.add_space(5.0);
                        ui.label(RichText::new(name).size(11.5).color(Color32::from_gray(215)));
                        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(share_url));
                            open = false;
                        }
                    });
                }
            });
            ui.add_space(16.0);

            // Rounded dark URL bar + Copy pill button
            egui::Frame::NONE
                .fill(Color32::from_rgb(18, 18, 18))
                .stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(28)))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(egui::Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let uw = (ui.available_width() - 78.0).max(160.0);
                        ui.allocate_ui(vec2(uw, 28.0), |ui| {
                            ui.set_min_width(uw);
                            ui.set_max_width(uw);
                            ui.centered_and_justified(|ui| {
                                ui.add(egui::Label::new(RichText::new(&url).size(13.0).color(Color32::from_gray(235))).truncate());
                            });
                        });
                        let copy_btn = egui::Button::new(RichText::new("Copy").size(13.0).strong().color(Color32::WHITE))
                            .fill(Color32::from_rgb(62, 166, 255))
                            .corner_radius(CornerRadius::same(16))
                            .min_size(vec2(66.0, 32.0));
                        if ui.add(copy_btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            ui.ctx().copy_text(url.clone());
                            state.saved_toast = Some("Link copied to clipboard".into());
                            open = false;
                        }
                    });
                });

            if !is_short {
                ui.add_space(10.0);
                ui.checkbox(
                    &mut state.share_with_time,
                    RichText::new(format!("Start at {}", fmt_secs(sec as f64))).size(13.0).color(Color32::from_gray(220)),
                );
            }
        });

    if !open || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        state.share_open = false;
    }
}

/// YouTube-style bottom-left light rounded toast showing the saved video's thumbnail + message.
pub fn show_rich_toast(ctx: &egui::Context, state: &mut YoutubeState) {
    let now = ctx.input(|i| i.time);
    let Some((thumb, msg, until)) = &mut state.rich_toast else { return };
    if *until < 0.0 {
        *until = now + 3.5;
    }
    if now >= *until {
        state.rich_toast = None;
        return;
    }
    ctx.request_repaint_after(std::time::Duration::from_millis(120));
    let thumb = thumb.clone();
    let msg = msg.clone();
    egui::Area::new(egui::Id::unique("yt-rich-saved-toast"))
        .order(egui::Order::Foreground)
        .anchor(Align2::LEFT_BOTTOM, vec2(18.0, -18.0))
        .interactable(false)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgb(244, 244, 244))
                .corner_radius(CornerRadius::same(10))
                .shadow(egui::Shadow {
                    offset: [0, 4],
                    blur: 16,
                    spread: 1,
                    color: Color32::from_black_alpha(120),
                })
                .inner_margin(egui::Margin::symmetric(8, 7))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (trect, _) = ui.allocate_exact_size(vec2(54.0, 34.0), Sense::hover());
                        paint_cover_image(ui, &thumb, trect, 6.0);
                        ui.add_space(6.0);
                        ui.label(RichText::new(&msg).size(13.5).color(Color32::from_rgb(18, 18, 18)));
                        ui.add_space(8.0);
                    });
                });
        });
}

