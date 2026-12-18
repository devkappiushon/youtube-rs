use super::*;

#[derive(Clone, Copy, Debug, Default, Hash, PartialEq)]
enum Page {
    #[default]
    Main,
    Captions,
    Audio,
    Quality,
    Speed,
}

pub(super) fn show(more: &egui::Response, state: &mut YoutubeState, backend: &Backend, current: &crate::yt::VideoCard, panel_beside: bool) -> YtNav {
    let mut nav = YtNav::None;
    let id = more.id.with("settings-page");
    let ctx = &more.ctx;
    let mut page = if more.clicked() {
        Page::Main
    } else {
        ctx.data(|d| d.get_temp(id)).unwrap_or_default()
    };
    let screen = ctx.content_rect();
    let max_width = if page == Page::Speed { 252.0 } else { 300.0 };
    let width = (screen.width() - 40.0).clamp(120.0, max_width);
    let popup = egui::Popup::menu(more);
    let popup = if panel_beside {
        popup.align(egui::RectAlign::BOTTOM_END).align_alternatives(&[])
    } else {
        popup
    };
    popup
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .gap(8.0)
        .width(width)
        .frame(
            egui::Frame::popup(&ctx.global_style())
                .fill(Color32::from_gray(39))
                .corner_radius(14)
                .inner_margin(8),
        )
        .show(|ui| {
            ui.set_width(width);
            ui.spacing_mut().button_padding = vec2(10.0, 6.0);
            ui.spacing_mut().interact_size.y = 38.0;
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
            egui::ScrollArea::vertical()
                .id_salt(page)
                .max_height((screen.height() - 110.0).max(80.0))
                .show(ui, |ui| {
                    ui.set_width(width);
                    if !matches!(page, Page::Main | Page::Speed) {
                        let heading = match page {
                            Page::Captions => tr!("shorts-captions"),
                            Page::Audio => tr!("shorts-audio"),
                            Page::Quality => tr!("shorts-quality"),
                            Page::Main | Page::Speed => unreachable!(),
                        };
                        if ui.button(RichText::new(format!("‹   {heading}")).size(17.0).strong()).clicked() {
                            page = Page::Main;
                            return;
                        }
                        ui.separator();
                    }
                    let plan = state.plan.clone();
                    let pos = state.status.position;
                    match page {
                        Page::Main => {
                            if ui.button(format!("☰    {}", tr!("dialog-description"))).clicked() {
                                state.show_desc = !state.show_desc;
                                if state.show_desc {
                                    state.shorts_comments_open = false;
                                }
                                ui.close();
                            }
                            let ambient =
                                egui::Button::new(format!("☼    {}", tr!("shorts-ambient"))).right_text(if state.ambient_mode { "✓" } else { "○" });
                            if ui.add(ambient).clicked() {
                                state.ambient_mode = !state.ambient_mode;
                            }
                            if ui.button(format!("+    {}", tr!("shorts-save"))).clicked() {
                                let thumb = format!("https://i.ytimg.com/vi/{}/oar2.jpg", current.video_id);
                                state.open_save_dialog(current.video_id.clone(), thumb, more.rect.left_bottom(), backend);
                                ui.close();
                            }
                            if let Some(p) = &plan
                                && !p.captions.is_empty()
                                && state.player.is_some()
                            {
                                let cc = state
                                    .active_caption_idx
                                    .and_then(|i| p.captions.get(i))
                                    .map_or(tr!("ui-off"), |c| c.name.as_str());
                                if entry(ui, "CC", tr!("shorts-captions"), cc) {
                                    page = Page::Captions;
                                }
                            }
                            if ui.button(format!("⛶    {}", tr!("player-full-screen"))).clicked() {
                                nav = YtNav::ToggleFullscreen;
                                ui.close();
                            }
                            if let Some(p) = &plan {
                                if p.audios.len() > 1 {
                                    let audio = p
                                        .audios
                                        .get(state.active_audio_idx)
                                        .and_then(|a| a.lang.as_deref())
                                        .unwrap_or(tr!("shorts-original"));
                                    if entry(ui, "♫", tr!("shorts-audio"), audio) {
                                        page = Page::Audio;
                                    }
                                }
                                if !p.videos.is_empty() {
                                    let label = p.videos.get(state.active_quality_idx).map_or("", |v| v.label.as_str());
                                    let quality = if state.auto_quality {
                                        tr!("shorts-auto", quality = label)
                                    } else {
                                        label.to_owned()
                                    };
                                    if entry(ui, "⚙", tr!("shorts-quality"), &quality) {
                                        page = Page::Quality;
                                    }
                                }
                            }
                            if state.player.is_some() {
                                let speed = if (state.status.speed - 1.0).abs() < 0.01 {
                                    tr!("ui-normal").to_owned()
                                } else {
                                    format!("{:.2}×", state.status.speed)
                                };
                                if entry(ui, "⏱", tr!("shorts-speed"), &speed) {
                                    page = Page::Speed;
                                }
                            }
                            ui.separator();
                            if ui.button(format!("⬇    {}", tr!("shorts-download"))).clicked() {
                                state.start_download(current.video_id.clone(), current.title.clone(), backend);
                                ui.close();
                            }
                            if ui.button(format!("↗    {}", tr!("shorts-watch"))).clicked() {
                                nav = YtNav::Watch(current.video_id.clone());
                                ui.close();
                            }
                        }
                        Page::Captions => {
                            let (Some(p), Some(player)) = (plan, &state.player) else { return };
                            if choice(ui, state.active_caption_idx.is_none(), tr!("ui-off")) {
                                state.active_caption_idx = None;
                                let _ = player.set_subtitle(None);
                            }
                            for (i, c) in p.captions.iter().enumerate() {
                                if choice(ui, state.active_caption_idx == Some(i), &c.name) {
                                    state.active_caption_idx = Some(i);
                                    let _ = player.add_subtitle(&c.url, &c.name, &c.lang_code);
                                }
                            }
                        }
                        Page::Audio => {
                            let Some(p) = plan else { return };
                            for (i, a) in p.audios.iter().enumerate() {
                                if choice(ui, state.active_audio_idx == i, a.lang.as_deref().unwrap_or(tr!("shorts-original"))) {
                                    state.active_audio_idx = i;
                                    state.start_current_plan(pos);
                                }
                            }
                        }
                        Page::Quality => {
                            let Some(p) = plan else { return };
                            if choice(ui, state.auto_quality, tr!("ui-automatic")) {
                                state.auto_quality = true;
                                state.active_quality_idx = p.pick_quality_index(state.auto_target_height());
                                let label = p.videos.get(state.active_quality_idx).map_or("", |v| v.label.as_str());
                                state.show_osd(
                                    tr!("shorts-quality-status", quality = tr!("shorts-auto", quality = label)),
                                    ui.input(|i| i.time),
                                );
                                state.start_current_plan(pos);
                            }
                            for (i, v) in p.videos.iter().enumerate() {
                                if choice(
                                    ui,
                                    !state.auto_quality && state.active_quality_idx == i,
                                    &format!("{} ({})", v.label, v.codec.label()),
                                ) {
                                    state.auto_quality = false;
                                    state.active_quality_idx = i;
                                    state.preferred_height = v.quality_tier();
                                    state.show_osd(tr!("shorts-quality-status", quality = v.label.as_str()), ui.input(|i| i.time));
                                    state.start_current_plan(pos);
                                }
                            }
                        }
                        Page::Speed => {
                            if let Some(player) = &state.player
                                && let Some(speed) = speed_controls(ui, state.status.speed)
                            {
                                let _ = player.set_speed(speed);
                            }
                        }
                    }
                });
            ctx.data_mut(|d| d.insert_temp(id, page));
        });
    nav
}

