//! Native YouTube Settings page (Account, Time management, Notifications, Playback and
//! performance, Downloads, Privacy, Connected apps, Billing and payments, Advanced settings).

use egui::{Align2, Color32, CornerRadius, RichText, Sense, Stroke, Ui, pos2, vec2};
use serde::{Deserialize, Serialize};

use super::App;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum YtSettingsTab {
    #[default]
    Account,
    TimeManagement,
    Notifications,
    Playback,
    Downloads,
    Privacy,
    ConnectedApps,
    Billing,
    Advanced,
}

impl YtSettingsTab {
    const ALL: [Self; 9] = [
        Self::Account,
        Self::TimeManagement,
        Self::Notifications,
        Self::Playback,
        Self::Downloads,
        Self::Privacy,
        Self::ConnectedApps,
        Self::Billing,
        Self::Advanced,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Account => "Account",
            Self::TimeManagement => "Time management",
            Self::Notifications => "Notifications",
            Self::Playback => "Playback and performance",
            Self::Downloads => "Downloads",
            Self::Privacy => "Privacy",
            Self::ConnectedApps => "Connected apps",
            Self::Billing => "Billing and payments",
            Self::Advanced => "Advanced settings",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DownloadQuality {
    Best,
    High,
    #[default]
    Standard,
    Low,
}

impl DownloadQuality {
    fn label(self) -> &'static str {
        match self {
            Self::Best => "Best available (1080p+)",
            Self::High => "High (720p)",
            Self::Standard => "Standard (480p)",
            Self::Low => "Low (360p)",
        }
    }

    pub fn max_height(self) -> u32 {
        match self {
            Self::Best => 2160,
            Self::High => 720,
            Self::Standard => 480,
            Self::Low => 360,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct YtSettings {
    pub share_activity: bool,
    pub usage_id: Option<String>,
    // Time management
    pub data_saver: bool,
    pub shorts_limit_enabled: bool,
    /// Daily Shorts feed limit in minutes (`0`, `15`, `30`, `45`, `60`, `120`).
    pub shorts_limit_mins: u32,
    // Notifications
    pub notif_desktop: bool,
    pub notif_subscriptions: bool,
    pub notif_recommended: bool,
    pub notif_channel_activity: bool,
    pub notif_comment_activity: bool,
    pub notif_mentions: bool,
    pub notif_reusing: bool,
    pub notif_promotional: bool,
    pub email_all: bool,
    pub email_product_updates: bool,
    pub email_premium: bool,
    pub email_creator_updates: bool,
    pub email_brand_partnerships: bool,
    pub email_brand_linking: bool,
    pub email_family: bool,
    // Playback and performance
    pub info_cards: bool,
    pub video_previews: bool,
    pub sponsorblock: bool,
    pub dearrow: bool,
    pub hwdec: bool,
    pub caption_scale: f32,
    pub caption_bg_opacity: f32,
    // Downloads
    pub download_quality: DownloadQuality,
    // Privacy
    pub private_subscriptions: bool,
    pub allow_mentions: bool,
    pub live_chat_top_fans: bool,
    pub live_chat_superchat_celebrations: bool,
    // Billing
    pub quick_purchase: bool,
}

impl Default for YtSettings {
    fn default() -> Self {
        Self {
            data_saver: false,
            share_activity: false,
            usage_id: None,
            shorts_limit_enabled: false,
            shorts_limit_mins: 60,
            notif_desktop: false,
            notif_subscriptions: true,
            notif_recommended: true,
            notif_channel_activity: true,
            notif_comment_activity: true,
            notif_mentions: true,
            notif_reusing: true,
            notif_promotional: true,
            email_all: true,
            email_product_updates: false,
            email_premium: false,
            email_creator_updates: false,
            email_brand_partnerships: false,
            email_brand_linking: true,
            email_family: false,
            info_cards: true,
            video_previews: true,
            sponsorblock: true,
            dearrow: false,
            hwdec: cfg!(any(target_os = "macos", target_os = "windows")),
            caption_scale: 1.0,
            caption_bg_opacity: 0.75,
            download_quality: DownloadQuality::Standard,
            private_subscriptions: false,
            allow_mentions: true,
            live_chat_top_fans: true,
            live_chat_superchat_celebrations: true,
            quick_purchase: false,
        }
    }
}

impl YtSettings {
    fn path() -> std::path::PathBuf {
        crate::data_dir().join("yt-settings.json")
    }

    pub fn load() -> Self {
        std::fs::read(Self::path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let p = Self::path();
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(bytes) = serde_json::to_vec_pretty(self) {
            let _ = std::fs::write(p, bytes);
        }
    }
}

const YT_BLUE: Color32 = Color32::from_rgb(62, 166, 255);

fn yt_toggle(ui: &mut Ui, on: &mut bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(38.0, 20.0), Sense::click());
    let track = if *on {
        Color32::from_rgba_unmultiplied(62, 166, 255, 110)
    } else {
        Color32::from_gray(72)
    };
    let knob = if *on { YT_BLUE } else { Color32::from_gray(175) };
    ui.painter().rect_filled(rect.shrink2(vec2(0.0, 3.0)), CornerRadius::same(7), track);
    let kx = if *on { rect.right() - 10.0 } else { rect.left() + 10.0 };
    ui.painter().circle_filled(pos2(kx, rect.center().y), 9.0, knob);
    let clicked = resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
    if clicked {
        *on = !*on;
    }
    clicked
}

fn yt_radio(ui: &mut Ui, selected: bool, label: &str) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        let (r, resp) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click());
        let ring = if selected { YT_BLUE } else { Color32::from_gray(150) };
        ui.painter().circle_stroke(r.center(), 8.5, Stroke::new(1.8, ring));
        if selected {
            ui.painter().circle_filled(r.center(), 4.5, YT_BLUE);
        }
        ui.add_space(6.0);
        let lresp = ui.add(egui::Label::new(RichText::new(label).size(13.5).color(Color32::from_gray(232))).sense(Sense::click()));
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() || lresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            clicked = true;
        }
    });
    clicked
}

