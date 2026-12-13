#![allow(dead_code)]

use egui::{Color32, CornerRadius, Rect, RichText, Sense, Ui, vec2};

use crate::backend::Backend;

use super::*;

/// cancel/retry), in-app offline playback, and saved offline videos with device deletion.
pub fn show_downloads(ui: &mut Ui, state: &mut YoutubeState, backend: &Backend) -> YtNav {
    let mut nav = YtNav::None;
    let dl_dir = crate::yt::downloads_dir();
    if state.downloads_dirty {
        state.refresh_saved_downloads();
    }

    ui.horizontal(|ui| {
        ui.label(RichText::new("Downloads").size(24.0).strong().color(Color32::WHITE));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let open_btn = egui::Button::new(RichText::new("Open folder").size(13.0).color(Color32::WHITE))
                .fill(Color32::from_white_alpha(20))
                .corner_radius(CornerRadius::same(16))
                .min_size(vec2(106.0, 32.0));
            if ui.add(open_btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                let _ = std::fs::create_dir_all(&dl_dir);
                open_local_path(&dl_dir);
            }
            let ref_btn = egui::Button::new(RichText::new("Refresh").size(13.0).color(Color32::WHITE))
                .fill(Color32::from_white_alpha(16))
                .corner_radius(CornerRadius::same(16))
                .min_size(vec2(82.0, 32.0));
            if ui.add(ref_btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                state.refresh_saved_downloads();
            }
            if state.downloads.iter().any(|d| d.done) {
                let clr_btn = egui::Button::new(RichText::new("Clear finished").size(12.5).color(Color32::from_gray(215)))
                    .fill(Color32::from_white_alpha(14))
                    .corner_radius(CornerRadius::same(16))
                    .min_size(vec2(106.0, 32.0));
                if ui.add(clr_btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    state.downloads.retain(|d| !d.done);
                }
            }
        });
    });
    ui.add_space(4.0);
    ui.label(RichText::new(format!("Saved to {}", dl_dir.display())).size(12.5).color(Color32::from_gray(155)));
    ui.add_space(16.0);

    // 1. Active & recent session downloads with real-time progress bar, speed, ETA, cancel, retry, delete
    let mut to_cancel: Option<String> = None;
    let mut to_retry: Option<(String, String)> = None;
    let mut to_dismiss: Option<String> = None;
    let mut to_delete_path: Option<std::path::PathBuf> = None;
    let mut to_play_offline: Option<(std::path::PathBuf, String, Option<String>)> = None;

    if !state.downloads.is_empty() {
        ui.label(RichText::new("Active & recent").size(15.5).strong().color(Color32::WHITE));
        ui.add_space(8.0);
        for task in &state.downloads {
            let thumb = format!("https://i.ytimg.com/vi/{}/mqdefault.jpg", task.video_id);
            let frac = match task.total {
                Some(t) if t > 0 => (task.downloaded as f32 / t as f32).clamp(0.0, 1.0),
                _ => if task.done && task.error.is_none() { 1.0 } else { 0.0 },
            };
            egui::Frame::new()
                .fill(Color32::from_white_alpha(12))
                .stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(18)))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (tr, _) = ui.allocate_exact_size(vec2(128.0, 72.0), Sense::hover());
                        paint_cover_image(ui, &thumb, tr, 8.0);
                        ui.add_space(12.0);
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&task.title).size(14.0).strong().color(Color32::WHITE));
                            ui.add_space(5.0);
                            if let Some(err) = &task.error {
                                ui.label(RichText::new(format!("{} • {err}", task.stage)).size(12.5).color(Color32::from_rgb(255, 130, 130)));
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    if ui
                                        .add(egui::Button::new(RichText::new("Retry").size(12.0).strong().color(Color32::BLACK)).fill(Color32::WHITE).corner_radius(CornerRadius::same(14)))
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .clicked()
                                    {
                                        to_retry = Some((task.video_id.clone(), task.title.clone()));
                                    }
                                    if ui
                                        .add(egui::Button::new(RichText::new("Dismiss").size(12.0).color(Color32::from_gray(215))).fill(Color32::from_white_alpha(18)).corner_radius(CornerRadius::same(14)))
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .clicked()
                                    {
                                        to_dismiss = Some(task.video_id.clone());
                                    }
                                });
                            } else if task.done {
                                let size_str = fmt_bytes(task.downloaded);
                                ui.label(RichText::new(format!("Completed • {size_str}")).size(12.5).color(Color32::from_rgb(100, 220, 130)));
                                if let Some(p) = &task.path {
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        if ui
                                            .add(egui::Button::new(RichText::new("Play").size(12.0).strong().color(Color32::BLACK)).fill(Color32::WHITE).corner_radius(CornerRadius::same(14)))
                                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                                            .clicked()
                                        {
                                            to_play_offline = Some((std::path::PathBuf::from(p), task.title.clone(), Some(task.video_id.clone())));
                                        }
                                        if ui
                                            .add(egui::Button::new(RichText::new("External").size(12.0).color(Color32::WHITE)).fill(Color32::from_white_alpha(20)).corner_radius(CornerRadius::same(14)))
                                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                                            .clicked()
                                        {
                                            open_local_path(std::path::Path::new(p));
                                        }
                                        if ui
                                            .add(egui::Button::new(RichText::new("Delete").size(12.0).color(Color32::from_rgb(255, 130, 130))).fill(Color32::from_white_alpha(16)).corner_radius(CornerRadius::same(14)))
                                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                                            .clicked()
                                        {
                                            to_delete_path = Some(std::path::PathBuf::from(p));
                                        }
                                    });
                                }
                            } else {
                                let pct = (frac * 100.0).round() as u32;
                                let speed_str = if task.speed_bps > 0 { format!("  •  {}/s", fmt_bytes(task.speed_bps)) } else { String::new() };
                                let eta_str = match (task.total, task.speed_bps) {
                                    (Some(t), sp) if t > task.downloaded && sp > 0 => format!("  •  {} left", fmt_secs((t - task.downloaded) as f64 / sp as f64)),
                                    _ => String::new(),
                                };
                                let detail = match task.total {
                                    Some(t) if t > 0 => format!("{}  {pct}%  •  {} / {}{speed_str}{eta_str}", task.stage, fmt_bytes(task.downloaded), fmt_bytes(t)),
                                    _ => format!("{}  •  {}{speed_str}", task.stage, fmt_bytes(task.downloaded)),
                                };
                                ui.label(RichText::new(detail).size(12.5).color(Color32::from_gray(205)));
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    let bar_w = (ui.available_width() - 96.0).clamp(140.0, 420.0);
                                    let (bar_r, _) = ui.allocate_exact_size(vec2(bar_w, 6.0), Sense::hover());
                                    ui.painter().rect_filled(bar_r, CornerRadius::same(3), Color32::from_white_alpha(28));
                                    let fill_r = Rect::from_min_size(bar_r.min, vec2(bar_r.width() * frac, bar_r.height()));
                                    ui.painter().rect_filled(fill_r, CornerRadius::same(3), Color32::from_rgb(62, 166, 255));
                                    ui.add_space(10.0);
                                    if ui
                                        .add(egui::Button::new(RichText::new("Cancel").size(11.5).color(Color32::from_rgb(255, 140, 140))).fill(Color32::from_white_alpha(16)).corner_radius(CornerRadius::same(12)))
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .clicked()
                                    {
                                        to_cancel = Some(task.video_id.clone());
                                    }
                                });
                            }
                        });
                    });
                });
            ui.add_space(8.0);
        }
        ui.add_space(12.0);
    }

    // 2. Saved offline files on disk in ~/Videos/yt-rs (cached, with thumbnails + device deletion)
    let total_saved_bytes: u64 = state.cached_downloads.iter().map(|f| f.size).sum();
    let saved_header = if state.cached_downloads.is_empty() {
        "Saved videos (0)".to_owned()
    } else {
        format!("Saved videos ({} • {})", state.cached_downloads.len(), fmt_bytes(total_saved_bytes))
    };
    ui.label(RichText::new(saved_header).size(15.5).strong().color(Color32::WHITE));
    ui.add_space(8.0);

    if state.cached_downloads.is_empty() && state.downloads.is_empty() {
        ui.add_space(32.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("No downloads yet").size(17.0).strong().color(Color32::from_gray(220)));
            ui.add_space(6.0);
            ui.label(
                RichText::new("Click the Download button on any video to save it offline and monitor its progress here.")
                    .size(13.0)
                    .color(Color32::from_gray(155)),
            );
        });
    } else {
        for item in &state.cached_downloads {
            egui::Frame::new()
                .fill(Color32::from_white_alpha(10))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if let Some(vid) = &item.video_id {
                            let thumb = format!("https://i.ytimg.com/vi/{vid}/mqdefault.jpg");
                            let (tr, tresp) = ui.allocate_exact_size(vec2(112.0, 63.0), Sense::click());
                            paint_cover_image(ui, &thumb, tr, 6.0);
                            if tresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                to_play_offline = Some((item.path.clone(), item.title.clone(), item.video_id.clone()));
                            }
                            ui.add_space(12.0);
                        }
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&item.title).size(13.8).strong().color(Color32::from_gray(242)));
                            ui.add_space(2.0);
                            ui.label(RichText::new(format!("{}  •  {}", fmt_bytes(item.size), item.file_name)).size(12.0).color(Color32::from_gray(155)));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("Delete").size(12.0).color(Color32::from_rgb(255, 130, 130)))
                                        .fill(Color32::from_white_alpha(16))
                                        .corner_radius(CornerRadius::same(14)),
                                )
                                .on_hover_text("Remove video from device")
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                to_delete_path = Some(item.path.clone());
                            }
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("External").size(12.0).color(Color32::WHITE))
                                        .fill(Color32::from_white_alpha(18))
                                        .corner_radius(CornerRadius::same(14)),
                                )
                                .on_hover_text("Open in system player")
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                open_local_path(&item.path);
                            }
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("Play").size(12.0).strong().color(Color32::BLACK))
                                        .fill(Color32::WHITE)
                                        .corner_radius(CornerRadius::same(14)),
                                )
                                .on_hover_text("Play offline inside YouTube")
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                to_play_offline = Some((item.path.clone(), item.title.clone(), item.video_id.clone()));
                            }
                        });
                    });
                });
            ui.add_space(6.0);
        }
    }

    if let Some(vid) = to_cancel {
        backend.cancel_yt_download(&vid);
        state.saved_toast = Some("Cancelling download...".into());
    }
    if let Some((vid, title)) = to_retry {
        state.start_download(vid, title, backend);
    }
    if let Some(vid) = to_dismiss {
        state.downloads.retain(|d| d.video_id != vid);
    }
    if let Some(path) = to_delete_path {
        state.delete_downloaded_file(&path);
    }
    if let Some((path, title, vid)) = to_play_offline
        && let Some(key) = state.play_offline_file(&path, title, vid)
    {
        nav = YtNav::Watch(key);
    }

    nav
}
