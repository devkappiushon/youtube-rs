#![allow(dead_code)]

use egui::{Align2, Color32, CornerRadius, Rect, RichText, Sense, Ui, Vec2, pos2, vec2};

use crate::backend::{Backend, Req};
use crate::yt::{FeedPage, PlaylistDetail, VideoCard};

use super::*;


pub fn show_feed(ui: &mut Ui, title: &str, feed: &FeedPage, state: &mut YoutubeState, backend: &Backend) -> YtNav {
    let mut nav = YtNav::None;

    // Clean YouTube Incognito Home screen (no personalized feed, no sign-in prompts)
    if state.incognito && title == "YouTube" {
        ui.add_space(40.0);
        let card_w = (ui.available_width() - 32.0).clamp(280.0, 560.0);
        let pad_x = ((ui.available_width() - card_w) * 0.5).max(0.0);
        ui.horizontal(|ui| {
            ui.add_space(pad_x);
            egui::Frame::NONE
                .fill(Color32::from_rgb(31, 31, 31))
                .stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(26)))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(egui::Margin::symmetric(32, 28))
                .show(ui, |ui| {
                    ui.set_min_width(card_w - 64.0);
                    ui.set_max_width(card_w - 64.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("Try searching to get started").size(21.5).strong().color(Color32::WHITE));
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new("Start watching videos to help us build a feed of videos that you'll love.")
                                .size(13.5)
                                .color(Color32::from_gray(170)),
                        );
                    });
                });
        });
        return nav;
    }

    let loading = state.loading_feed;
    if title != "YouTube" {
        ui.heading(title);
        ui.add_space(6.0);
    }

    // Category filter chips (e.g., Home).
    if !feed.chips.is_empty() {
        egui::ScrollArea::horizontal().id_salt(("yt-chips", title)).show(ui, |ui| {
            ui.horizontal(|ui| {
                for chip in &feed.chips {
                    let btn = egui::Button::new(&chip.title).selected(chip.selected);
                    if ui.add(btn).clicked() {
                        nav = YtNav::Chip(chip.continuation.clone());
                    }
                }
            });
        });
        ui.add_space(8.0);
    }

    if feed.videos.is_empty() && feed.shorts.is_empty() {
        if loading || (title == "YouTube" && !state.home_loaded) {
            skeleton_grid(ui, 2);
        } else {
            ui.label("No videos found.");
        }
        return nav;
    }

    if !feed.shorts.is_empty() && feed.videos.len() > 3 {
        let split = feed.videos.len().min(6);
        let top_nav = video_grid(ui, &feed.videos[..split], state, backend);
        if !matches!(top_nav, YtNav::None) {
            nav = top_nav;
        }
        ui.add_space(6.0);
        let sh_nav = shorts_shelf(ui, &feed.shorts, state, backend);
        if !matches!(sh_nav, YtNav::None) {
            nav = sh_nav;
        }
        ui.add_space(12.0);
        if split < feed.videos.len() {
            let bot_nav = video_grid(ui, &feed.videos[split..], state, backend);
            if !matches!(bot_nav, YtNav::None) {
                nav = bot_nav;
            }
        }
    } else {
        let grid_nav = video_grid(ui, &feed.videos, state, backend);
        if !matches!(grid_nav, YtNav::None) {
            nav = grid_nav;
        }
        if !feed.shorts.is_empty() {
            ui.add_space(8.0);
            let sh_nav = shorts_shelf(ui, &feed.shorts, state, backend);
            if !matches!(sh_nav, YtNav::None) {
                nav = sh_nav;
            }
        }
    }

    if loading && feed.continuation.is_some() {
        ui.add_space(8.0);
        skeleton_grid(ui, 1);
    }
    nav
}