fn yt_link(ui: &mut Ui, text: &str, url: &str) {
    if ui
        .add(egui::Label::new(RichText::new(text).size(13.2).color(YT_BLUE)).sense(Sense::click()))
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
    }
}

fn yt_divider(ui: &mut Ui) {
    ui.add_space(12.0);
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
    ui.painter().line_segment([r.left_center(), r.right_center()], Stroke::new(1.0, Color32::from_white_alpha(22)));
    ui.add_space(14.0);
}

fn toggle_setting_row(ui: &mut Ui, title: &str, desc: &str, val: &mut bool) -> bool {
    let mut changed = false;
    ui.horizontal_top(|ui| {
        if yt_toggle(ui, val) {
            changed = true;
        }
        ui.add_space(14.0);
        ui.vertical(|ui| {
            ui.label(RichText::new(title).size(13.8).strong().color(Color32::from_gray(242)));
            if !desc.is_empty() {
                ui.add_space(2.0);
                ui.add(egui::Label::new(RichText::new(desc).size(12.5).color(Color32::from_gray(162))).wrap());
            }
        });
    });
    ui.add_space(14.0);
    changed
}

fn fmt_limit_mins(mins: u32) -> String {
    match mins {
        0 => "0 minutes".into(),
        60 => "1 hour".into(),
        120 => "2 hours".into(),
        m => format!("{m} minutes"),
    }
}

fn downloads_dir() -> std::path::PathBuf {
    crate::yt::downloads_dir()
}

/// Render the full YouTube Settings page (left category sidebar + scrollable right detail pane).
pub fn show_yt_settings(app: &mut App, ui: &mut Ui) {
    let avail_w = ui.available_width();
    let left_w = 212.0_f32.min(avail_w * 0.30).max(160.0);
    let right_w = (avail_w - left_w - 28.0).max(300.0);

    let mut dirty = false;

    ui.horizontal_top(|ui| {
        // ---- Left Settings Category Sidebar (single clean list, no duplicates)
        ui.allocate_ui(vec2(left_w, ui.available_height()), |ui| {
            ui.set_min_width(left_w);
            ui.set_max_width(left_w);
            ui.vertical(|ui| {
                ui.add_space(6.0);
                ui.label(RichText::new("Settings").size(19.0).strong().color(Color32::from_gray(215)));
                ui.add_space(14.0);
                for tab in YtSettingsTab::ALL {
                    let active = app.yt.settings_tab == tab;
                    let (r, resp) = ui.allocate_exact_size(vec2(left_w - 8.0, 38.0), Sense::click());
                    let bg = if active {
                        Color32::from_white_alpha(26)
                    } else if resp.hovered() {
                        Color32::from_white_alpha(14)
                    } else {
                        Color32::TRANSPARENT
                    };
                    if bg != Color32::TRANSPARENT {
                        ui.painter().rect_filled(r, CornerRadius::same(8), bg);
                    }
                    ui.painter().text(
                        pos2(r.left() + 14.0, r.center().y),
                        Align2::LEFT_CENTER,
                        tab.label(),
                        egui::FontId::proportional(13.8),
                        if active { Color32::WHITE } else { Color32::from_gray(215) },
                    );
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        app.yt.settings_tab = tab;
                    }
                    ui.add_space(2.0);
                }
            });
        });

        ui.add_space(24.0);

        // ---- Right Settings Detail Pane
        ui.allocate_ui(vec2(right_w, ui.available_height()), |ui| {
            ui.set_min_width(right_w);
            ui.set_max_width(right_w.min(820.0));
            ui.vertical(|ui| {
                ui.add_space(6.0);
                match app.yt.settings_tab {
                    YtSettingsTab::Account => show_account_tab(app, ui),
                    YtSettingsTab::TimeManagement => {
                        dirty |= show_time_management_tab(app, ui);
                    }
                    YtSettingsTab::Notifications => {
                        dirty |= show_notifications_tab(app, ui);
                    }
                    YtSettingsTab::Playback => {
                        dirty |= show_playback_tab(app, ui);
                    }
                    YtSettingsTab::Downloads => {
                        dirty |= show_downloads_tab(app, ui);
                    }
                    YtSettingsTab::Privacy => {
                        dirty |= show_privacy_tab(app, ui);
                    }
                    YtSettingsTab::ConnectedApps => show_connected_apps_tab(ui),
                    YtSettingsTab::Billing => {
                        dirty |= show_billing_tab(app, ui);
                    }
                    YtSettingsTab::Advanced => show_advanced_tab(app, ui),
                }
            });
        });
    });

    // Shorts feed daily limit modal (matches YouTube's radio dialog)
    if app.yt.shorts_limit_modal {
        let mut open = true;
        let mut confirm = false;
        egui::Window::new("yt-shorts-limit-modal")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .fixed_size(vec2(310.0, 320.0))
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_rgb(33, 33, 33))
                    .stroke(Stroke::new(1.0, Color32::from_white_alpha(26)))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(22)),
            )
            .show(ui.ctx(), |ui| {
                ui.label(RichText::new("Shorts feed limit").size(17.5).strong().color(Color32::WHITE));
                ui.add_space(16.0);
                for mins in [0_u32, 15, 30, 45, 60, 120] {
                    if yt_radio(ui, app.yt.shorts_limit_draft == mins, &fmt_limit_mins(mins)) {
                        app.yt.shorts_limit_draft = mins;
                    }
                    ui.add_space(10.0);
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    let btn_w = (ui.available_width() - 10.0) * 0.5;
                    let cancel = egui::Button::new(RichText::new("Cancel").size(13.5).strong().color(Color32::WHITE))
                        .fill(Color32::from_white_alpha(24))
                        .corner_radius(CornerRadius::same(18))
                        .min_size(vec2(btn_w, 36.0));
                    if ui.add(cancel).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        open = false;
                    }
                    ui.add_space(10.0);
                    let ok = egui::Button::new(RichText::new("Confirm").size(13.5).strong().color(Color32::BLACK))
                        .fill(Color32::WHITE)
                        .corner_radius(CornerRadius::same(18))
                        .min_size(vec2(btn_w, 36.0));
                    if ui.add(ok).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        confirm = true;
                        open = false;
                    }
                });
            });
        if confirm {
            app.yt.settings.shorts_limit_mins = app.yt.shorts_limit_draft;
            app.yt.settings.shorts_limit_enabled = true;
            dirty = true;
        }
        if !open {
            app.yt.shorts_limit_modal = false;
        }
    }

    if dirty {
        app.yt.settings.save();
    }
}

