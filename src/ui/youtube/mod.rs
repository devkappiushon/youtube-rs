//! Video-first YouTube UI: 16:9 Home / Subscriptions / History / Search grids,
//! Channel pages, Watch Page powered by `libmpv` (`crate::player::VideoPlayer`),
//! SponsorBlock auto-skip, chapters, quality/speed/caption controls, and corner mini-player.

#![allow(dead_code)]

use egui::{Align2, Color32, CornerRadius, Rect, RichText, Sense, Ui, Vec2, pos2, vec2};

use crate::backend::{Backend, Req, Resp};
use crate::innertube::PlaybackPlan;
use crate::player::{PlayerStatus, VideoPlayer};
use crate::sponsorblock::Segment;
use crate::yt::{ChannelData, FeedPage, HistoryPage, LiveChatMessage, NotificationItem, PlaylistDetail, PlaylistsPage, SubscribedChannel, VideoCard, WatchData, YtCommentsPage};

#[derive(Clone, PartialEq, Hash, Debug)]
pub enum YtPage {
    Home,
    Shorts,
    Subscriptions,
    History,
    Playlists,
    Playlist(String),
    WatchLater,
    LikedVideos,
    Downloads,
    Search(String),
    Watch(String),
    Channel(String),
    Settings,
}

#[derive(Clone, Debug)]
pub struct DownloadTask {
    pub video_id: String,
    pub title: String,
    pub downloaded: u64,
    pub total: Option<u64>,
    pub speed_bps: u64,
    pub stage: String,
    pub done: bool,
    pub error: Option<String>,
    pub path: Option<String>,
}

#[derive(Clone, Debug)]
pub struct SavedDownload {
    pub path: std::path::PathBuf,
    pub file_name: String,
    pub title: String,
    pub video_id: Option<String>,
    pub size: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SettingsMenu {
    #[default]
    Closed,
    Main,
    Subtitles,
    SleepTimer,
    Speed,
    Quality,
    AudioTrack,
}

#[derive(Clone, Debug)]
pub struct SaveDialogState {
    pub video_id: String,
    pub thumbnail: String,
    pub anchor: egui::Pos2,
    pub creating_new: bool,
    pub new_title: String,
    pub saved_playlists: std::collections::HashSet<String>,
}

pub struct YoutubeState {
    pub player: Option<VideoPlayer>,
    pub hover_player: Option<VideoPlayer>,
    pub hover_idle_since: Option<f64>,
    pub hover_video_id: Option<String>,
    pub hover_seen_this_frame: Option<String>,
    pub hover_since: f64,
    pub hover_requested_id: Option<String>,
    pub hover_loaded_id: Option<String>,
    pub hover_plan: Option<PlaybackPlan>,
    pub hover_muted: bool,
    pub hover_cc: bool,
    pub save_dialog: Option<SaveDialogState>,
    pub last_saved_thumb: Option<(String, String)>,
    pub rich_toast: Option<(String, String, f64)>,
    pub preferred_height: u32,
    pub auto_quality: bool,
    pub last_net_bps: u64,
    pub home: FeedPage,
    pub home_loaded: bool,
    pub shorts: FeedPage,
    pub shorts_idx: usize,
    pub shorts_comments_open: bool,
    recovery: recovery::Recovery,
    fallback_playing: bool,
    live: live::LiveClock,
    short_cache: short_cache::Cache,
    selection: Option<short_cache::Selection>,
    local_short: Option<short_cache::Media>,
    quality_change: short_cache::QualityChange,
    pub shorts_last_wheel: f64,
    pub os_pip: bool,
    pub pre_pip_window: Option<(Vec2, bool)>,
    pub osd: Option<(String, f64)>,
    pub volume_osd: Option<(u32, bool, f64)>,
    pub last_mouse_pos: Option<egui::Pos2>,
    pub last_mouse_move: f64,
    pub center_anim: Option<(bool, f64)>,
    pub seek_anim: Option<(i32, f64)>,
    pub live_chat_closed: bool,
    pub show_remaining: bool,
    pub stats_for_nerds: bool,
    pub shortcuts_open: bool,
    pub settings_menu: SettingsMenu,
    pub stable_volume: bool,
    pub ambient_mode: bool,
    pub sleep_timer_end: Option<f64>,
    pub sleep_timer_label: Option<String>,
    pub sleep_end_of_video: bool,
    pub volume_expanded: bool,
    pub subs: FeedPage,
    pub subs_loaded: bool,
    pub subscribed_channels: Vec<SubscribedChannel>,
    pub guide_requested: bool,
    pub subs_expanded: bool,
    pub history: HistoryPage,
    pub history_loaded: bool,
    pub history_query: String,
    pub history_filter: HistoryFilter,
    pub history_paused: bool,
    pub playlists: PlaylistsPage,
    pub playlist_detail: PlaylistDetail,
    pub playlist_filter: HistoryFilter,
    pub watch_later: PlaylistDetail,
    pub liked_videos: PlaylistDetail,
    pub search_query: String,
    pub search_filter: SearchFilter,
    pub search: FeedPage,
    pub notifications: Vec<NotificationItem>,
    pub notifications_open: bool,
    pub notifications_loading: bool,
    pub notifications_requested: bool,
    pub live_chat: Vec<LiveChatMessage>,
    pub live_chat_token: Option<String>,
    pub live_chat_last_poll: f64,
    pub channel: Option<ChannelData>,
    pub watch: Option<WatchData>,
    pub comments: YtCommentsPage,
    pub comments_loading: bool,
    pub up_next_loading: bool,
    pub comments_requested_for: Option<String>,
    pub comment_replies: std::collections::HashMap<String, YtCommentsPage>,
    pub open_replies: std::collections::HashSet<String>,
    pub loading_replies: std::collections::HashSet<String>,
    pub watch_scrolled_past: bool,
    pub scroll_to_top: bool,
    pub watch_drawer_open: bool,
    pub plan: Option<std::sync::Arc<PlaybackPlan>>,
    pub active_video_id: Option<String>,
    pub active_quality_idx: usize,
    pub active_audio_idx: usize,
    pub active_caption_idx: Option<usize>,
    pub dislikes: Option<u64>,
    pub dearrow_title: Option<(String, String)>,
    pub share_open: bool,
    pub share_target: Option<(String, bool)>,
    pub share_with_time: bool,
    pub queue: Vec<VideoCard>,
    pub queue_idx: usize,
    pub queue_title: Option<String>,
    pub queue_loop: bool,
    pub audio_only: bool,
    pub autoplay: bool,
    pub eof_handled: bool,
    pub refresh_resume_at: Option<(String, f64)>,
    pub pending_watch: Option<String>,
    pub pending_report_watch: Option<(String, f64)>,
    pub last_reported_pos: f64,
    pub incognito: bool,
    pub settings: crate::ui::yt_settings::YtSettings,
    pub settings_tab: crate::ui::yt_settings::YtSettingsTab,
    pub shorts_limit_modal: bool,
    pub shorts_limit_draft: u32,
    pub resume_order: std::collections::VecDeque<String>,
    pub watch_progress: std::collections::HashMap<String, (f64, f64)>,
    pub hidden_videos: std::collections::HashSet<String>,
    pub hidden_channels: std::collections::HashSet<String>,
    pub saved_toast: Option<String>,
    pub downloads: Vec<DownloadTask>,
    pub cached_downloads: Vec<SavedDownload>,
    pub downloads_dirty: bool,
    pub sponsor_segments: Vec<Segment>,
    pub last_skipped_end: f64,
    pub theater: bool,
    pub show_desc: bool,
    pub loading_feed: bool,
    pub last_continuation: Option<String>,
    pub loading_watch: bool,
    pub status: PlayerStatus,
    pub last_status_poll: Option<std::time::Instant>,
    pub error: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SearchFilter {
    #[default]
    All,
    Videos,
    Today,
    ThisWeek,
    Under4Min,
    Over20Min,
    Live,
    MostViewed,
}

impl SearchFilter {
    pub const ALL: [Self; 8] = [
        Self::All,
        Self::Videos,
        Self::Today,
        Self::ThisWeek,
        Self::Under4Min,
        Self::Over20Min,
        Self::Live,
        Self::MostViewed,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Videos => "Videos",
            Self::Today => "Today",
            Self::ThisWeek => "This week",
            Self::Under4Min => "Under 4 min",
            Self::Over20Min => "Over 20 min",
            Self::Live => "Live",
            Self::MostViewed => "Most viewed",
        }
    }