/// Real YouTube Search page layout: single filter chip bar, horizontal large-thumbnail
/// video rows (16:9 thumbnail left, title + views/date + channel avatar + snippet + badges
/// + right-aligned `⋮` menu on the right), and inline 5-column vertical Shorts shelves.
pub fn show_search(ui: &mut Ui, query: &str, feed: &FeedPage, state: &mut YoutubeState, backend: &Backend) -> YtNav {
    let mut nav = YtNav::None;
    let loading = state.loading_feed;
    let use_gl = crate::renderer::active() == crate::renderer::Renderer::OpenGl;

    // Single clean filter chip row (no duplicate chip bar and no redundant "Search: ..." heading)
    egui::ScrollArea::horizontal().id_salt("yt-search-filter-chips").show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for f in SearchFilter::ALL {
                let selected = state.search_filter == f;
                let btn = egui::Button::new(
                    RichText::new(f.label())
                        .size(13.2)
                        .strong()
                        .color(if selected { Color32::BLACK } else { Color32::from_gray(235) }),
                )
                .fill(if selected { Color32::WHITE } else { Color32::from_white_alpha(22) })
                .corner_radius(CornerRadius::same(8))
                .min_size(vec2(0.0, 32.0));
                if ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !selected {
                    state.search_filter = f;
                    state.search.videos.clear();
                    state.search.shorts.clear();
                    state.loading_feed = true;
                    state.last_continuation = None;
                    backend.request(Req::YtSearch {
                        query: query.to_owned(),
                        params: f.params().map(str::to_owned),
                        continuation: None,
                    });
                }
            }
        });
    });
    ui.add_space(14.0);

    if feed.videos.is_empty() && feed.shorts.is_empty() {
        if loading {
            skeleton_grid(ui, 2);
        } else {
            ui.label(RichText::new("No results found.").size(14.5).color(Color32::from_gray(170)));
        }
        return nav;
    }

    let visible_videos: Vec<&VideoCard> = feed
        .videos
        .iter()
        .filter(|c| !state.hidden_videos.contains(&c.video_id) && !c.channel_id.as_ref().is_some_and(|cid| state.hidden_channels.contains(cid)))
        .collect();

    let allow_hover = state.settings.video_previews && state.save_dialog.is_none() && !ui.ctx().any_popup_open();
    let avail = (ui.available_width() - 12.0).max(360.0);
    let thumb_w = (avail * 0.36).clamp(260.0, 440.0).floor();
    let thumb_h = (thumb_w * 9.0 / 16.0).floor();

    let render_row = |ui: &mut Ui, card: &VideoCard, state: &mut YoutubeState, nav: &mut YtNav| {
        let row_origin = ui.cursor().min;
        let row_rect = Rect::from_min_size(row_origin, vec2(avail, thumb_h));
        let is_hovered = allow_hover && ui.rect_contains_pointer(row_rect);
        if is_hovered {
            state.hover_seen_this_frame = Some(card.video_id.clone());
        }
        let is_hover_playing = is_hovered
            && state.hover_loaded_id.as_deref() == Some(card.video_id.as_str())
            && state.hover_player.is_some();

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let (trect, tresp) = ui.allocate_exact_size(vec2(thumb_w, thumb_h), Sense::click());
            paint_cover_image(ui, &card.thumbnail, trect, 12.0);
            let mut hover_status = None;
            if is_hover_playing
                && let Some(hp) = &state.hover_player
            {
                hp.paint(ui, trect, use_gl);
                hover_status = Some(hp.status());
            }
            let mut overlay_clicked = false;
            if is_hovered {
                let mute_rect = Rect::from_min_size(pos2(trect.right() - 42.0, trect.top() + 8.0), vec2(34.0, 34.0));
                let m_resp = ui.interact(mute_rect, egui::Id::unique(("yt-search-mute", &card.video_id)), Sense::click());
                ui.painter().circle_filled(mute_rect.center(), 16.5, Color32::from_black_alpha(if m_resp.hovered() { 195 } else { 130 }));
                paint_yt_mute_icon(ui.painter(), mute_rect.center(), state.hover_muted);
                if m_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    overlay_clicked = true;
                    state.hover_muted = !state.hover_muted;
                    if let Some(hp) = &state.hover_player {
                        let _ = hp.set_muted(state.hover_muted);
                    }
                }
            }
            let badge_owned;
            let badge = if card.is_live {
                "LIVE"
            } else if let Some(st) = &hover_status
                && st.duration > 1.0
            {
                badge_owned = format!("{} / {}", fmt_secs(st.position), fmt_secs(st.duration));
                badge_owned.as_str()
            } else {
                card.duration_text.as_str()
            };
            if !badge.is_empty() {
                let bg = if card.is_live { Color32::from_rgb(204, 0, 0) } else { Color32::from_black_alpha(205) };
                let g = ui.painter().layout_no_wrap(badge.to_owned(), egui::FontId::proportional(11.5), Color32::WHITE);
                let br = Rect::from_min_size(pos2(trect.right() - g.size().x - 14.0, trect.bottom() - g.size().y - 10.0), g.size() + vec2(8.0, 4.0));
                ui.painter().rect_filled(br, CornerRadius::same(4), bg);
                ui.painter().galley(br.min + vec2(4.0, 2.0), g, Color32::WHITE);
            }
            if !overlay_clicked && tresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                state.stop_hover();
                *nav = YtNav::Watch(card.video_id.clone());
            }

            ui.add_space(16.0);
            let info_w = (avail - thumb_w - 16.0 - 30.0).max(160.0);
            ui.allocate_ui(vec2(info_w, thumb_h), |ui| {
                ui.set_min_width(info_w);
                ui.set_max_width(info_w);
                ui.vertical(|ui| {
                    if ui
                        .add(egui::Label::new(RichText::new(&card.title).size(17.5).color(Color32::from_gray(245))).wrap().sense(Sense::click()))
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        state.stop_hover();
                        *nav = YtNav::Watch(card.video_id.clone());
                    }
                    ui.add_space(4.0);
                    let meta = [card.views_text.as_str(), card.published_text.as_str()]
                        .into_iter()
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>()
                        .join("  •  ");
                    if !meta.is_empty() {
                        ui.label(RichText::new(meta).size(12.2).color(Color32::from_gray(165)));
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if let Some(av) = &card.channel_avatar {
                            track_remote_image(ui.ctx(), av);
                            let av_img = egui::Image::from_uri(av).fit_to_exact_size(vec2(24.0, 24.0)).corner_radius(CornerRadius::same(12));
                            if ui.add(av_img.sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                                && let Some(cid) = &card.channel_id
                            {
                                *nav = YtNav::Channel(cid.clone());
                            }
                            ui.add_space(8.0);
                        }
                        if !card.channel_name.is_empty()
                            && ui
                                .add(egui::Label::new(RichText::new(&card.channel_name).size(12.5).color(Color32::from_gray(175))).sense(Sense::click()))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            && let Some(cid) = &card.channel_id
                        {
                            *nav = YtNav::Channel(cid.clone());
                        }
                    });
                    if !card.description_snippet.is_empty() {
                        ui.add_space(10.0);
                        ui.add(egui::Label::new(RichText::new(&card.description_snippet).size(12.2).color(Color32::from_gray(160))).wrap());
                    }
                    if !card.badges.is_empty() {
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            for b in &card.badges {
                                egui::Frame::NONE
                                    .fill(Color32::from_white_alpha(20))
                                    .corner_radius(CornerRadius::same(4))
                                    .inner_margin(egui::Margin::symmetric(6, 2))
                                    .show(ui, |ui| {
                                        ui.label(RichText::new(b).size(11.0).strong().color(Color32::from_gray(195)));
                                    });
                            }
                        });
                    }
                });
            });

            // Right-aligned borderless ⋮ menu button
            let menu_anchor = pos2(row_rect.right() - 316.0, trect.top() + 34.0);
            ui.scope(|ui| {
                let v = ui.visuals_mut();
                v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                v.widgets.inactive.bg_stroke = egui::Stroke::NONE;
                v.widgets.hovered.weak_bg_fill = Color32::from_white_alpha(22);
                v.widgets.hovered.bg_stroke = egui::Stroke::NONE;
                v.widgets.inactive.corner_radius = CornerRadius::same(14);
                v.widgets.hovered.corner_radius = CornerRadius::same(14);
                ui.spacing_mut().button_padding = vec2(6.0, 3.0);
                ui.menu_button(RichText::new("⋮").size(17.0).color(Color32::from_gray(215)), |ui| {
                    ui.set_min_width(215.0);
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
        ui.add_space(16.0);
    };

    // Place the vertical Shorts shelf after the first 2 video rows (or at top if no videos)
    let split = visible_videos.len().min(2);
    for card in &visible_videos[..split] {
        render_row(ui, card, state, &mut nav);
    }
    if !feed.shorts.is_empty() {
        ui.add_space(4.0);
        let sh_nav = shorts_shelf(ui, &feed.shorts, state, backend);
        if !matches!(sh_nav, YtNav::None) {
            nav = sh_nav;
        }
        ui.add_space(16.0);
    }
    for card in &visible_videos[split..] {
        render_row(ui, card, state, &mut nav);
    }

    if loading && feed.continuation.is_some() {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(RichText::new("Loading more results...").weak());
        });
    }
    nav
}

/// YouTube-style Playlists grid page: heading, filter chips, 4-column playlist cards with
/// stacked top tab, `N videos` badge, subtitle, and `View full playlist` click.
pub fn show_playlists(ui: &mut Ui, state: &YoutubeState) -> YtNav {
    let mut nav = YtNav::None;
    ui.heading(RichText::new("Playlists").size(28.0).strong());
    ui.add_space(8.0);

    if !state.playlists.chips.is_empty() {
        egui::ScrollArea::horizontal().id_salt("yt-playlists-chips").show(ui, |ui| {
            ui.horizontal(|ui| {
                for chip in &state.playlists.chips {
                    let btn = egui::Button::new(&chip.title).selected(chip.selected);
                    if ui.add(btn).clicked() {
                        nav = YtNav::Chip(chip.continuation.clone());
                    }
                }
            });
        });
        ui.add_space(10.0);
    }

    if state.playlists.playlists.is_empty() {
        if state.loading_feed {
            skeleton_grid(ui, 2);
        } else {
            ui.label("No playlists found.");
        }
        return nav;
    }

    let avail = (ui.available_width() - 12.0).max(200.0);
    let cols = ((avail / 250.0).floor() as usize).clamp(1, 5);
    let gap = 14.0;
    let card_w = ((avail - gap * (cols.saturating_sub(1) as f32)) / cols as f32).floor().max(180.0);
    let thumb_h = card_w * 9.0 / 16.0;

    for row in state.playlists.playlists.chunks(cols) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (i, pl) in row.iter().enumerate() {
                if i > 0 {
                    ui.add_space(gap);
                }
                ui.allocate_ui(vec2(card_w, thumb_h + 90.0), |ui| {
                    ui.vertical(|ui| {
                        // Stacked folder-tab accent bar above thumbnail
                        let (tab_r, _) = ui.allocate_exact_size(vec2(card_w, 5.0), Sense::hover());
                        let tab = Rect::from_min_max(pos2(tab_r.left() + 12.0, tab_r.top() + 1.0), pos2(tab_r.right() - 12.0, tab_r.bottom()));
                        ui.painter().rect_filled(tab, CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 }, Color32::from_white_alpha(38));

                        let (trect, tresp) = ui.allocate_exact_size(vec2(card_w, thumb_h), Sense::click());
                        paint_cover_image(ui, &pl.thumbnail, trect, 8.0);
                        if !pl.count_text.is_empty() {
                            let badge = format!("☰  {}", pl.count_text);
                            let bpos = pos2(trect.right() - 6.0, trect.bottom() - 6.0);
                            let galley = ui.painter().layout_no_wrap(badge, egui::FontId::proportional(11.0), Color32::WHITE);
                            let brect = Rect::from_min_size(pos2(bpos.x - galley.size().x - 10.0, bpos.y - galley.size().y - 4.0), galley.size() + vec2(10.0, 4.0));
                            ui.painter().rect_filled(brect, CornerRadius::same(4), Color32::from_black_alpha(210));
                            ui.painter().galley(brect.min + vec2(5.0, 2.0), galley, Color32::WHITE);
                        }
                        if tresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            nav = YtNav::Playlist(pl.id.clone());
                        }
                        ui.add_space(6.0);
                        if ui.add(egui::Label::new(RichText::new(&pl.title).strong()).wrap().sense(Sense::click())).clicked() {
                            nav = YtNav::Playlist(pl.id.clone());
                        }
                        if !pl.subtitle.is_empty() {
                            ui.label(RichText::new(&pl.subtitle).small().weak());
                        }
                        if ui.add(egui::Label::new(RichText::new("View full playlist").small().weak()).sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            nav = YtNav::Playlist(pl.id.clone());
                        }
                    });
                });
            }
        });
        ui.add_space(12.0);
    }

    if state.loading_feed && state.playlists.continuation.is_some() {
        ui.add_space(8.0);
        skeleton_grid(ui, 1);
    }
    nav
}