fn show_account_tab(app: &mut App, ui: &mut Ui) {
    ui.label(RichText::new("Account").size(14.5).strong().color(Color32::from_gray(235)));
    ui.add_space(14.0);
    ui.label(RichText::new("Choose how you appear and what you see on YouTube").size(22.0).strong().color(Color32::WHITE));
    ui.add_space(6.0);
    if app.logged_in {
        let who = app.account_name.as_deref().filter(|s| !s.is_empty()).unwrap_or("Google Account");
        ui.label(RichText::new(format!("Signed in as {who}")).size(13.0).color(Color32::from_gray(165)));
    } else {
        ui.label(RichText::new("Not signed in").size(13.0).color(Color32::from_gray(165)));
    }
    yt_divider(ui);

    ui.label(RichText::new("Your YouTube channel").size(16.0).strong().color(Color32::WHITE));
    ui.add_space(4.0);
    ui.label(
        RichText::new("This is your public presence on YouTube. You need a channel to upload your own videos, comment on videos, or create playlists.")
            .size(12.5)
            .color(Color32::from_gray(160)),
    );
    ui.add_space(16.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(170.0, 24.0), |ui| {
            ui.label(RichText::new("Your channel").size(13.2).strong().color(Color32::from_gray(230)));
        });
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                let (av_r, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                if let Some(photo) = app.account_avatar.as_deref() {
                    egui::Image::from_uri(photo).corner_radius(CornerRadius::same(22)).paint_at(ui, av_r);
                } else {
                    ui.painter().circle_filled(av_r.center(), 22.0, Color32::from_rgb(200, 72, 30));
                    let ch = app.account_name.as_deref().and_then(|s| s.chars().next()).unwrap_or('Y').to_ascii_uppercase().to_string();
                    ui.painter().text(av_r.center(), Align2::CENTER_CENTER, ch, egui::FontId::proportional(19.0), Color32::WHITE);
                }
                ui.add_space(12.0);
                let name = app.account_name.as_deref().filter(|s| !s.is_empty()).unwrap_or("YouTube User");
                ui.label(RichText::new(name).size(14.5).strong().color(Color32::WHITE));
            });
            ui.add_space(12.0);
            yt_link(ui, "Channel status and features", "https://studio.youtube.com/channel/UC/editing/details");
            ui.add_space(6.0);
            yt_link(ui, "Add or manage your channel(s)", "https://www.youtube.com/channel_switcher");
            ui.add_space(6.0);
            if ui
                .add(egui::Label::new(RichText::new("View advanced settings").size(13.2).color(YT_BLUE)).sense(Sense::click()))
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                app.yt.settings_tab = YtSettingsTab::Advanced;
            }
        });
    });

    yt_divider(ui);

    ui.label(RichText::new("Your account").size(16.0).strong().color(Color32::WHITE));
    ui.add_space(4.0);
    ui.label(RichText::new("You sign in to YouTube with your Google Account").size(12.5).color(Color32::from_gray(160)));
    ui.add_space(16.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(170.0, 24.0), |ui| {
            ui.label(RichText::new("Google Account").size(13.2).strong().color(Color32::from_gray(230)));
        });
        ui.vertical(|ui| {
            yt_link(ui, "View or change your Google Account settings", "https://myaccount.google.com/");
            ui.label(RichText::new("You will be redirected to your Google Account page").size(12.2).color(Color32::from_gray(155)));
        });
    });
    ui.add_space(14.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(170.0, 24.0), |ui| {
            ui.label(RichText::new("Family Center").size(13.2).strong().color(Color32::from_gray(230)));
        });
        ui.vertical(|ui| {
            yt_link(ui, "Manage kids profiles and features for teens", "https://families.google.com/");
            ui.label(RichText::new("Tools to connect parents, kids, and teens on YouTube").size(12.2).color(Color32::from_gray(155)));
        });
    });
    ui.add_space(14.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(170.0, 24.0), |ui| {
            ui.label(RichText::new("Membership").size(13.2).strong().color(Color32::from_gray(230)));
        });
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("No membership  |").size(13.2).strong().color(Color32::from_gray(230)));
                yt_link(ui, "Get YouTube Premium", "https://www.youtube.com/premium");
            });
            ui.label(RichText::new("YouTube Premium offers uninterrupted music, ad-free videos, and more").size(12.2).color(Color32::from_gray(155)));
        });
    });
    ui.add_space(18.0);

    ui.horizontal(|ui| {
        if app.logged_in {
            if ui
                .add(
                    egui::Button::new(RichText::new("Sign out").size(13.0).color(Color32::WHITE))
                        .fill(Color32::from_white_alpha(20))
                        .corner_radius(CornerRadius::same(16)),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                app.backend.request(crate::backend::Req::Logout);
            }
        } else if ui
            .add(
                egui::Button::new(RichText::new("Sign in with Google").size(13.0).strong().color(Color32::BLACK))
                    .fill(YT_BLUE)
                    .corner_radius(CornerRadius::same(16)),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            app.start_sign_in(ui.ctx());
        }
    });
}