    pub fn params(self) -> Option<&'static str> {
        match self {
            Self::All => None,
            Self::Videos => Some("EgIQAQ%3D%3D"),
            Self::Today => Some("EgIIAg%3D%3D"),
            Self::ThisWeek => Some("EgIIAw%3D%3D"),
            Self::Under4Min => Some("EgIYAQ%3D%3D"),
            Self::Over20Min => Some("EgIYAg%3D%3D"),
            Self::Live => Some("EgJAAQ%3D%3D"),
            Self::MostViewed => Some("CAM%253D"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum HistoryFilter {
    #[default]
    All,
    Videos,
    Shorts,
}

impl Default for YoutubeState {
    fn default() -> Self {
        short_cache::cleanup();
        let settings = crate::ui::yt_settings::YtSettings::load();
        let player = match VideoPlayer::new() {
            Ok(p) => {
                let _ = p.set_hwdec(settings.hwdec);
                let _ = p.set_caption_style(settings.caption_scale as f64, settings.caption_bg_opacity);
                Some(p)
            }
            Err(e) => {
                log::error!("libmpv init failed: {e:#}");
                None
            }
        };
        Self {
            player,
            hover_player: None,
            hover_idle_since: None,
            hover_video_id: None,
            hover_seen_this_frame: None,
            hover_since: 0.0,
            hover_requested_id: None,
            hover_loaded_id: None,
            hover_plan: None,
            hover_muted: true,
            hover_cc: false,
            save_dialog: None,
            last_saved_thumb: None,
            rich_toast: None,
            preferred_height: 1080,
            auto_quality: true,
            last_net_bps: 0,
            home: FeedPage::default(),
            home_loaded: false,
            shorts: FeedPage::default(),
            shorts_idx: 0,
            shorts_comments_open: false,
            recovery: Default::default(),
            fallback_playing: false,
            live: Default::default(),
            short_cache: Default::default(),
            selection: None,
            local_short: None,
            quality_change: Default::default(),
            shorts_last_wheel: 0.0,
            os_pip: false,
            pre_pip_window: None,
            osd: None,
            volume_osd: None,
            last_mouse_pos: None,
            last_mouse_move: 0.0,
            center_anim: None,
            seek_anim: None,
            live_chat_closed: false,
            show_remaining: false,
            stats_for_nerds: false,
            shortcuts_open: false,
            settings_menu: SettingsMenu::Closed,
            stable_volume: false,
            ambient_mode: true,
            sleep_timer_end: None,
            sleep_timer_label: None,
            sleep_end_of_video: false,
            volume_expanded: false,
            subs: FeedPage::default(),
            subs_loaded: false,
            subscribed_channels: Vec::new(),
            guide_requested: false,
            subs_expanded: false,
            history: HistoryPage::default(),
            history_loaded: false,
            history_query: String::new(),
            history_filter: HistoryFilter::All,
            history_paused: false,
            playlists: PlaylistsPage::default(),
            playlist_detail: PlaylistDetail::default(),
            playlist_filter: HistoryFilter::All,
            watch_later: PlaylistDetail::default(),
            liked_videos: PlaylistDetail::default(),
            search_query: String::new(),
            search_filter: SearchFilter::All,
            search: FeedPage::default(),
            notifications: Vec::new(),
            notifications_open: false,
            notifications_loading: false,
            notifications_requested: false,
            live_chat: Vec::new(),
            live_chat_token: None,
            live_chat_last_poll: 0.0,
            channel: None,
            watch: None,
            comments: YtCommentsPage::default(),
            comments_loading: false,
            up_next_loading: false,
            comments_requested_for: None,
            comment_replies: std::collections::HashMap::new(),
            open_replies: std::collections::HashSet::new(),
            loading_replies: std::collections::HashSet::new(),
            watch_scrolled_past: false,
            scroll_to_top: false,
            watch_drawer_open: false,
            plan: None,
            active_video_id: None,
            active_quality_idx: 0,
            active_audio_idx: 0,
            active_caption_idx: None,
            dislikes: None,
            dearrow_title: None,
            share_open: false,
            share_target: None,
            share_with_time: false,
            queue: Vec::new(),
            queue_idx: 0,
            queue_title: None,
            queue_loop: false,
            audio_only: false,
            autoplay: false,
            eof_handled: false,
            refresh_resume_at: None,
            pending_watch: None,
            pending_report_watch: None,
            last_reported_pos: -100.0,
            incognito: false,
            settings,
            settings_tab: crate::ui::yt_settings::YtSettingsTab::Account,
            shorts_limit_modal: false,
            shorts_limit_draft: 60,
            resume_order: Default::default(),
            watch_progress: std::collections::HashMap::new(),
            hidden_videos: std::collections::HashSet::new(),
            hidden_channels: std::collections::HashSet::new(),
            saved_toast: None,
            downloads: Vec::new(),
            cached_downloads: Vec::new(),
            downloads_dirty: true,
            sponsor_segments: Vec::new(),
            last_skipped_end: -1.0,
            theater: false,
            show_desc: false,
            loading_feed: false,
            last_continuation: None,
            loading_watch: false,
            status: PlayerStatus::default(),
            last_status_poll: None,
            error: None,
        }
    }
}

impl YoutubeState {
    /// Wire `egui::Context::request_repaint` so libmpv wakes the UI whenever a new frame arrives.
    pub fn bind_repaint(&self, ctx: egui::Context) {
        if let Some(p) = &self.player {
            p.set_repaint_callback(move || ctx.request_repaint());
        }
    }

    /// Refresh the currently playing Watch page: reloads Up Next, comments, metadata,
    /// and restarts the video stream from the exact current playback position (e.g. 3:00 -> 3:00).
    pub fn refresh_watch(&mut self, video_id: &str, backend: &Backend) {
        let already_offline = self.active_video_id.as_deref() == Some(video_id)
            && self.watch.as_ref().is_some_and(|w| w.channel_name == "Downloaded • Offline");
        if already_offline {
            return;
        }
        let resume_at = if self.active_video_id.as_deref() == Some(video_id) {
            self.status.position.max(0.0)
        } else {
            0.0
        };
        // Clear `plan` so `open_watch` does not early-return, then record the exact resume point.
        self.plan = None;
        self.open_watch(video_id, backend);
        self.refresh_resume_at = Some((video_id.to_owned(), resume_at));
    }

    /// Start watching `video_id`: fetches Watch metadata, full `PlaybackPlan`, and SponsorBlock segments.
    pub fn open_watch(&mut self, video_id: &str, backend: &Backend) {
        self.stop_hover();
        let already_offline = self.active_video_id.as_deref() == Some(video_id)
            && self.watch.as_ref().is_some_and(|w| w.channel_name == "Downloaded • Offline");
        if already_offline || (self.active_video_id.as_deref() == Some(video_id) && self.plan.is_some()) {
            return;
        }
        // Stop the previous video immediately and clear status so its playback position
        // never leaks into `watch_progress` for the newly opened video.
        if let Some(p) = &self.player {
            p.stop();
        }
        // Release the secondary hover preview libmpv instance immediately when opening a full video.
        self.hover_player = None;
        self.hover_idle_since = None;
        self.last_status_poll = None;
        let previous = std::mem::take(&mut self.status);
        if !self.settings.data_saver && self.short_cache.session_matches(backend.shorts_session())
            && let Some(watch) = self.watch.as_ref()
            && watch.video_id != video_id
            && self.shorts.videos.iter().any(|v| v.video_id == watch.video_id)
        {
            self.short_cache.remember(watch);
        }
        self.live = Default::default();
        self.recovery = Default::default();
        self.fallback_playing = false;
        self.refresh_resume_at = None;
        self.active_video_id = Some(video_id.to_owned());
        self.watch = None;
        self.comments = YtCommentsPage::default();
        self.comments_loading = false;
        self.up_next_loading = false;
        self.comments_requested_for = None;
        self.comment_replies.clear();
        self.open_replies.clear();
        self.loading_replies.clear();
        self.watch_scrolled_past = false;
        self.watch_drawer_open = false;
        self.plan = None;
        self.last_reported_pos = -100.0;
        self.pending_report_watch = None;
        self.active_audio_idx = 0;
        self.active_caption_idx = None;
        self.dislikes = None;
        self.dearrow_title = None;
        self.share_open = false;
        self.share_target = None;
        self.reset_overlay();
        self.eof_handled = false;
        self.live_chat.clear();
        self.live_chat_token = None;
        self.live_chat_last_poll = 0.0;
        self.live_chat_closed = false;
        self.seek_anim = None;
        self.sponsor_segments.clear();
        self.last_skipped_end = -1.0;
        self.loading_watch = true;
        self.error = None;
        self.local_short = None;
        self.quality_change = Default::default();
        self.select_short(video_id, backend, previous);
        backend.request(Req::YtDislikes(video_id.to_owned()));
        backend.request(Req::Segments { video_id: video_id.to_owned() });
        if self.settings.dearrow {
            backend.request(Req::YtDeArrow(video_id.to_owned()));
        }
    }

    pub fn reset_overlay(&mut self) {
        self.last_mouse_pos = None;
        self.settings_menu = SettingsMenu::Closed;
        self.volume_expanded = false;
        self.center_anim = None;
        self.seek_anim = None;
        self.watch_scrolled_past = false;
    }

    pub fn clear_resume(&mut self) {
        self.resume_order.clear();
        self.watch_progress.clear();
    }

    pub fn release_shorts(&mut self) {
        self.selection = None;
        self.short_cache.clear();
        self.local_short = None;
    }

    fn target_height(&self) -> u32 {
        if self.auto_quality { self.auto_target_height() } else { self.preferred_height }
    }

    /// Start playing a playlist queue (optionally shuffled).
    pub fn start_queue(&mut self, title: String, mut videos: Vec<VideoCard>, shuffle: bool) -> Option<String> {
        if videos.is_empty() {
            return None;
        }
        if shuffle {
            // Simple deterministic-free Fisher-Yates shuffle seeded from current time.
            let mut seed = crate::unix_ms() ^ 0x9E37_79B9_7F4A_7C15;
            for i in (1..videos.len()).rev() {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let j = (seed as usize) % (i + 1);
                videos.swap(i, j);
            }
        }
        let first_id = videos[0].video_id.clone();
        self.queue = videos;
        self.queue_idx = 0;
        self.queue_title = Some(title);
        Some(first_id)
    }

    /// Show a brief translucent YouTube-style OSD badge on the video (0.85s).
    pub fn show_osd(&mut self, msg: impl Into<String>, now: f64) {
        self.osd = Some((msg.into(), now + 0.85));
    }

    /// Start a video download respecting `settings.download_quality`, with duplicate guard.
    pub fn start_download(&mut self, video_id: String, title: String, backend: &Backend) {
        if self.downloads.iter().any(|d| d.video_id == video_id && !d.done) {
            self.saved_toast = Some("Already downloading this video".into());
            return;
        }
        let max_height = self.settings.download_quality.max_height();
        self.downloads.retain(|d| d.video_id != video_id);
        self.downloads.insert(
            0,
            DownloadTask {
                video_id: video_id.clone(),
                title: title.clone(),
                downloaded: 0,
                total: None,
                speed_bps: 0,
                stage: "Starting...".into(),
                done: false,
                error: None,
                path: None,
            },
        );
        self.saved_toast = Some("Downloading — check Downloads tab".into());
        backend.request(Req::YtDownload { video_id, title, max_height });
    }

    /// Play a downloaded local file directly inside the built-in `libmpv` Watch player.
    pub fn play_offline_file(&mut self, path: &std::path::Path, title: String, video_id: Option<String>) -> Option<String> {
        self.stop_hover();
        let path_str = path.to_string_lossy().into_owned();
        let vid_key = video_id.unwrap_or_else(|| format!("local:{path_str}"));
        if let Some(p) = &self.player {
            let _ = p.load(&path_str, None, None, 0.0);
        }
        self.active_video_id = Some(vid_key.clone());
        self.loading_watch = false;
        self.error = None;
        self.plan = None;
        self.watch = Some(WatchData {
            video_id: vid_key.clone(),
            title,
            channel_name: "Downloaded • Offline".into(),
            ..Default::default()
        });
        Some(vid_key)
    }

    /// Refresh cached list of saved offline videos on disk (avoids 60fps `read_dir` I/O).
    pub fn refresh_saved_downloads(&mut self) {
        let dl_dir = crate::yt::downloads_dir();
        let index = crate::yt::load_download_index(&dl_dir);
        let mut files: Vec<SavedDownload> = std::fs::read_dir(&dl_dir)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                if !p.is_file() {
                    return None;
                }
                let file_name = p.file_name()?.to_string_lossy().into_owned();
                if file_name == "downloads-index.json" || file_name.ends_with(".part") {
                    return None;
                }
                let size = e.metadata().ok().map(|m| m.len()).unwrap_or(0);
                let meta = index.get(&file_name);
                let fallback_title = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| file_name.clone());
                Some(SavedDownload {
                    path: p,
                    file_name,
                    title: meta.map(|m| m.title.clone()).unwrap_or(fallback_title),
                    video_id: meta.map(|m| m.video_id.clone()),
                    size,
                })
            })
            .collect();
        files.sort_by_key(|a| a.title.to_lowercase());
        self.cached_downloads = files;
        self.downloads_dirty = false;
    }