/// YouTube-style two-column Playlist Detail / Watch Later / Liked Videos page:
/// Left: sticky full-height gradient hero card with cover art, title, owner, stats, white
/// `Play all` & dark `Shuffle` pills.
/// Right: independently scrolling `All` / `Videos` / `Shorts` chips + horizontal 160×90 video
/// rows + centered circular loader + automatic infinite scroll (`YtNav::LoadMore`).
pub fn show_playlist_detail(
    ui: &mut Ui,
    detail: &PlaylistDetail,
    filter: &mut HistoryFilter,
    loading: bool,
    fallback_title: &str,
    accent_tint: Color32,
) -> YtNav {
    let mut nav = YtNav::None;
    let avail_w = ui.available_width();
    let avail_h = ui.available_height().max(420.0);
    let two_col = avail_w >= 860.0;
    let left_w = if two_col { 320.0 } else { avail_w };
    let right_w = if two_col { (avail_w - left_w - 24.0).max(400.0) } else { avail_w };

    let title = if detail.title.is_empty() { fallback_title } else { detail.title.as_str() };

    let draw_hero = |ui: &mut Ui, nav: &mut YtNav| {
        let card_h = if two_col { (avail_h - 24.0).max(420.0) } else { 360.0 };
        let (card_rect, _) = ui.allocate_exact_size(vec2(left_w, card_h), Sense::hover());
        // Smooth vertical gradient from tinted top down to near-black bottom (like YouTube).
        let bottom_col = Color32::from_rgb(16, 16, 18);
        let cr = CornerRadius::same(16);
        ui.painter().rect_filled(card_rect, cr, bottom_col);
        let top_h = (card_h * 0.65).min(380.0);
        crate::ui::shell::smooth_vgradient(
            ui.painter(),
            Rect::from_min_size(card_rect.min, vec2(card_rect.width(), top_h)),
            accent_tint,
            bottom_col,
        );
        // Subtle rounded border
        ui.painter().rect_stroke(card_rect, cr, egui::Stroke::new(1.0, Color32::from_white_alpha(16)), egui::StrokeKind::Inside);

        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(card_rect.shrink(20.0)));
        inner.vertical(|ui| {
            let cov_w = ui.available_width();
            let cov_h = (cov_w * 9.0 / 16.0).min(180.0);
            let (crect, cresp) = ui.allocate_exact_size(vec2(cov_w, cov_h), Sense::click());
            if let Some(cov) = &detail.cover {
                paint_cover_image(ui, cov, crect, 12.0);
            } else {
                ui.painter().rect_filled(crect, CornerRadius::same(12), Color32::from_gray(24));
            }
            if cresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                && let Some(first) = detail.videos.first()
            {
                *nav = YtNav::Watch(first.video_id.clone());
            }

            ui.add_space(16.0);
            ui.label(RichText::new(title).size(26.0).strong().color(Color32::WHITE));
            if !detail.owner.is_empty() {
                ui.add_space(6.0);
                ui.label(RichText::new(&detail.owner).size(14.0).strong().color(Color32::from_gray(235)));
            }
            let stats = if detail.stats.is_empty() && !detail.videos.is_empty() {
                format!("{} videos", detail.videos.len())
            } else {
                detail.stats.clone()
            };
            if !stats.is_empty() {
                ui.add_space(3.0);
                ui.label(RichText::new(stats).small().color(Color32::from_gray(185)));
            }

            ui.add_space(18.0);
            let btn_w = ((ui.available_width() - 10.0) / 2.0).max(100.0);
            ui.horizontal(|ui| {
                let play_btn = egui::Button::new(RichText::new("▶  Play all").strong().color(Color32::BLACK))
                    .fill(Color32::WHITE)
                    .corner_radius(CornerRadius::same(18))
                    .min_size(vec2(btn_w, 36.0));
                if ui.add(play_btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                    && !detail.videos.is_empty()
                {
                    *nav = YtNav::PlayQueue { title: title.to_owned(), videos: detail.videos.clone(), shuffle: false };
                }
                ui.add_space(10.0);
                let shuf_btn = egui::Button::new(RichText::new("🔀  Shuffle").strong().color(Color32::WHITE))
                    .fill(Color32::from_white_alpha(28))
                    .corner_radius(CornerRadius::same(18))
                    .min_size(vec2(btn_w, 36.0));
                if ui.add(shuf_btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                    && !detail.videos.is_empty()
                {
                    *nav = YtNav::PlayQueue { title: title.to_owned(), videos: detail.videos.clone(), shuffle: true };
                }
            });
        });
    };

    let draw_list = |ui: &mut Ui, filter: &mut HistoryFilter, nav: &mut YtNav| {
        ui.horizontal(|ui| {
            for (f, label) in [(HistoryFilter::All, "All"), (HistoryFilter::Videos, "Videos"), (HistoryFilter::Shorts, "Shorts")] {
                let selected = *filter == f;
                let btn = egui::Button::new(RichText::new(label).color(if selected { Color32::BLACK } else { Color32::WHITE }))
                    .fill(if selected { Color32::WHITE } else { Color32::from_white_alpha(20) })
                    .corner_radius(CornerRadius::same(8));
                if ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    *filter = f;
                }
            }
        });
        ui.add_space(10.0);

        let scroll_out = egui::ScrollArea::vertical()
            .id_salt(("yt-playlist-scroll", &detail.id))
            .auto_shrink(false)
            .show(ui, |ui| {
                if detail.videos.is_empty() {
                    if loading {
                        skeleton_rows(ui, 5, vec2(160.0, 90.0));
                    } else {
                        ui.label("No videos in this playlist.");
                    }
                    return;
                }

                for card in &detail.videos {
                    let is_short = card.duration_text == "SHORTS" || is_short_duration(&card.duration_text);
                    match *filter {
                        HistoryFilter::Videos if is_short => continue,
                        HistoryFilter::Shorts if !is_short => continue,
                        _ => {}
                    }
                    let row_w = ui.available_width();
                    let (row_rect, row_resp) = ui.allocate_exact_size(vec2(row_w, 102.0), Sense::hover());
                    if row_resp.hovered() {
                        ui.painter().rect_filled(row_rect, CornerRadius::same(10), Color32::from_white_alpha(14));
                    }
                    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(row_rect.shrink(6.0)));
                    child.horizontal_top(|ui| {
                        let (trect, tresp) = ui.allocate_exact_size(vec2(160.0, 90.0), Sense::click());
                        paint_cover_image(ui, &card.thumbnail, trect, 8.0);
                        if !card.duration_text.is_empty() {
                            let bpos = pos2(trect.right() - 5.0, trect.bottom() - 5.0);
                            let galley = ui.painter().layout_no_wrap(card.duration_text.clone(), egui::FontId::proportional(11.0), Color32::WHITE);
                            let brect = Rect::from_min_size(pos2(bpos.x - galley.size().x - 8.0, bpos.y - galley.size().y - 4.0), galley.size() + vec2(8.0, 4.0));
                            ui.painter().rect_filled(brect, CornerRadius::same(4), Color32::from_black_alpha(205));
                            ui.painter().galley(brect.min + vec2(4.0, 2.0), galley, Color32::WHITE);
                        }
                        if tresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            *nav = YtNav::Watch(card.video_id.clone());
                        }
                        ui.add_space(12.0);
                        ui.vertical(|ui| {
                            if ui.add(egui::Label::new(RichText::new(&card.title).size(14.5).strong()).wrap().sense(Sense::click())).clicked() {
                                *nav = YtNav::Watch(card.video_id.clone());
                            }
                            ui.add_space(4.0);
                            let meta = [card.channel_name.as_str(), card.views_text.as_str(), card.published_text.as_str()]
                                .into_iter()
                                .filter(|s| !s.is_empty())
                                .collect::<Vec<_>>()
                                .join("  •  ");
                            if !meta.is_empty()
                                && ui.add(egui::Label::new(RichText::new(meta).small().weak()).sense(Sense::click())).clicked()
                                && let Some(cid) = &card.channel_id
                            {
                                *nav = YtNav::Channel(cid.clone());
                            }
                        });
                    });
                    ui.add_space(4.0);
                }

                // Centered circular loader at the bottom while fetching more videos
                if loading && detail.continuation.is_some() {
                    ui.add_space(16.0);
                    ui.vertical_centered(|ui| {
                        ui.add(egui::Spinner::new().size(28.0));
                    });
                    ui.add_space(16.0);
                }
                ui.add_space(24.0);
            });

        // Trigger automatic infinite scroll when nearing bottom of the right video list.
        let remaining = scroll_out.content_size.y - (scroll_out.state.clamped_offset().y + scroll_out.inner_rect.height());
        if remaining < 500.0
            && !loading
            && matches!(*nav, YtNav::None)
            && let Some(tok) = &detail.continuation
        {
            *nav = YtNav::LoadMore(tok.clone());
        }
    };

    if two_col {
        ui.horizontal_top(|ui| {
            ui.allocate_ui(vec2(left_w, avail_h), |ui| {
                ui.vertical(|ui| draw_hero(ui, &mut nav));
            });
            ui.add_space(20.0);
            ui.allocate_ui(vec2(right_w, avail_h), |ui| {
                ui.vertical(|ui| draw_list(ui, filter, &mut nav));
            });
        });
    } else {
        ui.vertical(|ui| {
            draw_hero(ui, &mut nav);
            ui.add_space(14.0);
            draw_list(ui, filter, &mut nav);
        });
    }

    nav
}