fn show_time_management_tab(app: &mut App, ui: &mut Ui) -> bool {
    let mut dirty = false;
    ui.label(RichText::new("Time management").size(14.5).strong().color(Color32::from_gray(235)));
    ui.add_space(14.0);
    ui.label(RichText::new("Manage your time on YouTube").size(22.0).strong().color(Color32::WHITE));
    yt_divider(ui);

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(170.0, 24.0), |ui| {
            ui.label(RichText::new("Daily limits").size(13.2).strong().color(Color32::from_gray(230)));
        });
        ui.horizontal_top(|ui| {
            if yt_toggle(ui, &mut app.yt.settings.shorts_limit_enabled) {
                dirty = true;
            }
            ui.add_space(14.0);
            ui.vertical(|ui| {
                ui.label(RichText::new("Shorts feed").size(13.8).strong().color(Color32::from_gray(242)));
                ui.add_space(2.0);
                if app.yt.settings.shorts_limit_enabled {
                    let lim = fmt_limit_mins(app.yt.settings.shorts_limit_mins);
                    ui.label(
                        RichText::new(format!("Scrolling is paused after {lim} but you may still see individual Shorts"))
                            .size(12.5)
                            .color(Color32::from_gray(165)),
                    );
                    ui.add_space(6.0);
                    if ui
                        .add(egui::Label::new(RichText::new("Change limit  ›").size(13.2).strong().color(YT_BLUE)).sense(Sense::click()))
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        app.yt.shorts_limit_draft = app.yt.settings.shorts_limit_mins;
                        app.yt.shorts_limit_modal = true;
                    }
                } else {
                    ui.label(RichText::new("Set how much time you can scroll on Shorts each day").size(12.5).color(Color32::from_gray(165)));
                }
            });
        });
    });
    dirty
}

fn show_notifications_tab(app: &mut App, ui: &mut Ui) -> bool {
    let mut dirty = false;
    ui.label(RichText::new("Notifications").size(14.5).strong().color(Color32::from_gray(235)));
    ui.add_space(14.0);
    ui.label(RichText::new("Choose when and how to be notified").size(22.0).strong().color(Color32::WHITE));
    ui.add_space(4.0);
    ui.label(RichText::new("Select push and email notifications you'd like to receive").size(12.5).color(Color32::from_gray(160)));
    yt_divider(ui);

    ui.label(RichText::new("General").size(16.0).strong().color(Color32::WHITE));
    ui.add_space(4.0);
    ui.label(RichText::new("Manage your desktop notifications").size(12.5).color(Color32::from_gray(160)));
    ui.add_space(14.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(170.0, 24.0), |ui| {
            ui.label(RichText::new("Desktop notifications").size(13.2).strong().color(Color32::from_gray(230)));
        });
        ui.vertical(|ui| {
            dirty |= toggle_setting_row(
                ui,
                "Get notifications in this app",
                "Receive notifications on your computer while using YouTube",
                &mut app.yt.settings.notif_desktop,
            );
        });
    });

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(170.0, 24.0), |ui| {
            ui.label(RichText::new("Your preferences").size(13.2).strong().color(Color32::from_gray(230)));
        });
        ui.vertical(|ui| {
            let s = &mut app.yt.settings;
            dirty |= toggle_setting_row(ui, "Subscriptions", "Notify me about activity from the channels I'm subscribed to", &mut s.notif_subscriptions);
            dirty |= toggle_setting_row(ui, "Recommended videos", "Notify me of videos I might like based on what I watch", &mut s.notif_recommended);
            dirty |= toggle_setting_row(ui, "Activity on my channel", "Notify me about comments and other activity on my channel or videos", &mut s.notif_channel_activity);
            dirty |= toggle_setting_row(ui, "Activity on my comments", "Notify me about replies, likes, and other activity on my comments", &mut s.notif_comment_activity);
            dirty |= toggle_setting_row(ui, "Mentions", "Notify me when others mention my channel", &mut s.notif_mentions);
            dirty |= toggle_setting_row(ui, "Others reusing my content", "Notify me when others share, remix, or respond to my content on their channels", &mut s.notif_reusing);
            dirty |= toggle_setting_row(ui, "Promotional content and offerings", "Notify me of promotional content and offerings, like members-only perks", &mut s.notif_promotional);
        });
    });

    yt_divider(ui);
    ui.label(RichText::new("Email notifications").size(16.0).strong().color(Color32::WHITE));
    ui.add_space(12.0);
    let s = &mut app.yt.settings;
    dirty |= toggle_setting_row(ui, "Get all emails", "You may still receive emails regarding your account, required service announcements, and legal notices", &mut s.email_all);
    dirty |= toggle_setting_row(ui, "General product updates", "Announcements and recommendations", &mut s.email_product_updates);
    dirty |= toggle_setting_row(ui, "YouTube Premium", "Announcements, updates, and recommendations from YouTube Premium", &mut s.email_premium);
    dirty |= toggle_setting_row(ui, "Creator updates and announcements", "Product announcements, creator events, and personalized tips", &mut s.email_creator_updates);
    dirty |= toggle_setting_row(ui, "Brand partnerships", "Sponsorship offers from brands", &mut s.email_brand_partnerships);
    dirty |= toggle_setting_row(ui, "Video linking requests from brands", "Notifications when brands ask to feature your videos in ads", &mut s.email_brand_linking);
    dirty |= toggle_setting_row(ui, "Product updates for YouTube and YouTube Kids", "Opt in to emails with recommended content and tips for families", &mut s.email_family);

    dirty
}