fn entry(ui: &mut Ui, icon: &str, label: &str, value: &str) -> bool {
    // Button truncation only constrains the primary label, not the trailing value.
    let value = egui::WidgetText::from(RichText::new(value).weak()).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        ui.available_width() * 0.35,
        egui::TextStyle::Button,
    );
    ui.add(egui::Button::new(format!("{icon}    {label}")).right_text((value, "›")).truncate())
        .clicked()
}

fn choice(ui: &mut Ui, selected: bool, label: &str) -> bool {
    let mark = if selected { "✓" } else { "   " };
    if ui.button(format!("{mark}    {label}")).clicked() {
        ui.close();
        return true;
    }
    false
}

fn speed_controls(ui: &mut Ui, current: f64) -> Option<f64> {
    let mut speed = current;
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 144.0), Sense::hover());
    let center = area.center().x;
    let painter = ui.painter().clone();
    let step = |ui: &mut Ui, x, label: &str| {
        let rect = Rect::from_center_size(pos2(x, area.top() + 58.0), vec2(28.0, 28.0));
        ui.put(
            rect,
            egui::Button::new(RichText::new(label).size(18.0))
                .corner_radius(16)
                .fill(Color32::from_gray(65)),
        )
        .clicked()
    };
    ui.spacing_mut().interact_size = vec2(20.0, 20.0);
    ui.spacing_mut().button_padding = vec2(0.0, 0.0);
    if step(ui, area.left() + 22.0, "−") {
        speed -= 0.05;
    }
    if step(ui, area.right() - 22.0, "+") {
        speed += 0.05;
    }
    let rail = Rect::from_center_size(pos2(center, area.top() + 58.0), vec2(area.width() - 80.0, 22.0));
    // Keep the native slider hit target, focus and arrow keys while drawing a thin track.
    let slider = ui
        .scope_builder(egui::UiBuilder::new().max_rect(rail), |ui| {
            ui.spacing_mut().slider_width = rail.width();
            ui.set_opacity(0.0);
            ui.add(
                egui::Slider::new(&mut speed, 0.25..=4.0)
                    .logarithmic(true)
                    .step_by(0.05)
                    .handle_shape(egui::style::HandleShape::Circle)
                    .show_value(false),
            )
        })
        .inner;
    let track = slider.rect.shrink2(vec2(slider.rect.height() / 2.5, 0.0));
    let fraction = ((speed.clamp(0.25, 4.0).log2() + 2.0) / 4.0) as f32;
    let thumb = pos2(track.left() + fraction * track.width(), track.center().y);
    painter.hline(track.x_range(), thumb.y, egui::Stroke::new(1.5, Color32::from_gray(115)));
    painter.hline(track.left()..=thumb.x, thumb.y, egui::Stroke::new(1.5, Color32::WHITE));
    painter.circle_filled(thumb, if slider.has_focus() || slider.hovered() { 9.5 } else { 8.0 }, Color32::WHITE);
    let cell = area.width() / 5.0;
    for (i, preset) in [1.0, 1.25, 1.5, 1.75, 2.0].into_iter().enumerate() {
        let x = area.left() + (i as f32 + 0.5) * cell;
        let rect = Rect::from_center_size(pos2(x, area.top() + 105.0), vec2(cell - 6.0, 27.0));
        let label = if i % 4 == 0 { format!("{preset:.1}") } else { preset.to_string() };
        let selected = (current - preset).abs() < 0.01;
        let fill = if selected { 86 } else { 64 };
        let button = egui::Button::new(RichText::new(label).size(12.0).color(Color32::WHITE))
            .fill(Color32::from_gray(fill))
            .corner_radius(16);
        if ui.put(rect, button).clicked() {
            speed = preset;
        }
        if i == 0 {
            painter.text(
                pos2(x, area.top() + 129.0),
                Align2::CENTER_CENTER,
                tr!("ui-normal"),
                crate::theme::regular(10.0),
                Color32::from_gray(160),
            );
        }
    }
    if speed != current {
        speed = (speed.clamp(0.25, 4.0) * 20.0).round() / 20.0;
    }
    painter.text(
        pos2(center, area.top() + 16.0),
        Align2::CENTER_CENTER,
        format!("{speed}x"),
        crate::theme::semibold(18.0),
        Color32::WHITE,
    );
    (speed != current).then_some(speed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_stay_within_popup_width() {
        egui::Context::default()
            .run_ui(Default::default(), |ui| {
                ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                    ui.set_width(300.0);
                    entry(ui, "CC", tr!("shorts-captions"), &"language ".repeat(50));
                    assert!(ui.min_rect().width() <= 301.0, "{:?}", ui.min_rect());
                    assert_eq!(speed_controls(ui, 1.0), None);
                    assert!(ui.min_rect().width() <= 301.0, "{:?}", ui.min_rect());
                });
            })
            .drop_without_applying_deltas();
    }
}