pub fn show_history(ui: &mut Ui, state: &mut YoutubeState, backend: &Backend) -> YtNav {
    let mut nav = YtNav::None;
    let avail = ui.available_width();
    let two_col = avail >= 860.0;
    let right_w = if two_col { 260.0 } else { avail };
    let left_w = if two_col { (avail - right_w - 28.0).max(460.0) } else { avail };

    let draw_left = |ui: &mut Ui, state: &mut YoutubeState, nav: &mut YtNav| {
        ui.heading(RichText::new("Watch history").size(28.0).strong());
        ui.add_space(8.0);

        // Filter chips: All, Videos, Shorts
        ui.horizontal(|ui| {
            for (f, label) in [(HistoryFilter::All, "All"), (HistoryFilter::Videos, "Videos"), (HistoryFilter::Shorts, "Shorts")] {
                if ui.add(egui::Button::new(label).selected(state.history_filter == f)).clicked() {
                    state.history_filter = f;
                }
            }
        });
        ui.add_space(12.0);

        let q = state.history_query.trim().to_ascii_lowercase();
        let matches_q = |c: &VideoCard| {
            q.is_empty()
                || c.title.to_ascii_lowercase().contains(&q)
                || c.channel_name.to_ascii_lowercase().contains(&q)
        };

        if state.history.sections.is_empty() {
            if state.loading_feed {
                skeleton_rows(ui, 5, vec2(236.0, 132.0));
            } else {
                ui.label("No watch history found.");
            }
            return;
        }

        let sections = state.history.sections.clone();
        let filter = state.history_filter;

        for sec in &sections {
            let shorts: Vec<&VideoCard> = if matches!(filter, HistoryFilter::All | HistoryFilter::Shorts) {
                sec.shorts.iter().filter(|c| matches_q(c)).collect()
            } else {
                Vec::new()
            };
            let videos: Vec<&VideoCard> = if matches!(filter, HistoryFilter::All | HistoryFilter::Videos) {
                sec.videos.iter().filter(|c| matches_q(c)).collect()
            } else {
                Vec::new()
            };
            if shorts.is_empty() && videos.is_empty() {
                continue;
            }

            // Date section header ("Today", "Yesterday", ...)
            ui.label(RichText::new(&sec.title).size(18.0).strong());
            ui.add_space(8.0);

            // Horizontal 9:16 Shorts shelf
            if !shorts.is_empty() {
                ui.horizontal(|ui| {
                    ui.colored_label(Color32::from_rgb(255, 45, 45), "▶");
                    ui.label(RichText::new("Shorts").size(15.5).strong());
                });
                ui.add_space(6.0);
                egui::ScrollArea::horizontal().id_salt(("yt-hist-shorts", &sec.title)).show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        for card in &shorts {
                            ui.allocate_ui(vec2(160.0, 326.0), |ui| {
                                ui.vertical(|ui| {
                                    let (trect, tresp) = ui.allocate_exact_size(vec2(160.0, 268.0), Sense::click());
                                    paint_cover_image(ui, &card.thumbnail, trect, 10.0);
                                    if tresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        *nav = YtNav::Watch(card.video_id.clone());
                                    }
                                    ui.add_space(4.0);
                                    if ui.add(egui::Label::new(RichText::new(&card.title).strong()).wrap().sense(Sense::click())).clicked() {
                                        *nav = YtNav::Watch(card.video_id.clone());
                                    }
                                    if !card.views_text.is_empty() {
                                        ui.label(RichText::new(&card.views_text).small().weak());
                                    }
                                });
                            });
                            ui.add_space(10.0);
                        }
                    });
                });
                ui.add_space(12.0);
            }

            // Regular videos as YouTube-style horizontal list rows
            for card in &videos {
                let row_w = ui.available_width();
                let (row_rect, row_resp) = ui.allocate_exact_size(vec2(row_w, 146.0), Sense::hover());
                let hovered = row_resp.hovered();
                if hovered {
                    ui.painter().rect_filled(row_rect, CornerRadius::same(10), Color32::from_white_alpha(14));
                }
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(row_rect.shrink(6.0)));
                child.horizontal_top(|ui| {
                    let (trect, tresp) = ui.allocate_exact_size(vec2(236.0, 132.0), Sense::click());
                    paint_cover_image(ui, &card.thumbnail, trect, 8.0);
                    if !card.duration_text.is_empty() {
                        let bpos = pos2(trect.right() - 6.0, trect.bottom() - 6.0);
                        let galley = ui.painter().layout_no_wrap(card.duration_text.clone(), egui::FontId::proportional(11.0), Color32::WHITE);
                        let brect = Rect::from_min_size(pos2(bpos.x - galley.size().x - 8.0, bpos.y - galley.size().y - 4.0), galley.size() + vec2(8.0, 4.0));
                        ui.painter().rect_filled(brect, CornerRadius::same(4), Color32::from_black_alpha(205));
                        ui.painter().galley(brect.min + vec2(4.0, 2.0), galley, Color32::WHITE);
                    }
                    if tresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        *nav = YtNav::Watch(card.video_id.clone());
                    }
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        if ui.add(egui::Label::new(RichText::new(&card.title).size(15.5).strong()).wrap().sense(Sense::click())).clicked() {
                            *nav = YtNav::Watch(card.video_id.clone());
                        }
                        ui.add_space(4.0);
                        let meta = [card.channel_name.as_str(), card.views_text.as_str()]
                            .into_iter()
                            .filter(|s| !s.is_empty())
                            .collect::<Vec<_>>()
                            .join("  •  ");
                        if !meta.is_empty()
                            && ui.add(egui::Label::new(RichText::new(meta).small().weak()).sense(Sense::click())).clicked()
                            && let Some(cid) = &card.channel_id
                        {
                            *nav = YtNav::Channel(cid.clone());
                        }
                    });
                });
                ui.add_space(6.0);
            }

            ui.add_space(10.0);
        }

        if state.loading_feed && state.history.continuation.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Loading more...");
            });
        }
    };

    let draw_right = |ui: &mut Ui, state: &mut YoutubeState| {
        ui.add_space(if two_col { 52.0 } else { 8.0 });
        // Search watch history input with underline
        ui.horizontal(|ui| {
            crate::ui::widgets::icon_at(ui, ui.cursor().min + vec2(10.0, 12.0), crate::theme::icon::SEARCH, 15.0, Color32::from_gray(170));
            ui.add_space(24.0);
            let resp = ui.add(
                egui::TextEdit::singleline(&mut state.history_query)
                    .hint_text("Search watch history")
                    .frame(egui::Frame::NONE)
                    .desired_width(ui.available_width()),
            );
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                state.loading_feed = true;
                state.last_continuation = None;
                let q = state.history_query.trim().to_owned();
                backend.request(Req::YtHistory {
                    query: (!q.is_empty()).then_some(q),
                    continuation: None,
                });
            }
        });
        ui.separator();
        ui.add_space(16.0);

        if ui.add(egui::Button::new("🗑  Clear all watch history").frame(false)).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            state.history.sections.clear();
            state.history.continuation = None;
        }
        ui.add_space(10.0);

        let pause_lbl = if state.history_paused { "▶  Resume watch history" } else { "⏸  Pause watch history" };
        if ui.add(egui::Button::new(pause_lbl).frame(false)).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            state.history_paused = !state.history_paused;
        }
        ui.add_space(10.0);

        if ui.add(egui::Button::new("⚙  Manage all history").frame(false)).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            ui.ctx().open_url(egui::OpenUrl::new_tab("https://myactivity.google.com/product/youtube"));
        }
    };

    if two_col {
        ui.horizontal_top(|ui| {
            ui.allocate_ui(vec2(left_w, ui.available_height()), |ui| {
                ui.vertical(|ui| draw_left(ui, state, &mut nav));
            });
            ui.add_space(24.0);
            ui.allocate_ui(vec2(right_w, ui.available_height()), |ui| {
                ui.vertical(|ui| draw_right(ui, state));
            });
        });
    } else {
        ui.vertical(|ui| {
            draw_right(ui, state);
            ui.add_space(12.0);
            draw_left(ui, state, &mut nav);
        });
    }

    nav
}