fn show_playback_tab(app: &mut App, ui: &mut Ui) -> bool {
    let mut dirty = false;
    ui.label(RichText::new("Playback and performance").size(14.5).strong().color(Color32::from_gray(235)));
    ui.add_space(14.0);
    ui.label(RichText::new("Control your video viewing experience").size(22.0).strong().color(Color32::WHITE));
    yt_divider(ui);

    ui.label(RichText::new("Playback").size(16.0).strong().color(Color32::WHITE));
    ui.add_space(4.0);
    ui.label(RichText::new("Playback settings apply to this app").size(12.5).color(Color32::from_gray(160)));
    ui.add_space(16.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(170.0, 24.0), |ui| {
            ui.label(RichText::new("Info cards").size(13.2).strong().color(Color32::from_gray(230)));
        });
        if ui.checkbox(&mut app.yt.settings.info_cards, RichText::new("Show in-video info cards").size(13.5).color(Color32::from_gray(232))).changed() {
            dirty = true;
        }
    });
    ui.add_space(14.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(170.0, 24.0), |ui| {
            ui.label(RichText::new("Browsing").size(13.2).strong().color(Color32::from_gray(230)));
        });
        ui.vertical(|ui| {
            dirty |= toggle_setting_row(
                ui,
                "Video previews",
                "Video previews will play when you hover over thumbnails",
                &mut app.yt.settings.video_previews,
            );
            if !app.yt.settings.video_previews {
                app.yt.stop_hover();
            }
        });
    });

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(170.0, 24.0), |ui| {
            ui.label(RichText::new("Player defaults").size(13.2).strong().color(Color32::from_gray(230)));
        });
        ui.vertical(|ui| {
            let mut auto = app.yt.autoplay;
            if toggle_setting_row(ui, "Autoplay next video", "Automatically play the next recommended video when one finishes", &mut auto) {
                app.yt.autoplay = auto;
            }
            let mut stable = app.yt.stable_volume;
            if toggle_setting_row(ui, "Stable Volume", "Balances audio volume across quiet and loud parts of videos", &mut stable) {
                app.yt.stable_volume = stable;
                if let Some(p) = &app.yt.player {
                    let _ = p.set_stable_volume(stable);
                }
            }
            let mut amb = app.yt.ambient_mode;
            if toggle_setting_row(ui, "Ambient mode", "Adds a subtle cinematic glow around the video player", &mut amb) {
                app.yt.ambient_mode = amb;
            }
            dirty |= toggle_setting_row(
                ui,
                "SponsorBlock auto-skip",
                "Automatically skip sponsored segments in videos",
                &mut app.yt.settings.sponsorblock,
            );
            dirty |= toggle_setting_row(
                ui,
                "DeArrow clean titles",
                "Replace clickbait video titles with community-sourced accurate titles on Watch",
                &mut app.yt.settings.dearrow,
            );
            dirty |= toggle_setting_row(
                ui,
                crate::tr!("yt-data-saver"),
                crate::tr!("yt-data-saver-note"),
                &mut app.yt.settings.data_saver,
            );
            if toggle_setting_row(
                ui,
                "Hardware video decoding",
                "Use GPU acceleration (VideoToolbox / D3D11VA / VA-API) to reduce CPU & battery usage",
                &mut app.yt.settings.hwdec,
            ) {
                dirty = true;
                if let Some(p) = &app.yt.player {
                    let _ = p.set_hwdec(app.yt.settings.hwdec);
                }
            }
        });
    });

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(170.0, 24.0), |ui| {
            ui.label(RichText::new("Preferred quality").size(13.2).strong().color(Color32::from_gray(230)));
        });
        ui.horizontal_wrapped(|ui| {
            let auto_sel = app.yt.auto_quality;
            let auto_btn = egui::Button::new(RichText::new("Auto").size(12.8).strong().color(if auto_sel { Color32::BLACK } else { Color32::WHITE }))
                .fill(if auto_sel { YT_BLUE } else { Color32::from_white_alpha(20) })
                .corner_radius(CornerRadius::same(14));
            if ui.add(auto_btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                app.yt.auto_quality = true;
            }
            for (h, lbl) in [(2160, "4K"), (1440, "1440p"), (1080, "1080p"), (720, "720p"), (480, "480p"), (360, "360p")] {
                let sel = !app.yt.auto_quality && app.yt.preferred_height == h;
                let btn = egui::Button::new(RichText::new(lbl).size(12.8).strong().color(if sel { Color32::BLACK } else { Color32::WHITE }))
                    .fill(if sel { YT_BLUE } else { Color32::from_white_alpha(20) })
                    .corner_radius(CornerRadius::same(14));
                if ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    app.yt.auto_quality = false;
                    app.yt.preferred_height = h;
                }
            }
        });
    });

    dirty
}

