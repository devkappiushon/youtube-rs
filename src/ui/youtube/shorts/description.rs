use super::*;

pub(super) fn show(ui: &mut Ui, rect: Rect, watch: Option<&WatchData>, card: &VideoCard) -> bool {
    let mut panel = ui.new_child(egui::UiBuilder::new().id_salt(("short-description", &card.video_id)).max_rect(rect));
    panel.shrink_clip_rect(rect);
    panel.painter().rect(
        rect,
        12,
        Color32::from_gray(32),
        egui::Stroke::new(1.0, Color32::from_gray(65)),
        egui::StrokeKind::Inside,
    );
    let close = Rect::from_min_size(rect.right_top() + vec2(-40.0, 6.0), vec2(34.0, 34.0));
    let response = panel
        .interact(close, panel.scope_id().with("close"), Sense::click())
        .on_hover_text(crate::tr!("ui-close"))
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.hovered() {
        panel.painter().circle_filled(close.center(), 16.0, Color32::from_white_alpha(30));
    }
    crate::ui::widgets::icon_at(&panel, close.center(), crate::theme::icon::X, 18.0, Color32::WHITE);
    let mut body = panel.new_child(egui::UiBuilder::new().max_rect(rect.shrink(14.0)));
    egui::ScrollArea::vertical().show(&mut body, |ui| {
        let title = watch.map(|w| w.title.as_str()).filter(|v| !v.is_empty()).unwrap_or(&card.title);
        ui.scope(|ui| {
            ui.set_max_width((ui.available_width() - 32.0).max(1.0));
            text(ui, title, 17.0, true);
        });
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if let Some(url) = watch.and_then(|w| w.channel_avatar.as_deref()).or(card.channel_avatar.as_deref()) {
                let (avatar, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
                paint_cover_image(ui, url, avatar, 15.0);
            }
            let channel = watch.map(|w| w.channel_name.as_str()).filter(|s| !s.is_empty()).unwrap_or(&card.channel_name);
            ui.add(egui::Label::new(RichText::new(channel).strong().color(Color32::WHITE)).truncate());
        });
        ui.add_space(14.0);
        if let Some(w) = watch {
            let views = w.views_text.strip_suffix(" views").unwrap_or(&w.views_text);
            let stats = [
                (w.like_count.as_str(), tr!("shorts-likes")),
                (views, tr!("shorts-views")),
                (w.published_text.as_str(), tr!("shorts-published")),
            ];
            let available: Vec<_> = stats.into_iter().filter(|(value, _)| !value.is_empty()).collect();
            if !available.is_empty() {
                ui.columns(available.len(), |columns| {
                    for (column, (value, label)) in columns.iter_mut().zip(available) {
                        column.vertical_centered(|ui| {
                            ui.add(egui::Label::new(RichText::new(value).size(15.5).strong().color(Color32::WHITE)).wrap());
                            ui.label(RichText::new(label).small().color(Color32::from_gray(180)));
                        });
                    }
                });
                ui.add_space(14.0);
            }
        }
        let desc = match watch {
            Some(w) if !w.description.is_empty() => &w.description,
            Some(_) => tr!("shorts-no-description"),
            None => tr!("shorts-description-loading"),
        };
        egui::Frame::new()
            .fill(Color32::from_gray(53))
            .corner_radius(11)
            .inner_margin(12)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                text(ui, desc, 13.5, false);
            });
    });
    response.clicked()
}

fn text(ui: &mut Ui, value: &str, size: f32, bold: bool) {
    let mut job = egui::text::LayoutJob::default();
    for part in value.split_inclusive(char::is_whitespace) {
        let color = if part.starts_with('#') {
            Color32::from_rgb(62, 166, 255)
        } else {
            Color32::from_gray(242)
        };
        let font_id = if bold { crate::theme::semibold(size) } else { crate::theme::regular(size) };
        job.append(
            part,
            0.0,
            egui::TextFormat {
                font_id,
                color,
                ..Default::default()
            },
        );
    }
    ui.add(egui::Label::new(job).wrap());
}