pub fn show_channel(ui: &mut Ui, state: &mut YoutubeState, backend: &Backend) -> YtNav {
    let Some(ch) = state.channel.clone() else {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label("Loading channel...");
        });
        return YtNav::None;
    };

    // Wide rounded YouTube channel banner
    if let Some(banner) = &ch.banner {
        let bw = (ui.available_width() - 8.0).max(320.0);
        let bh = (bw * 0.165).clamp(115.0, 195.0);
        let (brect, _) = ui.allocate_exact_size(vec2(bw, bh), Sense::hover());
        paint_cover_image(ui, banner, brect, 14.0);
        ui.add_space(18.0);
    }

    // Real YouTube channel header: 128px circular avatar left, title / handle+subs / description / Subscribe pill right
    ui.horizontal_top(|ui| {
        let (av_r, _) = ui.allocate_exact_size(vec2(128.0, 128.0), Sense::hover());
        if let Some(av) = &ch.avatar {
            paint_cover_image(ui, av, av_r, 64.0);
        } else {
            ui.painter().circle_filled(av_r.center(), 64.0, Color32::from_gray(45));
        }
        ui.add_space(20.0);
        ui.vertical(|ui| {
            ui.add_space(2.0);
            ui.label(RichText::new(&ch.name).size(29.0).strong().color(Color32::WHITE));
            ui.add_space(4.0);
            let meta = [ch.handle.as_str(), ch.subscribers.as_str()]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("  •  ");
            if !meta.is_empty() {
                ui.label(RichText::new(meta).size(13.5).color(Color32::from_gray(172)));
            }
            if !ch.description.is_empty() {
                ui.add_space(6.0);
                let max_desc_w = (ui.available_width() - 24.0).clamp(200.0, 640.0);
                ui.allocate_ui(vec2(max_desc_w, 22.0), |ui| {
                    ui.add(egui::Label::new(RichText::new(&ch.description).size(13.2).color(Color32::from_gray(165))).truncate());
                });
            }
            ui.add_space(12.0);
            let sub_btn = egui::Button::new(
                RichText::new(if ch.subscribed { "Subscribed" } else { "Subscribe" })
                    .size(13.8)
                    .strong()
                    .color(if ch.subscribed { Color32::WHITE } else { Color32::BLACK }),
            )
            .fill(if ch.subscribed { Color32::from_white_alpha(26) } else { Color32::WHITE })
            .corner_radius(CornerRadius::same(18))
            .min_size(vec2(104.0, 36.0));
            if ui.add(sub_btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                if let Some(cm) = &mut state.channel {
                    cm.subscribed = !ch.subscribed;
                }
                backend.request(Req::YtSubscribe { channel_id: ch.id.clone(), on: !ch.subscribed });
            }
        });
    });

    ui.add_space(16.0);

    // Real YouTube underline tab bar (Home, Videos, Shorts, Live, Shows, Podcasts, Playlists, Posts)
    if !ch.tabs.is_empty() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 22.0;
            for tab in &ch.tabs {
                let g = ui.painter().layout_no_wrap(
                    tab.title.clone(),
                    egui::FontId::proportional(14.5),
                    if tab.selected { Color32::WHITE } else { Color32::from_gray(172) },
                );
                let tw = g.size().x.max(36.0);
                let (tr, tresp) = ui.allocate_exact_size(vec2(tw, 36.0), Sense::click());
                let fg = if tab.selected || tresp.hovered() { Color32::WHITE } else { Color32::from_gray(172) };
                ui.painter().text(tr.center(), Align2::CENTER_CENTER, &tab.title, egui::FontId::proportional(14.5), fg);
                if tab.selected {
                    let ul = Rect::from_min_max(pos2(tr.left(), tr.bottom() - 2.5), tr.right_bottom());
                    ui.painter().rect_filled(ul, CornerRadius::same(1), Color32::WHITE);
                }
                if tresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !tab.selected {
                    state.loading_feed = true;
                    state.last_continuation = None;
                    backend.request(Req::YtChannel { id: ch.id.clone(), params: tab.params.clone(), continuation: None });
                }
            }
        });
        let w = ui.available_width();
        let (sep, _) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
        ui.painter().line_segment([sep.left_center(), sep.right_center()], egui::Stroke::new(1.0, Color32::from_white_alpha(22)));
        ui.add_space(14.0);
    }

    let mut nav = YtNav::None;
    let on_shorts_tab = ch.tabs.iter().any(|t| t.selected && t.title.eq_ignore_ascii_case("Shorts"));
    if state.loading_feed && ch.videos.is_empty() && ch.shorts.is_empty() {
        skeleton_grid(ui, 2);
        return nav;
    }

    if on_shorts_tab || (ch.videos.is_empty() && !ch.shorts.is_empty()) {
        // Multi-row 5-column 9:16 vertical Shorts grid for the Channel Shorts tab
        let shorts_list = if !ch.shorts.is_empty() { &ch.shorts } else { &ch.videos };
        for chunk in shorts_list.chunks(5) {
            let sh_nav = shorts_shelf(ui, chunk, state, backend);
            if !matches!(sh_nav, YtNav::None) {
                nav = sh_nav;
            }
            ui.add_space(14.0);
        }
    } else {
        if !ch.videos.is_empty() {
            let vnav = video_grid(ui, &ch.videos, state, backend);
            if !matches!(vnav, YtNav::None) {
                nav = vnav;
            }
        }
        if !ch.shorts.is_empty() {
            ui.add_space(10.0);
            let sh_nav = shorts_shelf(ui, &ch.shorts, state, backend);
            if !matches!(sh_nav, YtNav::None) {
                nav = sh_nav;
            }
        }
    }

    if state.loading_feed && ch.continuation.is_some() {
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label("Loading more...");
        });
    }
    nav
}