fn show_downloads_tab(app: &mut App, ui: &mut Ui) -> bool {
    let mut dirty = false;
    ui.label(RichText::new("Downloads").size(14.5).strong().color(Color32::from_gray(235)));
    ui.add_space(14.0);
    ui.label(RichText::new("Control your downloads settings").size(22.0).strong().color(Color32::WHITE));
    ui.add_space(4.0);
    let dir = downloads_dir();
    ui.label(RichText::new(format!("Downloads are saved to {}", dir.display())).size(12.5).color(Color32::from_gray(160)));
    yt_divider(ui);

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(170.0, 24.0), |ui| {
            ui.label(RichText::new("Download quality").size(13.2).strong().color(Color32::from_gray(230)));
        });
        ui.vertical(|ui| {
            for q in [DownloadQuality::Best, DownloadQuality::High, DownloadQuality::Standard, DownloadQuality::Low] {
                if yt_radio(ui, app.yt.settings.download_quality == q, q.label()) {
                    app.yt.settings.download_quality = q;
                    dirty = true;
                }
                ui.add_space(10.0);
            }
        });
    });

    ui.add_space(20.0);
    let file_count = std::fs::read_dir(&dir)
        .map(|rd| rd.filter_map(Result::ok).filter(|e| e.path().is_file()).count())
        .unwrap_or(0);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new("Delete all downloads").size(13.8).strong().color(Color32::from_gray(242)));
            ui.label(
                RichText::new(format!("Deleting downloads will free space on this device ({file_count} files saved)"))
                    .size(12.5)
                    .color(Color32::from_gray(160)),
            );
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let del = egui::Button::new(RichText::new("Delete all downloads").size(13.0).strong().color(YT_BLUE))
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::new(1.0, Color32::from_white_alpha(40)))
                .corner_radius(CornerRadius::same(18))
                .min_size(vec2(150.0, 36.0));
            if ui.add(del).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                let mut removed = 0usize;
                if let Ok(rd) = std::fs::read_dir(&dir) {
                    for e in rd.flatten() {
                        if e.path().is_file() && std::fs::remove_file(e.path()).is_ok() {
                            removed += 1;
                        }
                    }
                }
                app.yt.downloads.retain(|d| !d.done);
                app.yt.downloads_dirty = true;
                app.yt.saved_toast = Some(format!("Deleted {removed} downloaded file(s)"));
            }
        });
    });
    dirty
}