    /// Delete a downloaded video file from the device and update both session state and index.
    pub fn delete_downloaded_file(&mut self, path: &std::path::Path) {
        let _ = std::fs::remove_file(path);
        let dl_dir = crate::yt::downloads_dir();
        if let Some(fname) = path.file_name().and_then(|s| s.to_str()) {
            crate::yt::remove_download_meta(&dl_dir, fname);
        }
        let path_str = path.display().to_string();
        self.downloads.retain(|d| d.path.as_deref() != Some(path_str.as_str()));
        self.downloads_dirty = true;
        self.saved_toast = Some("Deleted video from device".into());
    }

    /// Open YouTube's floating `Save to...` playlist popover for a video.
    pub fn open_save_dialog(&mut self, video_id: String, thumbnail: String, anchor: egui::Pos2, backend: &Backend) {
        self.stop_hover();
        if self.playlists.playlists.is_empty() && !self.loading_feed {
            self.loading_feed = true;
            backend.request(Req::YtPlaylists(None));
        }
        self.save_dialog = Some(SaveDialogState {
            video_id,
            thumbnail,
            anchor,
            creating_new: false,
            new_title: String::new(),
            saved_playlists: std::collections::HashSet::new(),
        });
    }

    /// Stop any active inline hover-to-play preview immediately.
    pub fn stop_hover(&mut self) {
        if let Some(p) = &self.hover_player {
            p.stop();
        }
        self.hover_video_id = None;
        self.hover_seen_this_frame = None;
        self.hover_requested_id = None;
        self.hover_loaded_id = None;
        self.hover_plan = None;
        self.hover_cc = false;
    }