pub(super) fn video_grid(ui: &mut Ui, videos: &[VideoCard], state: &mut YoutubeState, backend: &Backend) -> YtNav {
    let mut nav = YtNav::None;
    let use_gl = crate::renderer::active() == crate::renderer::Renderer::OpenGl;

    // Reserve right safety padding and disable implicit horizontal item_spacing so cards never clip off the right edge.
    let avail = (ui.available_width() - 12.0).max(200.0);
    let cols = ((avail / 290.0).floor() as usize).clamp(1, 5);
    let gap = 14.0;
    let card_w = ((avail - gap * (cols.saturating_sub(1) as f32)) / cols as f32).floor().max(190.0);
    let thumb_h = (card_w * 9.0 / 16.0).floor();

    let visible: Vec<&VideoCard> = videos
        .iter()
        .filter(|c| {
            !state.hidden_videos.contains(&c.video_id)
                && !c.channel_id.as_ref().is_some_and(|cid| state.hidden_channels.contains(cid))
        })
        .collect();

    let allow_hover = state.settings.video_previews && state.save_dialog.is_none() && !ui.ctx().any_popup_open();
    let clip = ui.clip_rect();
    let card_h = thumb_h + 96.0;

    for row in visible.chunks(cols) {
        // Viewport culling: skip layout & painting for rows well above/below the visible viewport
        // while keeping a 320px prefetch margin so thumbnails decode just before scrolling into view.
        let row_top = ui.cursor().min.y;
        let row_bottom = row_top + card_h;
        if row_bottom < clip.top() - 320.0 || row_top > clip.bottom() + 320.0 {
            ui.allocate_space(vec2(avail, card_h));
            ui.add_space(12.0);
            continue;
        }
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (i, card) in row.iter().enumerate() {
                if i > 0 {
                    ui.add_space(gap);
                }
                let card_origin = ui.cursor().min;
                let card_outer = Rect::from_min_size(card_origin, vec2(card_w, card_h));
                let is_hovered = allow_hover && ui.rect_contains_pointer(card_outer);
                if is_hovered {
                    state.hover_seen_this_frame = Some(card.video_id.clone());
                    // Subtle YouTube-style card hover backdrop with thin border
                    let hrect = card_outer.expand(6.0);
                    ui.painter().rect_filled(
                        hrect,
                        CornerRadius::same(12),
                        Color32::from_rgba_unmultiplied(110, 82, 70, 44),
                    );
                    ui.painter().rect_stroke(
                        hrect,
                        CornerRadius::same(12),
                        egui::Stroke::new(1.0, Color32::from_white_alpha(14)),
                        egui::StrokeKind::Inside,
                    );
                }
                let is_hover_playing = is_hovered
                    && state.hover_loaded_id.as_deref() == Some(card.video_id.as_str())
                    && state.hover_player.is_some();

                ui.allocate_ui(Vec2::new(card_w, card_h), |ui| {
                    ui.set_min_width(card_w);
                    ui.set_max_width(card_w);
                    ui.vertical(|ui| {
                        let (trect, tresp) = ui.allocate_exact_size(vec2(card_w, thumb_h), Sense::click());
                        paint_cover_image(ui, &card.thumbnail, trect, 8.0);
                        let mut hover_status = None;
                        if is_hover_playing
                            && let Some(hp) = &state.hover_player
                        {
                            hp.paint(ui, trect, use_gl);
                            hover_status = Some(hp.status());
                        }
                        let mut overlay_clicked = false;

                        // Smooth bottom black fade gradient + interactive YouTube red hover seekbar + Storyboard preview
                        let has_hover_seek = hover_status.as_ref().is_some_and(|st| !card.is_live && st.duration > 1.0);
                        if has_hover_seek
                            && let Some(st) = &hover_status
                            && let Some(hp) = &state.hover_player
                        {
                            // Smooth vertical black fade (transparent -> dark at bottom) so seekbar & time blend naturally
                            let fade_rect = Rect::from_min_max(pos2(trect.left(), trect.bottom() - 52.0), trect.right_bottom());
                            crate::ui::shell::smooth_vgradient(
                                ui.painter(),
                                fade_rect,
                                Color32::TRANSPARENT,
                                Color32::from_black_alpha(190),
                            );

                            let seek_hit = Rect::from_min_max(pos2(trect.left() + 6.0, trect.bottom() - 20.0), pos2(trect.right() - 6.0, trect.bottom()));
                            let seek_resp = ui.interact(seek_hit, egui::Id::unique(("yt-hover-seek", &card.video_id)), Sense::click_and_drag());
                            let hot = seek_resp.hovered() || seek_resp.dragged();
                            let bar_h = if hot { 4.5 } else { 3.0 };
                            let bar_y = trect.bottom() - 7.0;
                            let track = Rect::from_min_max(
                                pos2(trect.left() + 8.0, bar_y - bar_h * 0.5),
                                pos2(trect.right() - 8.0, bar_y + bar_h * 0.5),
                            );
                            let frac = (st.position / st.duration).clamp(0.0, 1.0) as f32;
                            ui.painter().rect_filled(track, CornerRadius::same(2), Color32::from_white_alpha(85));
                            ui.painter().rect_filled(
                                Rect::from_min_max(track.left_top(), pos2(track.left() + track.width() * frac, track.bottom())),
                                CornerRadius::same(2),
                                Color32::from_rgb(255, 20, 35),
                            );
                            let knob_r = if hot { 6.0 } else { 3.8 };
                            let knob_x = track.left() + track.width() * frac;
                            ui.painter().circle_filled(pos2(knob_x, track.center().y), knob_r, Color32::from_rgb(255, 20, 35));

                            if hot
                                && let Some(ptr) = ui.ctx().pointer_hover_pos()
                            {
                                let h_frac = ((ptr.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0);
                                let h_sec = h_frac as f64 * st.duration;
                                let h_lbl = fmt_secs(h_sec);
                                // Real YouTube Storyboard frame preview above the hover seekbar!
                                if let Some(spec) = state.hover_plan.as_ref().and_then(|p| p.storyboard_spec.as_deref()) {
                                    let clamped_x = ptr.x.clamp(trect.left() + 86.0, trect.right() - 86.0);
                                    paint_storyboard_preview(ui, spec, h_sec, st.duration, pos2(clamped_x, track.top() - 6.0), &h_lbl);
                                } else {
                                    let g = ui.painter().layout_no_wrap(h_lbl, egui::FontId::proportional(11.0), Color32::WHITE);
                                    let pill_x = ptr.x.clamp(trect.left() + 26.0, trect.right() - 26.0);
                                    let prect = Rect::from_center_size(pos2(pill_x, track.top() - 14.0), g.size() + vec2(10.0, 4.0));
                                    ui.painter().rect_filled(prect, CornerRadius::same(4), Color32::from_black_alpha(220));
                                    ui.painter().galley(prect.min + vec2(5.0, 2.0), g, Color32::WHITE);
                                }
                            }
                            if (seek_resp.clicked() || seek_resp.dragged())
                                && let Some(ptr) = seek_resp.interact_pointer_pos()
                            {
                                overlay_clicked = true;
                                let target = ((ptr.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0) as f64 * st.duration;
                                let _ = hp.seek_abs(target);
                            }
                        } else if let Some(&(pos, dur)) = state.watch_progress.get(&card.video_id)
                            && dur > 1.0
                        {
                            // Static red watched progress bar when not hover-playing
                            let frac = (pos / dur).clamp(0.0, 1.0) as f32;
                            let bg = Rect::from_min_max(pos2(trect.left(), trect.bottom() - 3.5), trect.right_bottom());
                            let fg = Rect::from_min_max(bg.left_top(), pos2(bg.left() + bg.width() * frac, bg.bottom()));
                            ui.painter().rect_filled(bg, CornerRadius::ZERO, Color32::from_black_alpha(150));
                            ui.painter().rect_filled(fg, CornerRadius::ZERO, Color32::from_rgb(255, 30, 30));
                        }

                        // Duration / Live / Hover-elapsed badge
                        let badge_owned;
                        let badge = if card.is_live {
                            "LIVE"
                        } else if let Some(st) = &hover_status
                            && st.duration > 1.0
                        {
                            badge_owned = format!("{} / {}", fmt_secs(st.position), fmt_secs(st.duration));
                            badge_owned.as_str()
                        } else {
                            card.duration_text.as_str()
                        };
                        if !badge.is_empty() {
                            let bg = if card.is_live { Color32::from_rgb(204, 0, 0) } else { Color32::from_black_alpha(195) };
                            let bottom_pad = if has_hover_seek { 15.0 } else { 6.0 };
                            let bpos = pos2(trect.right() - 8.0, trect.bottom() - bottom_pad);
                            let galley = ui.painter().layout_no_wrap(badge.to_owned(), egui::FontId::proportional(11.0), Color32::WHITE);
                            let brect = Rect::from_min_size(pos2(bpos.x - galley.size().x - 8.0, bpos.y - galley.size().y - 4.0), galley.size() + vec2(8.0, 4.0));
                            ui.painter().rect_filled(brect, CornerRadius::same(4), bg);
                            ui.painter().galley(brect.min + vec2(4.0, 2.0), galley, Color32::WHITE);
                        }

                        // Smooth curvy circular top-right Mute/Unmute + CC buttons AND top-left Watch later + Queue quick actions on hovered card
                        if is_hovered {
                            let wl_rect = Rect::from_min_size(pos2(trect.left() + 8.0, trect.top() + 8.0), vec2(32.0, 32.0));
                            let q_rect = Rect::from_min_size(pos2(trect.left() + 8.0, trect.top() + 44.0), vec2(32.0, 32.0));

                            let wl_resp = ui.interact(wl_rect, egui::Id::unique(("yt-hover-wl", &card.video_id)), Sense::click());
                            ui.painter().circle_filled(wl_rect.center(), 15.5, Color32::from_black_alpha(if wl_resp.hovered() { 205 } else { 135 }));
                            yt_icon(ui, wl_rect.center(), 18.0, "bytes://yt-icons/watch_later.png", include_bytes!("../../../assets/yt-icons/watch_later.png"), Color32::WHITE);
                            if wl_resp.on_hover_text("Watch later").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                overlay_clicked = true;
                                state.last_saved_thumb = Some((card.video_id.clone(), card.thumbnail.clone()));
                                backend.request(Req::YtSaveToPlaylist { playlist_id: "WL".into(), video_id: card.video_id.clone() });
                            }

                            let q_resp = ui.interact(q_rect, egui::Id::unique(("yt-hover-q", &card.video_id)), Sense::click());
                            ui.painter().circle_filled(q_rect.center(), 15.5, Color32::from_black_alpha(if q_resp.hovered() { 205 } else { 135 }));
                            crate::ui::widgets::icon_at(ui, q_rect.center(), crate::theme::icon::LIST_PLUS, 15.0, Color32::WHITE);
                            if q_resp.on_hover_text("Add to queue").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                overlay_clicked = true;
                                state.queue.push((*card).clone());
                                state.saved_toast = Some("Added to queue".into());
                            }

                            let mute_rect = Rect::from_min_size(pos2(trect.right() - 42.0, trect.top() + 8.0), vec2(34.0, 34.0));
                            let cc_rect = Rect::from_min_size(pos2(trect.right() - 42.0, trect.top() + 48.0), vec2(34.0, 34.0));

                            let m_resp = ui.interact(mute_rect, egui::Id::unique(("yt-hover-mute", &card.video_id)), Sense::click());
                            let m_bg = if m_resp.hovered() { Color32::from_black_alpha(195) } else { Color32::from_black_alpha(125) };
                            ui.painter().circle_filled(mute_rect.center(), 16.5, m_bg);
                            ui.painter().circle_stroke(mute_rect.center(), 16.5, egui::Stroke::new(1.0, Color32::from_white_alpha(32)));
                            paint_yt_mute_icon(ui.painter(), mute_rect.center(), state.hover_muted);
                            if m_resp.on_hover_text(if state.hover_muted { "Unmute" } else { "Mute" }).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                overlay_clicked = true;
                                state.hover_muted = !state.hover_muted;
                                if let Some(hp) = &state.hover_player {
                                    let _ = hp.set_muted(state.hover_muted);
                                }
                            }

                            let c_resp = ui.interact(cc_rect, egui::Id::unique(("yt-hover-cc", &card.video_id)), Sense::click());
                            let c_bg = if c_resp.hovered() { Color32::from_black_alpha(195) } else { Color32::from_black_alpha(125) };
                            ui.painter().circle_filled(cc_rect.center(), 16.5, c_bg);
                            ui.painter().circle_stroke(cc_rect.center(), 16.5, egui::Stroke::new(1.0, Color32::from_white_alpha(32)));
                            paint_yt_cc_icon(ui.painter(), cc_rect.center(), state.hover_cc);
                            if c_resp.on_hover_text("Subtitles/closed captions").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                overlay_clicked = true;
                                state.hover_cc = !state.hover_cc;
                                if let Some(hp) = &state.hover_player {
                                    if state.hover_cc {
                                        if let Some(cap) = state.hover_plan.as_ref().and_then(|p| p.captions.first()) {
                                            let _ = hp.add_subtitle(&cap.url, &cap.name, &cap.lang_code);
                                        }
                                    } else {
                                        let _ = hp.set_subtitle(None);
                                    }
                                }
                            }
                        }
                        if !overlay_clicked && tresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            state.stop_hover();
                            nav = YtNav::Watch(card.video_id.clone());
                        }
                        ui.add_space(6.0);
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            if let Some(av) = &card.channel_avatar {
                                track_remote_image(ui.ctx(), av);
                                let av_img = egui::Image::from_uri(av)
                                    .fit_to_exact_size(vec2(34.0, 34.0))
                                    .corner_radius(CornerRadius::same(17));
                                if ui.add(av_img.sense(Sense::click())).clicked()
                                    && let Some(cid) = &card.channel_id
                                {
                                    nav = YtNav::Channel(cid.clone());
                                }
                            }
                            let text_w = (card_w - if card.channel_avatar.is_some() { 40.0 } else { 0.0 } - 28.0).max(70.0);
                            ui.allocate_ui(vec2(text_w, 70.0), |ui| {
                                ui.set_min_width(text_w);
                                ui.set_max_width(text_w);
                                ui.vertical(|ui| {
                                    if ui.add(egui::Label::new(RichText::new(&card.title).size(13.8).strong().color(Color32::from_gray(244))).wrap().sense(Sense::click())).clicked() {
                                        state.stop_hover();
                                        nav = YtNav::Watch(card.video_id.clone());
                                    }
                                    if !card.channel_name.is_empty()
                                        && ui.add(egui::Label::new(RichText::new(&card.channel_name).size(12.0).color(Color32::from_gray(170))).sense(Sense::click())).clicked()
                                        && let Some(cid) = &card.channel_id
                                    {
                                        nav = YtNav::Channel(cid.clone());
                                    }
                                    let meta = [card.views_text.as_str(), card.published_text.as_str()]
                                        .into_iter()
                                        .filter(|s| !s.is_empty())
                                        .collect::<Vec<_>>()
                                        .join("  •  ");
                                    if !meta.is_empty() {
                                        ui.label(RichText::new(meta).size(12.0).color(Color32::from_gray(165)));
                                    }
                                });
                            });
                            // Clean borderless YouTube-style ⋮ card menu (transparent until hovered)
                            let menu_anchor = pos2(card_outer.right() - 316.0, trect.bottom() + 4.0);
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
                                ui.spacing_mut().button_padding = vec2(6.0, 3.0);
                                ui.menu_button(RichText::new("⋮").size(17.0).color(Color32::from_gray(215)), |ui| {
                                ui.set_min_width(215.0);
                                ui.set_max_width(230.0);
                                if card_menu_item(ui, crate::theme::icon::LIST_PLUS, "Add to queue").clicked() {
                                    state.queue.push((*card).clone());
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
                                if card_menu_item(ui, crate::theme::icon::CHEVRON_DOWN, "Download").clicked() {
                                    state.start_download(card.video_id.clone(), card.title.clone(), backend);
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
                                    state.saved_toast = Some("Video removed from feed".into());
                                    ui.close();
                                }
                                if let Some(cid) = &card.channel_id {
                                    if card_menu_item(ui, crate::theme::icon::TRASH_2, "Don't recommend channel").clicked() {
                                        state.hidden_channels.insert(cid.clone());
                                        state.saved_toast = Some("Channel hidden from feed".into());
                                        ui.close();
                                    }
                                    if card_menu_item(ui, crate::theme::icon::USER, "Open channel").clicked() {
                                        nav = YtNav::Channel(cid.clone());
                                        ui.close();
                                    }
                                }
                                });
                            });
                        });
                    });
                });
            }
        });
        ui.add_space(12.0);
    }

    nav
}