fn show_privacy_tab(app: &mut App, ui: &mut Ui) -> bool {
    let mut dirty = false;
    ui.label(RichText::new("Privacy").size(14.5).strong().color(Color32::from_gray(235)));
    ui.add_space(14.0);
    ui.label(RichText::new("Manage what you share on YouTube").size(22.0).strong().color(Color32::WHITE));
    ui.add_space(4.0);
    ui.label(RichText::new("Choose who can see your subscriptions and control local history").size(12.5).color(Color32::from_gray(160)));
    yt_divider(ui);

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(170.0, 24.0), |ui| {
            ui.label(RichText::new("Browsing privacy").size(13.2).strong().color(Color32::from_gray(230)));
        });
        ui.vertical(|ui| {
            let mut inc = app.yt.incognito;
            if toggle_setting_row(ui, "Incognito mode", "Pause watch and search history while browsing YouTube", &mut inc) {
                app.yt.incognito = inc;
                app.backend.set_yt_incognito(inc);
            }
            dirty |= toggle_setting_row(ui, crate::tr!("yt-share-activity"), crate::tr!("yt-share-activity-desc"), &mut app.yt.settings.share_activity);
            let mut enabled = app.yt.settings.usage_id.is_some();
            if toggle_setting_row(ui, crate::tr!("yt-share-usage"), crate::tr!("yt-share-usage-desc"), &mut enabled) {
                app.yt.settings.usage_id = enabled.then(|| uuid::Uuid::new_v4().to_string());
                dirty = true;
            }
        });
    });

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(170.0, 24.0), |ui| {
            ui.label(RichText::new("Subscriptions").size(13.2).strong().color(Color32::from_gray(230)));
        });
        ui.vertical(|ui| {
            dirty |= toggle_setting_row(
                ui,
                "Keep all my subscriptions private",
                "Your subscriptions won't be visible to others, unless you use features that make them public.",
                &mut app.yt.settings.private_subscriptions,
            );
        });
    });

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(170.0, 24.0), |ui| {
            ui.label(RichText::new("Mentions").size(13.2).strong().color(Color32::from_gray(230)));
        });
        ui.vertical(|ui| {
            dirty |= toggle_setting_row(
                ui,
                "Allow users to mention me",
                "Anyone can mention you in video titles, video descriptions, posts, and comments.",
                &mut app.yt.settings.allow_mentions,
            );
        });
    });

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(170.0, 24.0), |ui| {
            ui.label(RichText::new("Live Chat").size(13.2).strong().color(Color32::from_gray(230)));
        });
        ui.vertical(|ui| {
            dirty |= toggle_setting_row(
                ui,
                "Top fans leaderboard and levels",
                "Earn experience points (XP) to rank on top fans leaderboards and unlock levels emoji.",
                &mut app.yt.settings.live_chat_top_fans,
            );
            dirty |= toggle_setting_row(
                ui,
                "Super Chat and Super Stickers celebrations",
                "Super Chat and Super Stickers purchase milestones will be publicly announced in live chat.",
                &mut app.yt.settings.live_chat_superchat_celebrations,
            );
        });
    });

    yt_divider(ui);
    ui.horizontal(|ui| {
        if ui
            .add(
                egui::Button::new(RichText::new("Clear local resume history & Home cache").size(13.0).color(Color32::WHITE))
                    .fill(Color32::from_white_alpha(20))
                    .corner_radius(CornerRadius::same(16)),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            app.yt.clear_resume();
            let _ = std::fs::remove_file(crate::data_dir().join("yt-seen-home.json"));
            app.yt.saved_toast = Some("Cleared local YouTube cache".into());
        }
    });

    dirty
}

fn show_connected_apps_tab(ui: &mut Ui) {
    ui.label(RichText::new("Connected apps").size(14.5).strong().color(Color32::from_gray(235)));
    ui.add_space(14.0);
    ui.label(RichText::new("Expand your experience").size(22.0).strong().color(Color32::WHITE));
    ui.add_space(4.0);
    ui.label(RichText::new("Connect YouTube with other apps and watch more easily").size(12.5).color(Color32::from_gray(160)));
    yt_link(ui, "See all sites authorized to access your Google Account", "https://myaccount.google.com/permissions");
    yt_divider(ui);

    let apps = [
        ("Activision ID", "Connect accounts and watch approved events and videos for a chance to win in-game rewards"),
        ("Battle.net", "Connect accounts and watch approved events and videos for a chance to win in-game rewards"),
        ("Electronic Arts", "Connect accounts and watch approved events and videos for a chance to win in-game rewards"),
        ("Epic Games", "Connect accounts and watch approved events and videos for a chance to win in-game rewards"),
        ("ESPN", "Connect accounts to track your fantasy scores while watching NFL games and stream live sports"),
        ("Garena", "Connect accounts and watch approved events and videos for a chance to win in-game rewards"),
        ("Krafton", "Connect accounts and watch approved events and videos for a chance to win in-game rewards"),
        ("MLBB", "Connect accounts and watch approved events and videos for a chance to win in-game rewards"),
        ("NBA ID", "Connect accounts for an opportunity to earn off-platform rewards"),
        ("NFL ID", "Connect accounts for access to off platform content"),
        ("PUBG MOBILE", "Connect accounts and watch approved events and videos for a chance to win in-game rewards"),
        ("Riot Games", "Connect accounts and watch approved events and videos for a chance to win in-game rewards"),
        ("Ubisoft Account", "Connect accounts and watch approved events and videos for a chance to win in-game rewards"),
        ("Yahoo Fantasy", "Connect accounts for an opportunity to enjoy an improved Google experience with your Yahoo Fantasy sports data"),
    ];

    for (name, desc) in apps {
        ui.horizontal(|ui| {
            let (badge, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
            ui.painter().circle_filled(badge.center(), 19.0, Color32::from_white_alpha(18));
            let init: String = name.chars().take(2).collect();
            ui.painter().text(badge.center(), Align2::CENTER_CENTER, init.to_uppercase(), egui::FontId::proportional(12.5), Color32::WHITE);
            ui.add_space(12.0);
            let tw = (ui.available_width() - 108.0).max(160.0);
            ui.allocate_ui(vec2(tw, 42.0), |ui| {
                ui.set_min_width(tw);
                ui.set_max_width(tw);
                ui.vertical(|ui| {
                    ui.label(RichText::new(name).size(13.8).strong().color(Color32::from_gray(242)));
                    ui.add(egui::Label::new(RichText::new(desc).size(12.0).color(Color32::from_gray(155))).wrap());
                });
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let btn = egui::Button::new(RichText::new("Connect").size(12.8).strong().color(YT_BLUE))
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::new(1.0, Color32::from_white_alpha(38)))
                    .corner_radius(CornerRadius::same(16))
                    .min_size(vec2(84.0, 32.0));
                if ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab("https://www.youtube.com/account_sharing"));
                }
            });
        });
        ui.add_space(12.0);
    }
}

