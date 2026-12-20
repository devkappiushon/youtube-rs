use super::*;

pub(super) struct Layout {
    pub video: Rect,
    pub details: Rect,
    pub actions: Rect,
    pub up: Rect,
    pub down: Rect,
    pub panel: Rect,
    height: f32,
}

impl Layout {
    pub fn allocate(ui: &mut Ui, aspect: f32, panel_open: bool) -> Self {
        let height = (ui.ctx().content_rect().height() - 102.0).clamp(480.0, 780.0);
        let bounds = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), height));
        let layout = Self::new(bounds, aspect, panel_open);
        ui.allocate_exact_size(vec2(bounds.width(), layout.height), Sense::hover());
        let stacked = panel_open && layout.panel.top() > layout.video.bottom();
        let id = ui.scope_id().with("stacked-shorts-panel");
        let was_stacked = ui.ctx().data_mut(|data| {
            let previous = data.get_temp::<bool>(id).unwrap_or_default();
            data.insert_temp(id, stacked);
            previous
        });
        if stacked != was_stacked {
            ui.scroll_to_rect(if stacked { layout.panel } else { layout.video }, None);
        }
        layout
    }

    fn new(bounds: Rect, aspect: f32, panel_open: bool) -> Self {
        let width = bounds.width();
        let panel_width = (width * 0.42).clamp(270.0, 480.0).min((width - 410.0).max(270.0));
        let panel_beside = panel_open && width >= panel_width + 410.0;
        let compact = width < 390.0;
        let gutter = if compact { 88.0 } else { 160.0 };
        let usable = (width - gutter - if panel_beside { panel_width + 16.0 } else { 0.0 }).max(1.0);
        // A 4:5 reel has the same layout as a 9:16 reel when the name and
        // Subscribe button fit beside it. Only stack when space runs out.
        let beside = (usable - bounds.height() * aspect) >= 440.0;
        // Reserve the footer before sizing the video. The player and the text never share pixels.
        let nav_row = compact && width < 320.0;
        let footer = if beside {
            0.0
        } else if nav_row {
            144.0
        } else {
            86.0
        };
        let height = (bounds.height() - footer).max(394.0);
        let video_width = (height * aspect).min(usable);
        let video = Rect::from_min_size(bounds.min + vec2((usable - video_width) * 0.5, 0.0), vec2(video_width, height));
        let actions = Rect::from_min_size(pos2(video.right() + 14.0, video.bottom() - 394.0), vec2(74.0, 394.0));
        let details = if beside {
            Rect::from_min_max(
                pos2(bounds.left() + 12.0, video.bottom() - 100.0),
                pos2(video.left() - 16.0, video.bottom() - 8.0),
            )
        } else {
            let right = if compact && !nav_row { bounds.right() - 116.0 } else { video.right() + 80.0 };
            let left = video.left().min(right - 192.0).max(bounds.left());
            Rect::from_min_max(pos2(left, video.bottom() + 12.0), pos2(right, video.bottom() + 84.0))
        };
        let (up_center, down_center) = if compact {
            let y = if nav_row { details.bottom() + 32.0 } else { details.center().y };
            (pos2(bounds.right() - 86.0, y), pos2(bounds.right() - 30.0, y))
        } else {
            let center = pos2(bounds.right() - 32.0, video.center().y);
            (center - vec2(0.0, 32.0), center + vec2(0.0, 32.0))
        };
        let panel = if panel_beside {
            Rect::from_min_size(pos2(bounds.right() - panel_width - 68.0, video.top()), vec2(panel_width, height))
        } else {
            Rect::from_min_size(pos2(bounds.left(), video.bottom() + footer + 8.0), vec2(width, 320.0))
        };
        Self {
            video,
            details,
            actions,
            panel,
            up: Rect::from_center_size(up_center, vec2(48.0, 48.0)),
            down: Rect::from_center_size(down_center, vec2(48.0, 48.0)),
            height: if panel_open && !panel_beside {
                panel.bottom() - bounds.top()
            } else {
                height + footer
            },
        }
    }

    pub fn loading(ui: &mut Ui) {
        let layout = Self::allocate(ui, 9.0 / 16.0, false);
        let pulse = ui.input(|i| (i.time * 3.0).sin() as f32);
        let color = Color32::from_white_alpha((30.0 + 6.0 * pulse) as u8);
        let painter = ui.painter();
        painter.rect_filled(layout.video, 14, color);
        for i in 0..5 {
            painter.circle_filled(layout.actions.center_top() + vec2(0.0, 24.0 + 80.0 * i as f32), 24.0, color);
        }
        let details = layout.details;
        painter.circle_filled(details.min + vec2(15.0, 15.0), 15.0, color);
        painter.rect_filled(
            Rect::from_min_size(details.min + vec2(42.0, 8.0), vec2((details.width() - 42.0).max(0.0) * 0.7, 14.0)),
            7,
            color,
        );
        painter.rect_filled(Rect::from_min_size(details.min + vec2(0.0, 46.0), vec2(details.width() * 0.9, 16.0)), 8, color);
        egui::Spinner::new()
            .size(30.0)
            .color(Color32::WHITE)
            .paint_at(ui, Rect::from_center_size(layout.video.center(), vec2(30.0, 30.0)));
    }
}

#[test]
fn resizing_keeps_metadata_and_panels_off_the_video() {
    for width in (230..=1650).step_by(5) {
        for height in [480.0, 528.0, 780.0] {
            for aspect in [0.45, 9.0 / 16.0, 0.8, 1.0, 1.78] {
                for open in [false, true] {
                    let bounds = Rect::from_min_size(pos2(238.0, 68.0), vec2(width as f32, height));
                    let l = Layout::new(bounds, aspect, open);
                    let allocated = Rect::from_min_size(bounds.min, vec2(bounds.width(), l.height));
                    let mut rects = vec![l.video, l.details, l.actions, l.up, l.down];
                    if open {
                        rects.push(l.panel);
                    }
                    for (i, rect) in rects.iter().enumerate() {
                        assert!(rect.is_positive() && allocated.expand(0.01).contains_rect(*rect), "{allocated:?} {rect:?}");
                        assert!(rects[..i].iter().all(|other| !rect.intersect(*other).is_positive()), "{rects:?}");
                    }
                }
            }
        }
    }
}