/// Render a description line turning any YouTube timestamp (`0:45`, `12:30`, `1:05:12`)
/// YouTube-style 9:16 vertical Shorts shelf shown inline on the Home tab.
pub(super) fn shorts_shelf(ui: &mut Ui, shorts: &[VideoCard], state: &mut YoutubeState, backend: &Backend) -> YtNav {
    let mut nav = YtNav::None;
    let visible: Vec<&VideoCard> = shorts
        .iter()
        .filter(|c| !state.hidden_videos.contains(&c.video_id))
        .collect();
    if visible.is_empty() {
        return nav;
    }

    // Header: Official Red YouTube Shorts icon + bold "Shorts"
    ui.horizontal(|ui| {
        let (ir, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
        yt_icon(ui, ir.center(), 22.0, "bytes://yt-icons/shorts_filled.png", include_bytes!("../../../assets/yt-icons/shorts_filled.png"), Color32::from_rgb(255, 0, 51));
        ui.add_space(6.0);
        ui.label(RichText::new("Shorts").size(19.0).strong().color(Color32::WHITE));
    });
    ui.add_space(10.0);

    let avail = (ui.available_width() - 12.0).max(200.0);
    let cols = ((avail / 185.0).floor() as usize).clamp(2, 5);
    let gap = 14.0;
    let card_w = ((avail - gap * (cols.saturating_sub(1) as f32)) / cols as f32).floor().max(140.0);
    let thumb_h = (card_w * 16.0 / 9.0).round().min(360.0);
    let card_h = thumb_h + 74.0;

    let allow_hover = state.settings.video_previews && state.save_dialog.is_none() && !ui.ctx().any_popup_open();

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (i, card) in visible.iter().take(cols).enumerate() {
            if i > 0 {
                ui.add_space(gap);
            }
            let origin = ui.cursor().min;
            let outer = Rect::from_min_size(origin, vec2(card_w, card_h));
            if allow_hover && ui.rect_contains_pointer(outer) {
                let hrect = outer.expand(6.0);
                ui.painter().rect_filled(hrect, CornerRadius::same(12), Color32::from_rgba_unmultiplied(110, 82, 70, 50));
                ui.painter().rect_stroke(hrect, CornerRadius::same(12), egui::Stroke::new(1.0, Color32::from_white_alpha(16)), egui::StrokeKind::Inside);
            }
            ui.allocate_ui(vec2(card_w, card_h), |ui| {
                ui.set_min_width(card_w);
                ui.set_max_width(card_w);
                ui.vertical(|ui| {
                    let (trect, tresp) = ui.allocate_exact_size(vec2(card_w, thumb_h), Sense::click());
                    paint_cover_image(ui, &card.thumbnail, trect, 12.0);
                    if tresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        state.stop_hover();
                        nav = YtNav::Short(Box::new((*card).clone()));
                    }
                    ui.add_space(8.0);
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let tw = (card_w - 26.0).max(80.0);
                        ui.allocate_ui(vec2(tw, 56.0), |ui| {
                            ui.set_min_width(tw);
                            ui.set_max_width(tw);
                            ui.vertical(|ui| {
                                if ui.add(egui::Label::new(RichText::new(&card.title).size(13.5).strong().color(Color32::from_gray(244))).wrap().sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                    state.stop_hover();
                                    nav = YtNav::Short(Box::new((*card).clone()));
                                }
                                if !card.views_text.is_empty() {
                                    ui.add_space(2.0);
                                    ui.label(RichText::new(&card.views_text).size(12.0).color(Color32::from_gray(165)));
                                }
                            });
                        });
                        let menu_anchor = pos2(outer.right() - 316.0, trect.bottom() + 4.0);
                        ui.scope(|ui| {
                            let v = ui.visuals_mut();
                            v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                            v.widgets.inactive.bg_stroke = egui::Stroke::NONE;
                            v.widgets.hovered.weak_bg_fill = Color32::from_white_alpha(22);
                            v.widgets.hovered.bg_stroke = egui::Stroke::NONE;
                            v.widgets.inactive.corner_radius = CornerRadius::same(14);
                            v.widgets.hovered.corner_radius = CornerRadius::same(14);
                            ui.spacing_mut().button_padding = vec2(5.0, 2.0);
                            ui.menu_button(RichText::new("⋮").size(16.0).color(Color32::from_gray(215)), |ui| {
                                ui.set_min_width(195.0);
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
                                    ui.ctx().copy_text(format!("https://youtube.com/shorts/{}", card.video_id));
                                    state.saved_toast = Some("Copied Shorts link".into());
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
                });
            });
        }
    });

    nav
}