fn show_billing_tab(app: &mut App, ui: &mut Ui) -> bool {
    let mut dirty = false;
    ui.label(RichText::new("Billing and payments").size(14.5).strong().color(Color32::from_gray(235)));
    ui.add_space(14.0);
    ui.label(RichText::new("Choose how you make purchases on YouTube").size(22.0).strong().color(Color32::WHITE));
    yt_divider(ui);

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            let status = if app.yt.settings.quick_purchase {
                "Quick purchase is enabled."
            } else {
                "Quick purchase is disabled."
            };
            ui.label(RichText::new(status).size(13.8).strong().color(Color32::from_gray(242)));
            ui.label(
                RichText::new("You will be asked to verify your account for all YouTube purchases")
                    .size(12.5)
                    .color(Color32::from_gray(160)),
            );
            yt_link(ui, "Learn more about purchase verification", "https://support.google.com/youtube/answer/7519906");
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let lbl = if app.yt.settings.quick_purchase { "Disable" } else { "Enable" };
            let btn = egui::Button::new(RichText::new(lbl).size(13.0).strong().color(YT_BLUE))
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::new(1.0, Color32::from_white_alpha(38)))
                .corner_radius(CornerRadius::same(18))
                .min_size(vec2(88.0, 36.0));
            if ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                app.yt.settings.quick_purchase = !app.yt.settings.quick_purchase;
                dirty = true;
            }
        });
    });
    dirty
}

fn show_advanced_tab(app: &mut App, ui: &mut Ui) {
    ui.label(RichText::new("Advanced settings").size(14.5).strong().color(Color32::from_gray(235)));
    ui.add_space(14.0);
    ui.label(RichText::new("Set up YouTube exactly how you want it").size(22.0).strong().color(Color32::WHITE));
    yt_divider(ui);

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(170.0, 24.0), |ui| {
            ui.label(RichText::new("Keyboard shortcuts").size(13.2).strong().color(Color32::from_gray(230)));
        });
        ui.vertical(|ui| {
            ui.label(RichText::new("View all YouTube playback, navigation, and Shorts keyboard shortcuts (Shift+?)").size(12.5).color(Color32::from_gray(162)));
            ui.add_space(8.0);
            if ui
                .add(
                    egui::Button::new(RichText::new("View keyboard shortcuts").size(13.0).strong().color(YT_BLUE))
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::new(1.0, Color32::from_white_alpha(38)))
                        .corner_radius(CornerRadius::same(16)),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                app.yt.shortcuts_open = true;
            }
        });
    });
    ui.add_space(18.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(170.0, 24.0), |ui| {
            ui.label(RichText::new("App & Music settings").size(13.2).strong().color(Color32::from_gray(230)));
        });
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Configure appearance themes, audio device, proxy, and YouTube Music preferences")
                    .size(12.5)
                    .color(Color32::from_gray(162)),
            );
            ui.add_space(8.0);
            if ui
                .add(
                    egui::Button::new(RichText::new("Open App & Music Settings").size(13.0).strong().color(Color32::WHITE))
                        .fill(Color32::from_white_alpha(20))
                        .corner_radius(CornerRadius::same(16)),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                app.settings_open = true;
            }
        });
    });
    ui.add_space(18.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(170.0, 24.0), |ui| {
            ui.label(RichText::new("Diagnostics & updates").size(13.2).strong().color(Color32::from_gray(230)));
        });
        ui.vertical(|ui| {
            ui.label(
                RichText::new(format!(
                    "{} {}  •  {}/{}",
                    crate::tr!("app-display-name"),
                    env!("CARGO_PKG_VERSION"),
                    std::env::consts::OS,
                    std::env::consts::ARCH
                ))
                .size(12.8)
                .color(Color32::from_gray(200)),
            );
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add(
                        egui::Button::new(RichText::new("Copy crash log").size(12.5).strong().color(Color32::WHITE))
                            .fill(Color32::from_white_alpha(20))
                            .corner_radius(CornerRadius::same(16)),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    let crash_path = crate::data_dir().join("crash.log");
                    match std::fs::read_to_string(&crash_path) {
                        Ok(text) if !text.trim().is_empty() => {
                            ui.ctx().copy_text(text);
                            app.yt.saved_toast = Some("Crash log copied to clipboard".into());
                        }
                        _ => {
                            app.yt.saved_toast = Some("No crash log recorded".into());
                        }
                    }
                }
                if ui
                    .add(
                        egui::Button::new(RichText::new("Open logs folder").size(12.5).strong().color(Color32::WHITE))
                            .fill(Color32::from_white_alpha(20))
                            .corner_radius(CornerRadius::same(16)),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    let dir = crate::data_dir();
                    let _ = std::fs::create_dir_all(&dir);
                    #[cfg(target_os = "macos")]
                    let _ = std::process::Command::new("open").arg(&dir).spawn();
                    #[cfg(target_os = "windows")]
                    let _ = std::process::Command::new("explorer").arg(&dir).spawn();
                    #[cfg(all(unix, not(target_os = "macos")))]
                    let _ = std::process::Command::new("xdg-open").arg(&dir).spawn();
                }
                if ui
                    .add(
                        egui::Button::new(RichText::new("Check for updates").size(12.5).strong().color(YT_BLUE))
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::new(1.0, Color32::from_white_alpha(38)))
                            .corner_radius(CornerRadius::same(16)),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(crate::update::RELEASES));
                }
            });
        });
    });
}