    /// Reconcile hover-to-play once per frame across all grids (Home split grids, Up Next, Search, etc.).
    pub fn finish_hover_frame(&mut self, ctx: &egui::Context, backend: &Backend) {
        let now = ctx.input(|i| i.time);
        let seen = self.hover_seen_this_frame.take();
        if seen != self.hover_video_id {
            self.stop_hover();
            self.hover_video_id = seen;
            self.hover_since = now;
            if self.hover_video_id.is_none() && self.hover_player.is_some() {
                self.hover_idle_since = Some(now);
            }
        } else if let Some(vid) = self.hover_video_id.clone() {
            self.hover_idle_since = None;
            if now - self.hover_since >= 0.55 {
                if self.hover_requested_id.as_deref() != Some(vid.as_str()) {
                    self.hover_requested_id = Some(vid.clone());
                    backend.request(Req::YtHoverPlan(vid));
                }
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
        } else if let Some(idle_since) = self.hover_idle_since
            && now - idle_since >= 20.0
        {
            // Free secondary libmpv instance + decoder buffers after 20s without hover previews.
            self.hover_player = None;
            self.hover_idle_since = None;
        }
        if self.hover_plan.as_ref().map(|p| p.video_id.as_str()) == self.hover_video_id.as_deref()
            && self.hover_video_id.is_some()
            && self.hover_loaded_id != self.hover_video_id
        {
            self.start_hover_plan(ctx);
        }
    }

    fn start_hover_plan(&mut self, ctx: &egui::Context) {
        let Some(plan) = self.hover_plan.clone() else { return };
        if self.hover_player.is_none() {
            match VideoPlayer::new_preview() {
                Ok(p) => {
                    let c = ctx.clone();
                    p.set_repaint_callback(move || c.request_repaint());
                    self.hover_player = Some(p);
                }
                Err(e) => {
                    log::warn!("hover libmpv init failed: {e:#}");
                    return;
                }
            }
        }
        self.hover_idle_since = None;
        let Some(player) = &self.hover_player else { return };
        let _ = player.set_muted(self.hover_muted);
        let res = if plan.is_live {
            if let Some(hls) = &plan.hls_manifest_url {
                player.load(hls, None, Some(plan.user_agent), 0.0)
            } else {
                Err(anyhow::anyhow!("no HLS manifest for hover live stream"))
            }
        } else if !plan.videos.is_empty() {
            // Pick lightweight 480p/360p stream for instant hover startup.
            let idx = plan.pick_quality_index(480);
            let vid = &plan.videos[idx];
            let aud = plan.best_audio.as_ref().map(|a| a.url.as_str());
            player.load(&vid.url, aud, Some(plan.user_agent), 0.0)
        } else if let Some(hls) = &plan.hls_manifest_url {
            player.load(hls, None, Some(plan.user_agent), 0.0)
        } else {
            Err(anyhow::anyhow!("no playable hover stream"))
        };
        if res.is_ok() {
            self.hover_loaded_id = Some(plan.video_id.clone());
            let _ = player.set_muted(self.hover_muted);
        }
    }

    /// Previous video ID in the playlist queue.
    pub fn prev_video_id(&mut self) -> Option<String> {
        if self.queue_idx > 0 && self.queue_idx < self.queue.len() {
            self.queue_idx -= 1;
            return Some(self.queue[self.queue_idx].video_id.clone());
        }
        None
    }

    /// Next video ID in the playlist queue, or Up Next if autoplay is enabled.
    pub fn next_video_id(&mut self) -> Option<String> {
        if self.queue_idx + 1 < self.queue.len() {
            self.queue_idx += 1;
            return Some(self.queue[self.queue_idx].video_id.clone());
        }
        if self.queue_loop && !self.queue.is_empty() {
            self.queue_idx = 0;
            return Some(self.queue[0].video_id.clone());
        }
        if self.autoplay
            && let Some(w) = &self.watch
            && let Some(first) = w.up_next.first()
        {
            return Some(first.video_id.clone());
        }
        None
    }

    /// Open a Channel page.
    pub fn open_channel(&mut self, channel_id: &str, backend: &Backend) {
        self.channel = None;
        self.loading_feed = true;
        backend.request(Req::YtChannel { id: channel_id.to_owned(), params: None, continuation: None });
    }

    /// Poll `libmpv` status (throttled to ~15 Hz to avoid per-frame FFI/mutex contention),
    /// run SponsorBlock auto-skip, and advance queue/autoplay on EOF.
    pub fn tick(&mut self, shorts: bool, backend: &Backend, ctx: &egui::Context) {
        if self.selection.is_some() {
            self.poll_short(backend);
            if self.selection.is_some() {
                ctx.request_repaint_after(std::time::Duration::from_millis(16));
            }
        }
        if (self.live.restart || self.live.recover) && self.plan.as_ref().is_some_and(|p| p.is_live)
            && let Some(player) = &self.player
        {
            let manual = self.live.restart;
            self.live.restart = false;
            self.live.recover = false;
            let status = player.status();
            if manual || !status.paused {
                if manual {
                    let _ = player.set_speed(1.0);
                }
                if let Some(target) = self.live.seek_target(player.seekable_end(status.position), status.position)
                    && player.seek_abs(target).is_ok() && player.set_paused(false).is_ok()
                {
                    self.live = Default::default();
                } else {
                    self.start_current_plan(0.0);
                }
                return;
            }
        }
        if !shorts {
            self.short_cache.clear();
        }
        let Some(player) = &self.player else { return };
        let now_inst = std::time::Instant::now();
        if self.status.active
            && self.last_status_poll.is_some_and(|t| now_inst.duration_since(t) < std::time::Duration::from_millis(65))
        {
            return;
        }
        self.last_status_poll = Some(now_inst);
        self.status = player.status();
        if let Some(plan) = self.plan.as_ref().filter(|plan| plan.is_live) {
            let end = self.live.needs_range(now_inst).then(|| player.seekable_end(self.status.position)).flatten();
            self.live.update(now_inst, &self.status, end, f64::from(plan.live_margin_secs), plan.live_dvr);
        }
        if !self.status.active {
            return;
        }
        if self.local_short.is_none() && self.status.cache_speed_bps > 0 {
            self.last_net_bps = if self.last_net_bps == 0 {
                self.status.cache_speed_bps
            } else {
                (self.last_net_bps * 3 + self.status.cache_speed_bps) / 4
            };
        }
        if !shorts && self.status.eof && !self.eof_handled && self.status.duration > 1.0 {
            self.eof_handled = true;
            if let Some(next_id) = self.next_video_id() {
                self.pending_watch = Some(next_id);
            }
            return;
        }
        if self.status.paused {
            return;
        }
        if self.auto_quality && !self.fallback_playing && self.local_short.is_none() && !self.loading_watch
            && let Some(plan) = &self.plan
            && !plan.is_live && !plan.videos.is_empty()
            && let Some(index) = self.quality_change.update(now_inst, &self.status, self.active_quality_idx, plan, self.auto_target_height())
        {
            self.active_quality_idx = index;
            let speed = self.status.speed;
            self.start_current_plan(self.status.position);
            if let Some(player) = &self.player {
                let _ = player.set_speed(speed);
                if let Some(track) = self.active_caption_idx.and_then(|i| self.plan.as_ref()?.captions.get(i)) {
                    let _ = player.add_subtitle(&track.url, &track.name, &track.lang_code);
                }
            }
            return;
        }
        // Only record watch progress & sync Watch History when the current video's own stream is loaded.
        if !self.loading_watch
            && self.plan.is_some()
            && !self.incognito
            && !self.history_paused
            && let Some(vid) = &self.active_video_id
            && self.status.duration > 10.0
            && self.status.position > 1.0
        {
            if !shorts && self.plan.as_ref().is_some_and(|p| !p.is_live) {
                if self.resume_order.front() != Some(vid) {
                    self.resume_order.retain(|id| id != vid);
                    self.resume_order.push_front(vid.clone());
                    if self.resume_order.len() > 250 && let Some(old) = self.resume_order.pop_back() {
                        self.watch_progress.remove(&old);
                    }
                }
                self.watch_progress.insert(vid.clone(), (self.status.position, self.status.duration));
            }
            if self.status.position >= 2.0 && (self.status.position - self.last_reported_pos).abs() >= 30.0 {
                self.last_reported_pos = self.status.position;
                self.pending_report_watch = Some((vid.clone(), self.status.position));
            }
        }
        let pos = self.status.position;
        if self.settings.sponsorblock {
            for seg in &self.sponsor_segments {
                if pos >= seg.start && pos < seg.end - 0.5 && (self.last_skipped_end - seg.end).abs() > 0.5 {
                    let _ = player.seek_abs(seg.end);
                    self.last_skipped_end = seg.end;
                    break;
                }
            }
        }
    }

    /// Apply a YouTube backend response; returns `true` if handled.
    pub fn on_resp(&mut self, resp: &Resp) -> bool {
        match resp {
            Resp::YtHome { page, append } => {
                self.loading_feed = false;
                self.home_loaded = true;
                if *append {
                    append_unique(&mut self.home, page);
                } else {
                    self.last_continuation = None;
                    self.home = page.clone();
                }
                true
            }
            Resp::YtShorts { page, append } => {
                self.loading_feed = false;
                if !append {
                    self.last_continuation = None;
                }
                shorts::merge_feed(&mut self.shorts, &mut self.shorts_idx, page);
                true
            }
            Resp::YtGuide(channels) => {
                self.subscribed_channels = channels.clone();
                true
            }
            Resp::YtWatchLater { page, append } => {
                self.loading_feed = false;
                if *append {
                    append_unique_detail(&mut self.watch_later, page);
                } else {
                    self.last_continuation = None;
                    self.watch_later = page.clone();
                }
                true
            }
            Resp::YtLikedVideos { page, append } => {
                self.loading_feed = false;
                if *append {
                    append_unique_detail(&mut self.liked_videos, page);
                } else {
                    self.last_continuation = None;
                    self.liked_videos = page.clone();
                }
                true
            }
            Resp::YtPlaylists { page, append } => {
                self.loading_feed = false;
                if *append {
                    for p in &page.playlists {
                        if !self.playlists.playlists.iter().any(|e| e.id == p.id) {
                            self.playlists.playlists.push(p.clone());
                        }
                    }
                    self.playlists.continuation = page.continuation.clone();
                } else {
                    self.last_continuation = None;
                    self.playlists = page.clone();
                }
                true
            }
            Resp::YtPlaylist { page, append } => {
                self.loading_feed = false;
                if *append {
                    append_unique_detail(&mut self.playlist_detail, page);
                } else {
                    self.last_continuation = None;
                    self.playlist_detail = page.clone();
                }
                true
            }
            Resp::YtSubscriptions { page, append } => {
                self.loading_feed = false;
                self.subs_loaded = true;
                if *append {
                    append_unique(&mut self.subs, page);
                } else {
                    self.last_continuation = None;
                    self.subs = page.clone();
                }
                true
            }
            Resp::YtHistory { page, append } => {
                self.loading_feed = false;
                self.history_loaded = true;
                if *append {
                    for sec in &page.sections {
                        if let Some(existing) = self.history.sections.iter_mut().find(|s| s.title == sec.title) {
                            for v in &sec.shorts {
                                if !existing.shorts.iter().any(|e| e.video_id == v.video_id) {
                                    existing.shorts.push(v.clone());
                                }
                            }
                            for v in &sec.videos {
                                if !existing.videos.iter().any(|e| e.video_id == v.video_id) {
                                    existing.videos.push(v.clone());
                                }
                            }
                        } else {
                            self.history.sections.push(sec.clone());
                        }
                    }
                    self.history.continuation = page.continuation.clone();
                } else {
                    self.last_continuation = None;
                    self.history = page.clone();
                }
                true
            }
            Resp::YtSearch { query, page, append } => {
                self.loading_feed = false;
                self.search_query = query.clone();
                if *append {
                    append_unique(&mut self.search, page);
                } else {
                    self.last_continuation = None;
                    self.search = page.clone();
                }
                true
            }
            Resp::YtWatch(data) => {
                if self.active_video_id.as_deref() == Some(data.video_id.as_str()) {
                    self.live_chat_token = data.live_chat_token.clone();
                    self.watch = Some((**data).clone());
                }
                true
            }
            Resp::YtComments { video_id, page, append } => {
                if self.active_video_id.as_deref() == Some(video_id.as_str()) {
                    self.comments_loading = false;
                    if *append {
                        self.comments.comments.extend(page.comments.iter().cloned());
                        self.comments.continuation = page.continuation.clone();
                    } else {
                        self.comments = page.clone();
                    }
                }
                true
            }
            Resp::YtUpNext { video_id, page } => {
                if self.active_video_id.as_deref() == Some(video_id.as_str()) {
                    self.up_next_loading = false;
                    if let Some(w) = &mut self.watch {
                        for v in &page.videos {
                            if v.video_id != *video_id && !w.up_next.iter().any(|e| e.video_id == v.video_id) {
                                w.up_next.push(v.clone());
                            }
                        }
                        w.up_next_continuation = page.continuation.clone();
                    }
                }
                true
            }
            Resp::YtCommentReplies { comment_id, page, append } => {
                self.loading_replies.remove(comment_id);
                let entry = self.comment_replies.entry(comment_id.clone()).or_default();
                if *append {
                    entry.comments.extend(page.comments.iter().cloned());
                    entry.continuation = page.continuation.clone();
                } else {
                    *entry = page.clone();
                }
                true
            }
            Resp::YtPlaybackFailed(id) => {
                if self.active_video_id.as_ref() == Some(id) && self.loading_watch {
                    self.loading_watch = false;
                    self.error = Some(crate::tr!("yt-playback-lookup-failed").into());
                }
                true
            }
            Resp::YtPlaybackPlan(plan) => {
                if self.active_video_id.as_deref() != Some(plan.video_id.as_str()) {
                    return true;
                }
                self.loading_watch = false;
                let target_h = if self.auto_quality { self.auto_target_height() } else { self.preferred_height };
                self.active_quality_idx = plan.pick_quality_index(target_h);
                let forced_resume = self
                    .refresh_resume_at
                    .take()
                    .filter(|(id, _)| id == &plan.video_id)
                    .map(|(_, s)| s);
                let resume_at = forced_resume.unwrap_or_else(|| {
                    if self.incognito {
                        0.0
                    } else {
                        self.watch_progress
                            .get(&plan.video_id)
                            .copied()
                            .filter(|(p, d)| *p > 5.0 && *p < *d - 10.0)
                            .map(|(p, _)| p)
                            .unwrap_or(0.0)
                    }
                });
                self.plan = Some(std::sync::Arc::new((**plan).clone()));
                self.start_current_plan(resume_at);
                self.restored_stream();
                true
            }
            Resp::YtHoverPlan { video_id, plan } => {
                if self.hover_video_id.as_deref() == Some(video_id.as_str()) {
                    self.hover_plan = Some((**plan).clone());
                }
                true
            }
            Resp::YtChannel { data, append } => {
                self.loading_feed = false;
                if *append {
                    if let Some(ch) = &mut self.channel {
                        ch.videos.extend(data.videos.iter().cloned());
                        ch.shorts.extend(data.shorts.iter().cloned());
                        ch.continuation = data.continuation.clone();
                    }
                } else {
                    self.channel = Some((**data).clone());
                }
                true
            }
            Resp::YtSubscribed { channel_id, on } => {
                if let Some(w) = &mut self.watch
                    && w.channel_id.as_deref() == Some(channel_id.as_str())
                {
                    w.subscribed = *on;
                }
                if let Some(ch) = &mut self.channel
                    && ch.id == *channel_id
                {
                    ch.subscribed = *on;
                }
                true
            }
            Resp::YtRated { video_id, like } => {
                if let Some(w) = &mut self.watch
                    && w.video_id == *video_id
                {
                    w.liked = *like == Some(true);
                    w.disliked = *like == Some(false);
                }
                self.saved_toast = Some(match like {
                    Some(true) => "Added to Liked videos".into(),
                    Some(false) => "Disliked video".into(),
                    None => "Removed rating".into(),
                });
                true
            }
            Resp::YtDislikes { video_id, dislikes } => {
                if self.active_video_id.as_deref() == Some(video_id.as_str()) {
                    self.dislikes = Some(*dislikes);
                }
                true
            }
            Resp::YtDeArrow { video_id, title } => {
                if self.active_video_id.as_deref() == Some(video_id.as_str()) {
                    self.dearrow_title = Some((video_id.clone(), title.clone()));
                }
                true
            }
            Resp::YtSavedToPlaylist { playlist_id, video_id } => {
                let name = if playlist_id == "WL" {
                    "Watch later".to_owned()
                } else {
                    self.playlists
                        .playlists
                        .iter()
                        .find(|p| p.id == *playlist_id || p.id.strip_prefix("VL") == Some(playlist_id.as_str()))
                        .map(|p| p.title.clone())
                        .unwrap_or_else(|| "playlist".to_owned())
                };
                let thumb = self
                    .last_saved_thumb
                    .as_ref()
                    .filter(|(vid, _)| vid == video_id)
                    .map(|(_, t)| t.clone())
                    .unwrap_or_else(|| format!("https://i.ytimg.com/vi/{video_id}/mqdefault.jpg"));
                // Negative expiry sentinel (-1.0) gets stamped with `now + 3.5` on the next UI frame.
                self.rich_toast = Some((thumb, format!("Saved to {name}"), -1.0));
                true
            }
            Resp::YtPlaylistCreated { playlist_id, title, video_id } => {
                let thumb = self
                    .last_saved_thumb
                    .as_ref()
                    .filter(|(vid, _)| vid == video_id)
                    .map(|(_, t)| t.clone())
                    .unwrap_or_else(|| format!("https://i.ytimg.com/vi/{video_id}/mqdefault.jpg"));
                self.playlists.playlists.insert(
                    0,
                    crate::yt::PlaylistCard {
                        id: playlist_id.clone(),
                        title: title.clone(),
                        subtitle: "Private".into(),
                        thumbnail: thumb.clone(),
                        count_text: "1 video".into(),
                    },
                );
                if let Some(dlg) = &mut self.save_dialog {
                    dlg.saved_playlists.insert(playlist_id.clone());
                    dlg.creating_new = false;
                    dlg.new_title.clear();
                }
                self.rich_toast = Some((thumb, format!("Saved to {title}"), -1.0));
                true
            }
            Resp::YtNotifications(items) => {
                self.notifications_loading = false;
                self.notifications = items.clone();
                true
            }
            Resp::YtDownloadProgress { video_id, title, downloaded, total, speed_bps, stage, done, error, path } => {
                if let Some(existing) = self.downloads.iter_mut().find(|d| d.video_id == *video_id) {
                    existing.downloaded = *downloaded;
                    if total.is_some() {
                        existing.total = *total;
                    }
                    existing.speed_bps = *speed_bps;
                    existing.stage = stage.clone();
                    existing.done = *done;
                    existing.error = error.clone();
                    if path.is_some() {
                        existing.path = path.clone();
                    }
                } else {
                    self.downloads.insert(
                        0,
                        DownloadTask {
                            video_id: video_id.clone(),
                            title: title.clone(),
                            downloaded: *downloaded,
                            total: *total,
                            speed_bps: *speed_bps,
                            stage: stage.clone(),
                            done: *done,
                            error: error.clone(),
                            path: path.clone(),
                        },
                    );
                }
                if *done {
                    self.downloads_dirty = true;
                }
                true
            }
            Resp::YtLiveChat(page) => {
                self.live_chat.extend(page.messages.iter().cloned());
                if self.live_chat.len() > 200 {
                    let drop_n = self.live_chat.len() - 200;
                    self.live_chat.drain(0..drop_n);
                }
                if page.continuation.is_some() {
                    self.live_chat_token = page.continuation.clone();
                }
                true
            }
            Resp::YtDownloaded { path } => {
                self.downloads_dirty = true;
                self.saved_toast = Some(format!("Downloaded: {path}"));
                true
            }
            Resp::Segments { video_id, segments } if self.active_video_id.as_deref() == Some(video_id.as_str()) => {
                self.sponsor_segments = segments.clone();
                false // Let existing handler run too if needed.
            }
            Resp::Error(_) | Resp::Offline => {
                self.loading_feed = false;
                self.notifications_loading = false;
                self.last_continuation = None;
                false
            }
            _ => false,
        }
    }

    /// Adaptive target resolution based on measured network throughput (`cache-speed` in bytes/sec).
    fn auto_target_height(&self) -> u32 {
        let bps = self.last_net_bps;
        let target = if bps == 0 {
            720
        } else if bps >= 3_500_000 {
            1440
        } else if bps >= 1_500_000 {
            1080
        } else if bps >= 600_000 {
            720
        } else if bps >= 250_000 {
            480
        } else {
            360
        };
        if self.settings.data_saver { target.min(480) } else { target }
    }

    fn start_current_plan(&mut self, start_secs: f64) {
        self.load_plan(start_secs, None);
    }

    fn load_plan(&mut self, start_secs: f64, fallback: Option<recovery::Fallback>) {
        self.live = Default::default();
        self.fallback_playing = fallback.is_some();
        if let Some(source) = fallback {
            log::warn!("Trying alternate video stream: {source:?}");
        }
        let Some(player) = &self.player else { return };
        let Some(plan) = &self.plan else { return };
        let res = if plan.is_live || fallback == Some(recovery::Fallback::Hls) {
            let hls_cap = if self.auto_quality {
                match self.auto_target_height() {
                    h if h >= 1080 => "max",
                    720 => "4500000",
                    480 => "1800000",
                    _ => "900000",
                }
            } else {
                match self.preferred_height {
                    h if h >= 1440 => "max",
                    1080 => "9000000",
                    720 => "4500000",
                    480 => "1800000",
                    _ => "900000",
                }
            };
            let _ = player.set_hls_bitrate(hls_cap);
            if let Some(hls) = &plan.hls_manifest_url {
                player.load(hls, None, Some(plan.user_agent), if plan.is_live { 0.0 } else { start_secs })
            } else {
                Err(anyhow::anyhow!("no HLS manifest for live stream"))
            }
        } else if let Some(video) = plan.combined.as_ref().filter(|_| fallback == Some(recovery::Fallback::Combined)) {
            player.load(&video.url, None, Some(plan.user_agent), start_secs)
        } else if let Some(vid) = match fallback {
            Some(recovery::Fallback::Codec(index)) => plan.alternate_videos.get(index),
            _ => plan.videos.get(self.active_quality_idx),
        } {
            log::info!("mpv: loading {} ({}) at {:.1}s", vid.label, vid.codec.label(), start_secs);
            let aud = plan
                .audios
                .get(self.active_audio_idx)
                .or(plan.best_audio.as_ref())
                .map(|a| a.url.as_str());
            let local = self.local_short.as_ref().and_then(|media| media.paths(self.active_quality_idx, self.active_audio_idx));
            if let Some((video, audio)) = local {
                player.load(&video, audio.as_deref(), None, start_secs)
            } else {
                self.local_short = None;
                player.load(&vid.url, aud, Some(plan.user_agent), start_secs)
            }
        } else if let Some(hls) = &plan.hls_manifest_url {
            player.load(hls, None, Some(plan.user_agent), start_secs)
        } else {
            Err(anyhow::anyhow!("no playable stream in plan"))
        };
        if let Err(e) = res {
            log::error!("libmpv load failed: {e:#}");
            self.error = Some(crate::tr!("yt-playback-open-failed").into());
        } else {
            self.error = None;
        }
    }
}

/// Actions emitted by YouTube views back to the main shell.
pub enum YtNav {
    None,
    Home,
    Watch(String),
    Short(Box<VideoCard>),
    Channel(String),
    Playlist(String),
    PlayQueue { title: String, videos: Vec<VideoCard>, shuffle: bool },
    ToggleFullscreen,
    MiniPlayer,
    Chip(Option<String>),
    LoadMore(String),
}

// ---------------------------------------------------------------------------- Page Renderers

mod downloads;
mod feed;
mod miniplayer;
mod modals;
mod shorts;
mod live;
mod short_cache;
mod recovery;
mod watch;

pub use downloads::show_downloads;
pub use feed::{show_channel, show_feed, show_history, show_playlist_detail, show_playlists, show_search};
pub use miniplayer::{show_mini_player, show_os_pip, toggle_os_pip};
pub use modals::{show_rich_toast, show_save_dialog, show_share_modal, show_shortcuts_modal};
pub use shorts::show_shorts_player;
pub use watch::{show_fullscreen, show_watch};

use shorts::circle_overlay_btn;

fn is_short_duration(d: &str) -> bool {
    let mut parts = d.split(':');
    matches!((parts.next(), parts.next(), parts.next()), (Some("0"), Some(_), None))
}

/// YouTube-style two-column Watch history page:
/// Left column: heading, All/Videos/Shorts chips, date-grouped sections with horizontal
/// 9:16 Shorts shelves and horizontal 16:9 video rows.
fn player_pill_btn(ui: &mut Ui, label: &str, active: bool, tooltip: &str) -> egui::Response {
    let btn = egui::Button::new(RichText::new(label).small().color(if active { Color32::BLACK } else { Color32::WHITE }))
        .fill(if active { Color32::WHITE } else { Color32::from_white_alpha(22) })
        .corner_radius(CornerRadius::same(16))
        .min_size(vec2(30.0, 28.0));
    ui.add(btn).on_hover_text(tooltip).on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn card_menu_item(ui: &mut Ui, glyph: char, label: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(215.0, 32.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(6), Color32::from_white_alpha(20));
    }
    crate::ui::widgets::icon_at(ui, pos2(rect.left() + 16.0, rect.center().y), glyph, 16.0, Color32::from_gray(230));
    ui.painter().text(
        pos2(rect.left() + 38.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(13.5),
        Color32::from_gray(235),
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn icon_btn(ui: &mut Ui, glyph: char, tooltip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(6), Color32::from_white_alpha(24));
    }
    crate::ui::widgets::icon_at(ui, rect.center(), glyph, 16.0, Color32::WHITE);
    resp.on_hover_text(tooltip).on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn paint_storyboard_preview(ui: &Ui, spec: &str, hover_sec: f64, duration: f64, anchor_bottom_center: egui::Pos2, time_label: &str) {
    let mut parts = spec.split('|');
    let Some(base) = parts.next() else { return };
    // Pick the highest-resolution storyboard level (usually the last one).
    let Some((level, level_str)) = parts.enumerate().filter(|(_, part)| !part.is_empty()).last() else { return };
    let fields: Vec<&str> = level_str.split('#').collect();
    if fields.len() < 8 {
        return;
    }
    let count: usize = fields[2].parse().unwrap_or(0);
    let cols: usize = fields[3].parse().unwrap_or(1).max(1);
    let rows: usize = fields[4].parse().unwrap_or(1).max(1);
    let interval_ms: f64 = fields[5].parse().unwrap_or(0.0);
    let name_tpl = fields[6];
    let sigh = fields[7];
    if count == 0 {
        return;
    }

    let frame_idx = if interval_ms > 0.0 {
        ((hover_sec * 1000.0) / interval_ms).floor() as usize
    } else {
        ((hover_sec / duration.max(1.0)) * count as f64).floor() as usize
    }
    .min(count.saturating_sub(1));

    let per_sheet = cols.saturating_mul(rows).max(1);
    let sheet = frame_idx / per_sheet;
    let in_sheet = frame_idx % per_sheet;
    let col = in_sheet % cols;
    let row = in_sheet / cols;

    let sheet_name = name_tpl.replace("$M", &sheet.to_string());
    let base_url = base.replace("$L", &level.to_string()).replace("$N", &sheet_name);
    let sep = if base_url.contains('?') { '&' } else { '?' };
    let url = format!("{base_url}{sep}sigh={sigh}");

    let box_size = vec2(160.0, 90.0);
    let rect = Rect::from_min_size(pos2(anchor_bottom_center.x - box_size.x * 0.5, anchor_bottom_center.y - box_size.y - 20.0), box_size);
    let cr = CornerRadius::same(8);
    ui.painter().rect_filled(rect, cr, Color32::from_rgb(16, 16, 16));
    ui.painter().rect_stroke(rect, cr, egui::Stroke::new(1.5, Color32::WHITE), egui::StrokeKind::Outside);

    track_storyboard_image(ui.ctx(), &url);
    if let Ok(egui::load::TexturePoll::Ready { texture }) = egui::Image::from_uri(&url).load_for_size(ui.ctx(), box_size * 4.0) {
        let uv = Rect::from_min_max(
            pos2(col as f32 / cols as f32, row as f32 / rows as f32),
            pos2((col + 1) as f32 / cols as f32, (row + 1) as f32 / rows as f32),
        );
        ui.painter().add(egui::epaint::RectShape::filled(rect, cr, Color32::WHITE).with_texture(texture.id, uv));
    }

    // Timestamp pill under the preview frame
    let tpos = pos2(anchor_bottom_center.x, rect.bottom() + 10.0);
    ui.painter().text(tpos, Align2::CENTER_CENTER, time_label, egui::FontId::proportional(11.5), Color32::WHITE);
}

/// Animated YouTube-style skeleton card grid (16:9 thumbnail + circular avatar + 2 text bars).
fn skeleton_grid(ui: &mut Ui, rows: usize) {
    let t = ui.input(|i| i.time);
    ui.ctx().request_repaint();
    let avail = (ui.available_width() - 12.0).max(200.0);
    let cols = ((avail / 290.0).floor() as usize).clamp(1, 5);
    let gap = 14.0;
    let card_w = ((avail - gap * (cols.saturating_sub(1) as f32)) / cols as f32).floor().max(190.0);
    let thumb_h = (card_w * 9.0 / 16.0).floor();

    for r in 0..rows {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for c in 0..cols {
                if c > 0 {
                    ui.add_space(gap);
                }
                let phase = (t * 2.6 + (r * cols + c) as f64 * 0.25).sin() as f32 * 0.5 + 0.5;
                let base = Color32::from_rgb(
                    (28.0 + phase * 14.0) as u8,
                    (31.0 + phase * 14.0) as u8,
                    (36.0 + phase * 14.0) as u8,
                );
                ui.allocate_ui(vec2(card_w, thumb_h + 64.0), |ui| {
                    ui.vertical(|ui| {
                        let (trect, _) = ui.allocate_exact_size(vec2(card_w, thumb_h), Sense::hover());
                        ui.painter().rect_filled(trect, CornerRadius::same(10), base);
                        ui.add_space(10.0);
                        ui.horizontal_top(|ui| {
                            let (av, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
                            ui.painter().circle_filled(av.center(), 17.0, base);
                            ui.add_space(10.0);
                            let bar_max = (card_w - 48.0).max(60.0);
                            ui.vertical(|ui| {
                                let (b1, _) = ui.allocate_exact_size(vec2(bar_max * 0.85, 13.0), Sense::hover());
                                ui.painter().rect_filled(b1, CornerRadius::same(4), base);
                                ui.add_space(8.0);
                                let (b2, _) = ui.allocate_exact_size(vec2(bar_max * 0.58, 11.0), Sense::hover());
                                ui.painter().rect_filled(b2, CornerRadius::same(4), base);
                            });
                        });
                    });
                });
            }
        });
        ui.add_space(14.0);
    }
}

/// Animated skeleton horizontal rows for History and Playlist detail initial loads.
fn skeleton_rows(ui: &mut Ui, count: usize, thumb_size: Vec2) {
    let t = ui.input(|i| i.time);
    ui.ctx().request_repaint();
    let row_w = ui.available_width();
    for idx in 0..count {
        let phase = (t * 2.6 + idx as f64 * 0.3).sin() as f32 * 0.5 + 0.5;
        let base = Color32::from_rgb(
            (28.0 + phase * 14.0) as u8,
            (31.0 + phase * 14.0) as u8,
            (36.0 + phase * 14.0) as u8,
        );
        ui.horizontal_top(|ui| {
            let (trect, _) = ui.allocate_exact_size(thumb_size, Sense::hover());
            ui.painter().rect_filled(trect, CornerRadius::same(8), base);
            ui.add_space(12.0);
            let bar_max = (row_w - thumb_size.x - 24.0).max(120.0);
            ui.vertical(|ui| {
                ui.add_space(4.0);
                let (b1, _) = ui.allocate_exact_size(vec2(bar_max * 0.72, 15.0), Sense::hover());
                ui.painter().rect_filled(b1, CornerRadius::same(4), base);
                ui.add_space(8.0);
                let (b2, _) = ui.allocate_exact_size(vec2(bar_max * 0.44, 12.0), Sense::hover());
                ui.painter().rect_filled(b2, CornerRadius::same(4), base);
            });
        });
        ui.add_space(12.0);
    }
}

/// Bounded frame-aware LRU cache of remote YouTube image URIs so `egui_extras` never leaks
/// RAM/VRAM during long infinite-scroll sessions AND never evicts currently-visible/loading images.
fn track_remote_image(ctx: &egui::Context, url: &str) {
    use std::collections::VecDeque;
    use std::sync::{Mutex, OnceLock};
    const MAX_IMAGES: usize = 240;
    if !url.starts_with("http") {
        return;
    }
    let frame = ctx.cumulative_pass_nr();
    static LRU: OnceLock<Mutex<VecDeque<(String, u64)>>> = OnceLock::new();
    let lock = LRU.get_or_init(|| Mutex::new(VecDeque::with_capacity(MAX_IMAGES + 16)));
    let Ok(mut q) = lock.lock() else { return };
    if let Some(pos) = q.iter().position(|(u, _)| u == url) {
        if let Some((u, _)) = q.remove(pos) {
            q.push_back((u, frame));
        }
        return;
    }
    q.push_back((url.to_owned(), frame));
    while q.len() > MAX_IMAGES {
        // Never evict an image that was rendered in the current or recent frames.
        if q.front().is_some_and(|(_, f)| *f + 4 >= frame) {
            break;
        }
        if let Some((oldest, _)) = q.pop_front() {
            ctx.forget_image(&oldest);
        }
    }
}

/// Separate tiny LRU for large storyboard sprite sheets (4–8 MB each decoded) so seekbar
/// scrubbing across many videos never accumulates VRAM/RAM.
fn track_storyboard_image(ctx: &egui::Context, url: &str) {
    use std::collections::VecDeque;
    use std::sync::{Mutex, OnceLock};
    const MAX_SHEETS: usize = 4;
    if !url.starts_with("http") {
        return;
    }
    static LRU: OnceLock<Mutex<VecDeque<String>>> = OnceLock::new();
    let lock = LRU.get_or_init(|| Mutex::new(VecDeque::with_capacity(MAX_SHEETS + 2)));
    let Ok(mut q) = lock.lock() else { return };
    if let Some(pos) = q.iter().position(|u| u == url) {
        if pos + 1 != q.len()
            && let Some(u) = q.remove(pos)
        {
            q.push_back(u);
        }
        return;
    }
    q.push_back(url.to_owned());
    while q.len() > MAX_SHEETS {
        if let Some(oldest) = q.pop_front() {
            ctx.forget_image(&oldest);
        }
    }
}

/// Paint a comment GIF/WebP/image attachment with crisp aspect-ratio scaling and
/// smooth multi-frame animation for animated WebP responses.
fn paint_comment_media(ui: &Ui, url: &str, rect: Rect, radius: f32) {
    use std::collections::{HashMap, VecDeque};
    use std::sync::{Mutex, OnceLock};
    use std::time::Duration;

    struct AnimFrame {
        img: egui::ColorImage,
        delay_ms: u32,
        tex: Option<egui::TextureHandle>,
    }
    enum Entry {
        Loading,
        Failed,
        Frames(Vec<AnimFrame>),
    }
    struct Cache {
        map: HashMap<String, Entry>,
        order: VecDeque<String>,
    }

    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(Cache { map: HashMap::new(), order: VecDeque::new() }));

    let cr = CornerRadius::same(radius.round() as u8);
    ui.painter().rect_filled(rect, cr, Color32::from_gray(24));
    if url.is_empty() {
        return;
    }

    let need_fetch = {
        let Ok(mut c) = cache.lock() else { return };
        if !c.map.contains_key(url) {
            c.map.insert(url.to_owned(), Entry::Loading);
            c.order.push_back(url.to_owned());
            while c.order.len() > 14 {
                if let Some(old) = c.order.pop_front() {
                    c.map.remove(&old);
                }
            }
            true
        } else {
            false
        }
    };

    if need_fetch {
        let url_owned = url.to_owned();
        let ctx = ui.ctx().clone();
        std::thread::spawn(move || {
            let decode_frames = |bytes: &[u8]| -> Option<Vec<AnimFrame>> {
                use image::AnimationDecoder;
                // 1. Try animated WebP first (YouTube comment GIFs/memes are served as animated WebP)
                if let Ok(dec) = image::codecs::webp::WebPDecoder::new(std::io::Cursor::new(bytes))
                    && dec.has_animation()
                    && let Ok(frames) = dec.into_frames().collect_frames()
                    && !frames.is_empty()
                {
                    let mut out = Vec::with_capacity(frames.len().min(60));
                    for f in frames.into_iter().take(60) {
                        let (num, den) = f.delay().numer_denom_ms();
                        let delay_ms = (num / den.max(1)).clamp(30, 500);
                        let rgba = f.into_buffer();
                        let (w, h) = rgba.dimensions();
                        let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
                        out.push(AnimFrame { img, delay_ms, tex: None });
                    }
                    if !out.is_empty() {
                        return Some(out);
                    }
                }
                // 2. Fallback: crisp static image (WebP / PNG / JPEG)
                let dyn_img = image::load_from_memory(bytes).ok()?;
                let rgba = dyn_img.to_rgba8();
                let (w, h) = rgba.dimensions();
                let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
                Some(vec![AnimFrame { img, delay_ms: 1000, tex: None }])
            };

            let fetched = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .ok()
                .and_then(|rt| {
                    rt.block_on(async {
                        let cli = reqwest::Client::builder().timeout(Duration::from_secs(12)).build().ok()?;
                        let resp = cli
                            .get(&url_owned)
                            .header("Accept", "image/webp,image/png,image/jpeg,*/*")
                            .header("User-Agent", crate::innertube::UA)
                            .send()
                            .await
                            .ok()?;
                        let bytes = resp.bytes().await.ok()?;
                        decode_frames(&bytes)
                    })
                });

            if let Ok(mut c) = cache.lock() {
                if let Some(frames) = fetched {
                    c.map.insert(url_owned, Entry::Frames(frames));
                } else {
                    c.map.insert(url_owned, Entry::Failed);
                }
            }
            ctx.request_repaint();
        });
        return;
    }

    let now_ms = (ui.input(|i| i.time) * 1000.0) as u64;
    let mut painted = false;
    if let Ok(mut c) = cache.lock()
        && let Some(Entry::Frames(frames)) = c.map.get_mut(url)
        && !frames.is_empty()
    {
        let idx = if frames.len() == 1 {
            0
        } else {
            let total_ms: u64 = frames.iter().map(|f| f.delay_ms as u64).sum::<u64>().max(100);
            let mut rem = now_ms % total_ms;
            let mut chosen = 0;
            for (i, f) in frames.iter().enumerate() {
                if rem < f.delay_ms as u64 {
                    chosen = i;
                    break;
                }
                rem -= f.delay_ms as u64;
            }
            chosen
        };
        let is_anim = frames.len() > 1;
        let frame = &mut frames[idx];
        let delay_ms = frame.delay_ms as u64;
        let tex = frame.tex.get_or_insert_with(|| {
            ui.ctx().load_texture(format!("yt-att:{url}:{idx}"), frame.img.clone(), egui::TextureOptions::LINEAR)
        });
        let tex_sz = tex.size_vec2();
        let tex_ar = (tex_sz.x / tex_sz.y.max(1.0)).max(0.01);
        let dst_ar = (rect.width() / rect.height().max(1.0)).max(0.01);
        let uv = if tex_ar > dst_ar {
            let keep = dst_ar / tex_ar;
            let pad = (1.0 - keep) * 0.5;
            Rect::from_min_max(pos2(pad, 0.0), pos2(1.0 - pad, 1.0))
        } else {
            let keep = tex_ar / dst_ar;
            let pad = (1.0 - keep) * 0.5;
            Rect::from_min_max(pos2(0.0, pad), pos2(1.0, 1.0 - pad))
        };
        ui.painter().add(egui::epaint::RectShape::filled(rect, cr, Color32::WHITE).with_texture(tex.id(), uv));
        if is_anim {
            ui.ctx().request_repaint_after(Duration::from_millis(delay_ms));
        }
        painted = true;
    }

    if !painted {
        // Fallback to egui's built-in loader if still failed/unsupported format
        if let Ok(c) = cache.lock()
            && matches!(c.map.get(url), Some(Entry::Failed))
        {
            drop(c);
            paint_cover_image(ui, url, rect, radius);
        }
    }
}

/// Paint a remote image with CSS `object-fit: cover` (center-cropped, never stretched).
/// Fixes 16:9 YouTube thumbnails rendered inside 9:16 Shorts cards or cover slots.
fn paint_cover_image(ui: &Ui, url: &str, rect: Rect, radius: f32) {
    let cr = CornerRadius::same(radius.round() as u8);
    ui.painter().rect_filled(rect, cr, Color32::from_gray(24));
    if url.is_empty() {
        return;
    }
    track_remote_image(ui.ctx(), url);
    let poll = egui::Image::from_uri(url).load_for_size(ui.ctx(), rect.size());
    let ready = match poll {
        Ok(egui::load::TexturePoll::Ready { texture }) => Some(texture),
        Err(_) if url.ends_with("/hq720.jpg") => {
            let fb = url.replace("/hq720.jpg", "/hqdefault.jpg");
            track_remote_image(ui.ctx(), &fb);
            egui::Image::from_uri(fb)
                .load_for_size(ui.ctx(), rect.size())
                .ok()
                .and_then(|p| match p {
                    egui::load::TexturePoll::Ready { texture } => Some(texture),
                    egui::load::TexturePoll::Pending { .. } => None,
                })
        }
        _ => None,
    };
    if let Some(texture) = ready {
        let tex_ar = (texture.size.x / texture.size.y.max(1.0)).max(0.01);
        let dst_ar = (rect.width() / rect.height().max(1.0)).max(0.01);
        let uv = if tex_ar > dst_ar {
            // Source is wider than destination (e.g. 16:9 thumbnail in 9:16 Short card): crop left/right.
            let frac = (dst_ar / tex_ar).clamp(0.0, 1.0);
            let pad = (1.0 - frac) * 0.5;
            Rect::from_min_max(pos2(pad, 0.0), pos2(1.0 - pad, 1.0))
        } else {
            // Source is taller than destination: crop top/bottom.
            let frac = (tex_ar / dst_ar).clamp(0.0, 1.0);
            let pad = (1.0 - frac) * 0.5;
            Rect::from_min_max(pos2(0.0, pad), pos2(1.0, 1.0 - pad))
        };
        ui.painter().add(egui::epaint::RectShape::filled(rect, cr, Color32::WHITE).with_texture(texture.id, uv));
    }
}

fn append_unique_detail(dst: &mut PlaylistDetail, src: &PlaylistDetail) {
    for v in &src.videos {
        if !dst.videos.iter().any(|existing| existing.video_id == v.video_id) {
            dst.videos.push(v.clone());
        }
    }
    dst.continuation = src.continuation.clone();
}

fn append_unique(dst: &mut FeedPage, src: &FeedPage) {
    for v in &src.videos {
        if !dst.videos.iter().any(|existing| existing.video_id == v.video_id) {
            dst.videos.push(v.clone());
        }
    }
    for s in &src.shorts {
        if !dst.shorts.iter().any(|existing| existing.video_id == s.video_id) {
            dst.shorts.push(s.clone());
        }
    }
    dst.continuation = src.continuation.clone();
}

fn fmt_compact(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

fn fmt_secs(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    let h = s / 3600;
    let m = (s % 3600) / 60;
    let r = s % 60;
    if h > 0 {
        format!("{h}:{m:02}:{r:02}")
    } else {
        format!("{m}:{r:02}")
    }
}

fn paint_yt_mute_icon(painter: &egui::Painter, c: egui::Pos2, muted: bool) {
    let draw = |offset: Vec2, color: Color32| {
        let p = c + offset;
        // Softly rounded speaker body + flared cone
        let box_rect = Rect::from_min_max(pos2(p.x - 9.0, p.y - 3.6), pos2(p.x - 4.4, p.y + 3.6));
        painter.rect_filled(box_rect, CornerRadius::same(2), color);
        painter.add(egui::Shape::convex_polygon(
            vec![
                pos2(p.x - 5.2, p.y - 3.6),
                pos2(p.x + 0.4, p.y - 7.8),
                pos2(p.x + 0.4, p.y + 7.8),
                pos2(p.x - 5.2, p.y + 3.6),
            ],
            color,
            egui::Stroke::NONE,
        ));
        if muted {
            let s = egui::Stroke::new(2.0, color);
            let x0 = p.x + 3.6;
            let x1 = p.x + 8.8;
            painter.line_segment([pos2(x0, p.y - 2.6), pos2(x1, p.y + 2.6)], s);
            painter.line_segment([pos2(x1, p.y - 2.6), pos2(x0, p.y + 2.6)], s);
        } else {
            let s = egui::Stroke::new(1.7, color);
            for (r, span) in [(3.8_f32, 0.72_f32), (6.8_f32, 0.88_f32)] {
                let mut pts = Vec::with_capacity(8);
                for i in 0..=7 {
                    let a = -span + (i as f32 / 7.0) * (2.0 * span);
                    pts.push(pos2(p.x + 1.5 + a.cos() * r, p.y + a.sin() * r));
                }
                painter.add(egui::Shape::line(pts, s));
            }
        }
    };
    draw(vec2(0.0, 1.0), Color32::from_black_alpha(140));
    draw(Vec2::ZERO, Color32::WHITE);
}

/// Draw YouTube's smooth rounded `CC` badge (pill-curved corners, outlined when off, solid white when active).
fn paint_yt_cc_icon(painter: &egui::Painter, c: egui::Pos2, active: bool) {
    let rect = Rect::from_center_size(c, vec2(22.0, 16.0));
    let cr = CornerRadius::same(6);
    if active {
        painter.rect_filled(rect, cr, Color32::WHITE);
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "CC",
            egui::FontId::proportional(10.0),
            Color32::from_rgb(16, 16, 16),
        );
        painter.line_segment(
            [pos2(rect.left() + 4.0, rect.bottom() + 2.5), pos2(rect.right() - 4.0, rect.bottom() + 2.5)],
            egui::Stroke::new(2.0, Color32::from_rgb(255, 30, 30)),
        );
    } else {
        painter.rect_stroke(rect, cr, egui::Stroke::new(1.7, Color32::WHITE), egui::StrokeKind::Inside);
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "CC",
            egui::FontId::proportional(10.0),
            Color32::WHITE,
        );
    }
}

/// Render an embedded official YouTube icon PNG tinted to `color` centered at `center`.
fn yt_icon(ui: &Ui, center: egui::Pos2, size: f32, uri: &'static str, bytes: &'static [u8], color: Color32) {
    let rect = Rect::from_center_size(center, Vec2::splat(size));
    egui::Image::from_bytes(uri, bytes).tint(color).paint_at(ui, rect);
}

/// Paint YouTube's centered red rounded-rectangle play logo shown before the video loader starts.
fn paint_yt_splash_logo(painter: &egui::Painter, center: egui::Pos2) {
    let r = Rect::from_center_size(center, vec2(68.0, 48.0));
    painter.rect_filled(r, CornerRadius::same(13), Color32::from_rgb(255, 0, 51));
    painter.add(egui::Shape::convex_polygon(
        vec![
            pos2(center.x - 8.0, center.y - 11.0),
            pos2(center.x - 8.0, center.y + 11.0),
            pos2(center.x + 12.0, center.y),
        ],
        Color32::WHITE,
        egui::Stroke::NONE,
    ));
}

/// Draw YouTube's crisp white wide-rectangle Theater mode icon with subtle inward/outward arrows.
fn paint_yt_theater_icon(painter: &egui::Painter, c: egui::Pos2, theater: bool) {
    let rect = Rect::from_center_size(c, vec2(21.0, 15.0));
    let stroke = egui::Stroke::new(1.7, Color32::WHITE);
    painter.rect_stroke(rect, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
    let arr = if theater { "><" } else { "<>" };
    painter.text(c, Align2::CENTER_CENTER, arr, egui::FontId::proportional(9.5), Color32::WHITE);
}

/// Draw YouTube's crisp white Miniplayer / Picture-in-Picture icon (rounded frame with filled bottom-right inset).
fn paint_yt_miniplayer_icon(painter: &egui::Painter, c: egui::Pos2) {
    let outer = Rect::from_center_size(c, vec2(20.0, 15.0));
    painter.rect_stroke(outer, CornerRadius::same(2), egui::Stroke::new(1.7, Color32::WHITE), egui::StrokeKind::Inside);
    let inset = Rect::from_min_max(pos2(outer.center().x, outer.center().y - 0.5), pos2(outer.right() - 2.5, outer.bottom() - 2.5));
    painter.rect_filled(inset, CornerRadius::same(1), Color32::WHITE);
}


fn paint_bookmark_icon(painter: &egui::Painter, center: egui::Pos2, filled: bool) {
    let w = 6.0;
    let h = 8.0;
    let pts = vec![
        pos2(center.x - w, center.y - h),
        pos2(center.x + w, center.y - h),
        pos2(center.x + w, center.y + h),
        pos2(center.x, center.y + h - 4.2),
        pos2(center.x - w, center.y + h),
    ];
    if filled {
        // Two triangles + top quad for concave bottom notch
        let top_left = pts[0];
        let top_right = pts[1];
        let bot_right = pts[2];
        let notch = pts[3];
        let bot_left = pts[4];
        painter.add(egui::Shape::convex_polygon(
            vec![top_left, top_right, pos2(top_right.x, notch.y), pos2(top_left.x, notch.y)],
            Color32::WHITE,
            egui::Stroke::NONE,
        ));
        painter.add(egui::Shape::convex_polygon(
            vec![pos2(top_left.x, notch.y), notch, bot_left],
            Color32::WHITE,
            egui::Stroke::NONE,
        ));
        painter.add(egui::Shape::convex_polygon(
            vec![notch, pos2(top_right.x, notch.y), bot_right],
            Color32::WHITE,
            egui::Stroke::NONE,
        ));
    } else {
        painter.add(egui::Shape::closed_line(pts, egui::Stroke::new(1.5, Color32::from_gray(225))));
    }
}

fn truncate_ellipsis(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let head: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{}...", head.trim_end())
    } else {
        s.to_owned()
    }
}

fn fmt_bytes(bytes: u64) -> String {
    const MIB: f64 = 1024.0 * 1024.0;
    const KIB: f64 = 1024.0;
    let b = bytes as f64;
    if b >= 1024.0 * MIB {
        format!("{:.2} GB", b / (1024.0 * MIB))
    } else if b >= MIB {
        format!("{:.1} MB", b / MIB)
    } else if b >= KIB {
        format!("{:.0} KB", b / KIB)
    } else {
        format!("{bytes} B")
    }
}

fn open_local_path(path: &std::path::Path) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(path).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(path).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(path).spawn();
}
