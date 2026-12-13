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
    pub shorts_last_wheel: f64,
    pub os_pip: bool,
    pub pre_pip_size: Option<Vec2>,
    pub osd: Option<(String, f64)>,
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
    pub share_open: bool,
    pub share_target: Option<(String, bool)>,
    pub share_with_time: bool,
    pub queue: Vec<VideoCard>,
    pub queue_idx: usize,
    pub queue_title: Option<String>,
    pub autoplay: bool,
    pub eof_handled: bool,
    pub pending_watch: Option<String>,
    pub pending_report_watch: Option<(String, f64)>,
    pub last_reported_pos: f64,
    pub incognito: bool,
    pub settings: super::yt_settings::YtSettings,
    pub settings_tab: super::yt_settings::YtSettingsTab,
    pub shorts_limit_modal: bool,
    pub shorts_limit_draft: u32,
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
        let player = match VideoPlayer::new() {
            Ok(p) => Some(p),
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
            shorts_last_wheel: 0.0,
            os_pip: false,
            pre_pip_size: None,
            osd: None,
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
            share_open: false,
            share_target: None,
            share_with_time: false,
            queue: Vec::new(),
            queue_idx: 0,
            queue_title: None,
            autoplay: false,
            eof_handled: false,
            pending_watch: None,
            pending_report_watch: None,
            last_reported_pos: -100.0,
            incognito: false,
            settings: super::yt_settings::YtSettings::load(),
            settings_tab: super::yt_settings::YtSettingsTab::Account,
            shorts_limit_modal: false,
            shorts_limit_draft: 60,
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
        self.status = PlayerStatus::default();
        self.active_video_id = Some(video_id.to_owned());
        self.watch = None;
        self.comments = YtCommentsPage::default();
        self.comments_loading = false;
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
        self.share_open = false;
        self.share_target = None;
        self.settings_menu = SettingsMenu::Closed;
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
        backend.request(Req::YtWatch(video_id.to_owned()));
        backend.request(Req::YtPlaybackPlan(video_id.to_owned()));
        backend.request(Req::YtDislikes(video_id.to_owned()));
        backend.request(Req::Segments { video_id: video_id.to_owned() });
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
                player.load(hls, None, Some(crate::innertube::UA), 0.0)
            } else {
                Err(anyhow::anyhow!("no HLS manifest for hover live stream"))
            }
        } else if !plan.videos.is_empty() {
            // Pick lightweight 480p/360p stream for instant hover startup.
            let idx = plan.pick_quality_index(480);
            let vid = &plan.videos[idx];
            let aud = plan.best_audio.as_ref().map(|a| a.url.as_str());
            player.load(&vid.url, aud, Some(crate::innertube::UA), 0.0)
        } else if let Some(hls) = &plan.hls_manifest_url {
            player.load(hls, None, Some(crate::innertube::UA), 0.0)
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
    pub fn tick(&mut self) {
        let Some(player) = &self.player else { return };
        let now_inst = std::time::Instant::now();
        if self.status.active
            && self.last_status_poll.is_some_and(|t| now_inst.duration_since(t) < std::time::Duration::from_millis(65))
        {
            return;
        }
        self.last_status_poll = Some(now_inst);
        self.status = player.status();
        if !self.status.active {
            return;
        }
        if self.status.cache_speed_bps > 0 {
            self.last_net_bps = if self.last_net_bps == 0 {
                self.status.cache_speed_bps
            } else {
                (self.last_net_bps * 3 + self.status.cache_speed_bps) / 4
            };
        }
        if self.status.eof && !self.eof_handled && self.status.duration > 1.0 {
            self.eof_handled = true;
            if let Some(next_id) = self.next_video_id() {
                self.pending_watch = Some(next_id);
            }
            return;
        }
        if self.status.paused {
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
            self.watch_progress.insert(vid.clone(), (self.status.position, self.status.duration));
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
                if *append {
                    append_unique(&mut self.shorts, page);
                } else {
                    self.last_continuation = None;
                    self.shorts = page.clone();
                }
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
            Resp::YtPlaybackPlan(plan) => {
                if self.active_video_id.as_deref() != Some(plan.video_id.as_str()) {
                    return true;
                }
                self.loading_watch = false;
                let target_h = if self.auto_quality { self.auto_target_height() } else { self.preferred_height };
                self.active_quality_idx = plan.pick_quality_index(target_h);
                let resume_at = if self.incognito {
                    0.0
                } else {
                    self.watch_progress
                        .get(&plan.video_id)
                        .copied()
                        .filter(|(p, d)| *p > 5.0 && *p < *d - 10.0)
                        .map(|(p, _)| p)
                        .unwrap_or(0.0)
                };
                self.plan = Some(std::sync::Arc::new((**plan).clone()));
                self.start_current_plan(resume_at);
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
            Resp::Error(msg) => {
                self.loading_feed = false;
                self.notifications_loading = false;
                self.last_continuation = None;
                if self.loading_watch {
                    self.loading_watch = false;
                    self.error = Some(msg.clone());
                }
                false
            }
            Resp::Offline => {
                self.loading_feed = false;
                self.notifications_loading = false;
                self.last_continuation = None;
                if self.loading_watch {
                    self.loading_watch = false;
                    self.error = Some("No internet connection".into());
                }
                false
            }
            _ => false,
        }
    }

    /// Adaptive target resolution based on measured network throughput (`cache-speed` in bytes/sec).
    fn auto_target_height(&self) -> u32 {
        let bps = self.last_net_bps;
        if bps == 0 {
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
        }
    }

    fn start_current_plan(&mut self, start_secs: f64) {
        let Some(player) = &self.player else { return };
        let Some(plan) = &self.plan else { return };
        let res = if plan.is_live {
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
                player.load(hls, None, Some(crate::innertube::UA), 0.0)
            } else {
                Err(anyhow::anyhow!("no HLS manifest for live stream"))
            }
        } else if let Some(vid) = plan.videos.get(self.active_quality_idx) {
            log::info!("mpv: loading {} ({}) at {:.1}s", vid.label, vid.codec.label(), start_secs);
            let aud = plan
                .audios
                .get(self.active_audio_idx)
                .or(plan.best_audio.as_ref())
                .map(|a| a.url.as_str());
            player.load(&vid.url, aud, Some(crate::innertube::UA), start_secs)
        } else if let Some(hls) = &plan.hls_manifest_url {
            player.load(hls, None, Some(crate::innertube::UA), start_secs)
        } else {
            Err(anyhow::anyhow!("no playable stream in plan"))
        };
        if let Err(e) = res {
            log::error!("libmpv load failed: {e:#}");
            self.error = Some(e.to_string());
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
        super::shell::smooth_vgradient(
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

fn is_short_duration(d: &str) -> bool {
    let mut parts = d.split(':');
    matches!((parts.next(), parts.next(), parts.next()), (Some("0"), Some(_), None))
}

/// YouTube-style two-column Watch history page:
/// Left column: heading, All/Videos/Shorts chips, date-grouped sections with horizontal
/// 9:16 Shorts shelves and horizontal 16:9 video rows.
/// Right column: Search watch history, Clear all, Pause watch history, Manage all history.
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
            super::widgets::icon_at(ui, ui.cursor().min + vec2(10.0, 12.0), crate::theme::icon::SEARCH, 15.0, Color32::from_gray(170));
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

pub fn show_watch(ui: &mut Ui, state: &mut YoutubeState, backend: &Backend, use_opengl: bool) -> YtNav {
    let mut nav = YtNav::None;
    let avail = ui.available_width();
    let two_col = !state.theater && avail >= 820.0;
    let left_w = if two_col { (avail * 0.67).max(480.0) } else { avail };
    let right_w = if two_col { (avail - left_w - 16.0).max(240.0) } else { avail };

    let draw_left = |ui: &mut Ui, state: &mut YoutubeState, nav: &mut YtNav| {
        let now = ui.input(|i| i.time);
        // Full YouTube keyboard shortcuts on Watch page when no text input is focused.
        if !ui.ctx().egui_wants_keyboard_input()
            && let Some(player) = state.player.clone()
        {
            let dur = state.status.duration;
            let mut osd_msg: Option<String> = None;
            let mut go_next = false;
            let mut go_prev = false;
            let mut toggle_cc = false;
            let mut toggle_pip = false;
            let mut toggled_play: Option<bool> = None;
            let mut seek_delta: Option<i32> = None;
            ui.input(|i| {
                let shift = i.modifiers.shift;
                if i.key_pressed(egui::Key::Space) || i.key_pressed(egui::Key::K) {
                    let _ = player.toggle_pause();
                    toggled_play = Some(state.status.paused);
                }
                if i.key_pressed(egui::Key::J) {
                    let _ = player.seek_rel(-10.0);
                    seek_delta = Some(-10);
                } else if i.key_pressed(egui::Key::ArrowLeft) {
                    let _ = player.seek_rel(-5.0);
                    seek_delta = Some(-5);
                }
                if i.key_pressed(egui::Key::L) {
                    let _ = player.seek_rel(10.0);
                    seek_delta = Some(10);
                } else if i.key_pressed(egui::Key::ArrowRight) {
                    let _ = player.seek_rel(5.0);
                    seek_delta = Some(5);
                }
                if i.key_pressed(egui::Key::Home) {
                    let _ = player.seek_abs(0.0);
                    osd_msg = Some("⏮ 0:00".into());
                } else if i.key_pressed(egui::Key::End) && dur > 1.0 {
                    let _ = player.seek_abs((dur - 1.0).max(0.0));
                }
                // 0-9 jumps to 0%-90% of video duration (real YouTube shortcut)
                for (digit, key) in [
                    (0, egui::Key::Num0), (1, egui::Key::Num1), (2, egui::Key::Num2),
                    (3, egui::Key::Num3), (4, egui::Key::Num4), (5, egui::Key::Num5),
                    (6, egui::Key::Num6), (7, egui::Key::Num7), (8, egui::Key::Num8),
                    (9, egui::Key::Num9),
                ] {
                    if i.key_pressed(key) && dur > 1.0 {
                        let target = dur * (digit as f64 * 0.1);
                        let _ = player.seek_abs(target);
                        osd_msg = Some(format!("{}%  ({})", digit * 10, fmt_secs(target)));
                    }
                }
                // Comma / Period: frame-step when plain; speed -/+ 0.25x when Shift (< / >)
                if i.key_pressed(egui::Key::Comma) {
                    if shift {
                        let next = (state.status.speed - 0.25).clamp(0.25, 2.0);
                        let _ = player.set_speed(next);
                        osd_msg = Some(format!("{next:.2}x"));
                    } else {
                        let _ = player.frame_back_step();
                        osd_msg = Some("◀ Frame".into());
                    }
                }
                if i.key_pressed(egui::Key::Period) {
                    if shift {
                        let next = (state.status.speed + 0.25).clamp(0.25, 2.0);
                        let _ = player.set_speed(next);
                        osd_msg = Some(format!("{next:.2}x"));
                    } else {
                        let _ = player.frame_step();
                        osd_msg = Some("Frame ▶".into());
                    }
                }
                if i.key_pressed(egui::Key::X) {
                    let next = if (state.status.speed - 2.0).abs() < 0.05 { 1.0 } else { 2.0 };
                    let _ = player.set_speed(next);
                    osd_msg = Some(if next > 1.5 { "2x".into() } else { "1x (Normal)".into() });
                }
                // Up / Down arrows adjust volume by 5%
                if i.key_pressed(egui::Key::ArrowUp) {
                    let v = (state.status.volume + 5.0).clamp(0.0, 100.0);
                    let _ = player.set_volume(v);
                    osd_msg = Some(format!("🔊 {}%", v.round() as i32));
                } else if i.key_pressed(egui::Key::ArrowDown) {
                    let v = (state.status.volume - 5.0).clamp(0.0, 100.0);
                    let _ = player.set_volume(v);
                    osd_msg = Some(format!("🔊 {}%", v.round() as i32));
                }
                if i.key_pressed(egui::Key::M) {
                    let next = !state.status.muted;
                    let _ = player.set_muted(next);
                    osd_msg = Some(if next { "🔇 Muted".into() } else { "🔊 Unmuted".into() });
                }
                if i.key_pressed(egui::Key::C) {
                    toggle_cc = true;
                }
                if i.key_pressed(egui::Key::T) {
                    state.theater = !state.theater;
                }
                if i.key_pressed(egui::Key::F) {
                    *nav = YtNav::ToggleFullscreen;
                }
                if i.key_pressed(egui::Key::I) {
                    *nav = YtNav::MiniPlayer;
                }
                if shift && i.key_pressed(egui::Key::N) {
                    go_next = true;
                }
                if shift && i.key_pressed(egui::Key::P) {
                    go_prev = true;
                } else if !shift && i.key_pressed(egui::Key::P) {
                    toggle_pip = true;
                }
            });
            if toggle_cc
                && let Some(plan) = state.plan.clone()
                && !plan.captions.is_empty()
            {
                if state.active_caption_idx.is_some() {
                    state.active_caption_idx = None;
                    let _ = player.set_subtitle(None);
                    osd_msg = Some("CC Off".into());
                } else {
                    state.active_caption_idx = Some(0);
                    let c = &plan.captions[0];
                    let _ = player.add_subtitle(&c.url, &c.name, &c.lang_code);
                    osd_msg = Some(format!("CC: {}", c.name));
                }
            }
            if toggle_pip {
                toggle_os_pip(ui.ctx(), state);
            }
            if go_next && let Some(id) = state.next_video_id() {
                *nav = YtNav::Watch(id);
            }
            if go_prev && let Some(id) = state.prev_video_id() {
                *nav = YtNav::Watch(id);
            }
            if let Some(now_playing) = toggled_play {
                state.center_anim = Some((now_playing, now));
            }
            if let Some(sd) = seek_delta {
                state.seek_anim = Some((sd, now));
            }
            if let Some(m) = osd_msg {
                state.show_osd(m, now);
            }
        }

        // YouTube-style 16:9 video player with overlaid frosted bottom controls + scroll-to-PiP.
        let vid_w = ui.available_width();
        let max_h = (ui.ctx().content_rect().height() - 150.0).max(260.0);
        let vid_h = (vid_w * 9.0 / 16.0).round().min(if state.theater { max_h } else { max_h.min(540.0) });
        let (rect, resp) = ui.allocate_exact_size(vec2(vid_w, vid_h), Sense::click());
        let cr = CornerRadius::same(12);
        ui.painter().rect_filled(rect, cr, Color32::BLACK);

        // Only move video into corner PiP once the main player has scrolled FULLY out of sight.
        let scrolled_past = rect.bottom() <= ui.clip_rect().top() + 8.0;
        state.watch_scrolled_past = scrolled_past;

        let mut overlay_interacted = false;
        if scrolled_past {
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                "Playing in Picture-in-Picture",
                egui::FontId::proportional(14.0),
                Color32::from_gray(150),
            );
        } else {
            if let Some(player) = &state.player {
                player.paint(ui, rect, use_opengl);
            } else {
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, "libmpv unavailable", egui::FontId::proportional(16.0), Color32::LIGHT_GRAY);
            }

            // Red YouTube play symbol splash before stream loads, then circular buffering spinner
            if state.loading_watch && state.plan.is_none() {
                paint_yt_splash_logo(ui.painter(), rect.center());
            } else if state.loading_watch || state.status.buffering {
                let spin_r = Rect::from_center_size(rect.center(), vec2(44.0, 44.0));
                ui.painter().circle_filled(rect.center(), 24.0, Color32::from_black_alpha(150));
                let mut sp_ui = ui.new_child(egui::UiBuilder::new().max_rect(spin_r));
                sp_ui.centered_and_justified(|ui| {
                    ui.add(egui::Spinner::new().size(28.0).color(Color32::WHITE));
                });
            }

            // Side `- 5` / `+ 5` / `- 10` / `+ 10` YouTube seek overlay animation (0.55s)
            if let Some((delta, started)) = state.seek_anim {
                let t = ((now - started) / 0.55) as f32;
                if (0.0..1.0).contains(&t) {
                    let alpha = (1.0 - t * t).clamp(0.0, 1.0);
                    let col = Color32::from_white_alpha((255.0 * alpha) as u8);
                    let shadow = Color32::from_black_alpha((170.0 * alpha) as u8);
                    let (pos_p, lbl) = if delta < 0 {
                        (pos2(rect.left() + rect.width() * 0.14, rect.center().y), format!("‹  - {}", -delta))
                    } else {
                        (pos2(rect.right() - rect.width() * 0.14, rect.center().y), format!("+ {}  ›", delta))
                    };
                    let font = egui::FontId::proportional(20.0);
                    ui.painter().text(pos_p + vec2(0.0, 1.5), Align2::CENTER_CENTER, &lbl, font.clone(), shadow);
                    ui.painter().text(pos_p, Align2::CENTER_CENTER, &lbl, font, col);
                    ui.ctx().request_repaint();
                } else if t >= 1.0 {
                    state.seek_anim = None;
                }
            }

            // Centered expanding/fading YouTube Play/Pause circle ripple animation (0.45s)
            if let Some((is_play, started)) = state.center_anim {
                let t = ((now - started) / 0.45) as f32;
                if (0.0..1.0).contains(&t) {
                    let ease = 1.0 - (1.0 - t).powi(2);
                    let r = 26.0 + ease * 20.0;
                    let alpha = (1.0 - t).clamp(0.0, 1.0);
                    let bg = Color32::from_black_alpha((175.0 * alpha) as u8);
                    let fg = Color32::from_white_alpha((255.0 * alpha) as u8);
                    ui.painter().circle_filled(rect.center(), r, bg);
                    let glyph = if is_play { crate::theme::icon::PLAY } else { crate::theme::icon::PAUSE };
                    super::widgets::icon_at(ui, rect.center(), glyph, 24.0 + ease * 10.0, fg);
                    ui.ctx().request_repaint();
                } else if t >= 1.0 {
                    state.center_anim = None;
                }
            }

            // Floating OSD feedback badge (fades smoothly over last 0.25s)
            if let Some((msg, until)) = &state.osd {
                let rem = *until - now;
                if rem > 0.0 {
                    let alpha = (rem / 0.25).clamp(0.0, 1.0) as f32;
                    let galley = ui.painter().layout_no_wrap(msg.clone(), egui::FontId::proportional(15.0), Color32::WHITE);
                    let pill_sz = galley.size() + vec2(26.0, 14.0);
                    let pill_r = Rect::from_center_size(pos2(rect.center().x, rect.top() + 44.0), pill_sz);
                    ui.painter().rect_filled(pill_r, CornerRadius::same(18), Color32::from_black_alpha((185.0 * alpha) as u8));
                    ui.painter().galley(pill_r.min + vec2(13.0, 7.0), galley, Color32::from_white_alpha((255.0 * alpha) as u8));
                    ui.ctx().request_repaint();
                } else {
                    state.osd = None;
                }
            }

            // Stats for Nerds overlay (toggled from ⚙ Settings menu)
            if state.stats_for_nerds {
                let srect = Rect::from_min_size(rect.min + vec2(12.0, 12.0), vec2(310.0, 146.0));
                ui.painter().rect_filled(srect, CornerRadius::same(8), Color32::from_black_alpha(205));
                let mut sui = ui.new_child(egui::UiBuilder::new().max_rect(srect.shrink(10.0)));
                sui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Stats for nerds").small().strong().color(Color32::WHITE));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("✕").clicked() {
                                state.stats_for_nerds = false;
                            }
                        });
                    });
                    let vid_id = state.active_video_id.as_deref().unwrap_or("-");
                    let vfmt = state.plan.as_ref().and_then(|p| p.videos.get(state.active_quality_idx));
                    let afmt = state.plan.as_ref().and_then(|p| p.audios.get(state.active_audio_idx).or(p.best_audio.as_ref()));
                    let res_str = match vfmt {
                        Some(v) => format!("{}x{}@{} ({})", v.width, v.height, v.fps, v.codec.label()),
                        None => format!("{}x{}", state.status.video_w, state.status.video_h),
                    };
                    let aud_str = match afmt {
                        Some(a) => format!("{} {} kbps (itag {})", if a.opus { "Opus" } else { "AAC" }, a.bitrate / 1000, a.itag),
                        None => "-".into(),
                    };
                    let line = |ui: &mut Ui, k: &str, v: &str| {
                        ui.label(RichText::new(format!("{k}: {v}")).monospace().size(11.0).color(Color32::from_gray(225)));
                    };
                    line(ui, "Video ID", vid_id);
                    line(ui, "Viewport", &format!("{}x{}", rect.width() as i32, rect.height() as i32));
                    line(ui, "Stream  ", &res_str);
                    line(ui, "Audio   ", &aud_str);
                    line(ui, "Playback", &format!("{:.2}x  Vol {}%  {}/{}", state.status.speed, state.status.volume.round() as i32, fmt_secs(state.status.position), fmt_secs(state.status.duration)));
                });
            }

            // Sleep timer enforcement (auto-pause when countdown expires)
            if let Some(end_t) = state.sleep_timer_end
                && now >= end_t
            {
                state.sleep_timer_end = None;
                state.sleep_timer_label = None;
                if let Some(p) = &state.player {
                    let _ = p.set_paused(true);
                }
                state.show_osd("Sleep timer ended", now);
            }

            // Overlaid YouTube bottom controls (smooth black gradient fade + full-width seekbar + frosted left/right pills)
            let show_controls = ui.rect_contains_pointer(rect)
                || state.status.paused
                || state.settings_menu != SettingsMenu::Closed
                || ui.ctx().any_popup_open();
            if show_controls {
                let status = state.status.clone();
                let dur = status.duration.max(1.0);
                let mut pos = status.position.clamp(0.0, dur);
                let is_live = state.plan.as_ref().is_some_and(|p| p.is_live) || state.watch.as_ref().is_some_and(|w| w.is_live);

                // Smooth bottom black fade gradient inside video
                let fade_r = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 96.0), rect.right_bottom());
                super::shell::smooth_vgradient(ui.painter(), fade_r, Color32::TRANSPARENT, Color32::from_black_alpha(205));

                // 1. Overlaid full-width red seekbar with SponsorBlock, chapter ticks & Storyboard previews
                let bar_rect = Rect::from_min_max(
                    pos2(rect.left() + 12.0, rect.bottom() - 62.0),
                    pos2(rect.right() - 12.0, rect.bottom() - 46.0),
                );
                let bar_resp = ui.interact(bar_rect, egui::Id::unique("yt-watch-seek"), Sense::click_and_drag());
                let bar_hot = bar_resp.hovered() || bar_resp.dragged();
                let half_h = if bar_hot { 2.6 } else { 1.8 };
                let cy = bar_rect.center().y;
                let track = Rect::from_min_max(pos2(bar_rect.left(), cy - half_h), pos2(bar_rect.right(), cy + half_h));
                ui.painter().rect_filled(track, CornerRadius::same(2), Color32::from_white_alpha(80));

                for seg in &state.sponsor_segments {
                    let x0 = track.left() + ((seg.start / dur).clamp(0.0, 1.0) as f32) * track.width();
                    let x1 = track.left() + ((seg.end / dur).clamp(0.0, 1.0) as f32) * track.width();
                    ui.painter().rect_filled(
                        Rect::from_min_max(pos2(x0, track.top()), pos2(x1, track.bottom())),
                        CornerRadius::same(1),
                        Color32::from_rgb(0, 212, 0),
                    );
                }

                let frac = if is_live { 1.0 } else { (pos / dur).clamp(0.0, 1.0) as f32 };
                let played_x = track.left() + frac * track.width();
                ui.painter().rect_filled(
                    Rect::from_min_max(track.left_top(), pos2(played_x, track.bottom())),
                    CornerRadius::same(2),
                    Color32::from_rgb(255, 20, 45),
                );

                if let Some(w) = &state.watch {
                    for ch in &w.chapters {
                        if ch.start_secs > 1.0 && ch.start_secs < dur {
                            let cx = track.left() + ((ch.start_secs / dur).clamp(0.0, 1.0) as f32) * track.width();
                            ui.painter().rect_filled(
                                Rect::from_min_max(pos2(cx - 1.0, track.top()), pos2(cx + 1.0, track.bottom())),
                                CornerRadius::ZERO,
                                Color32::from_black_alpha(200),
                            );
                        }
                    }
                }

                if !is_live {
                    let knob_r = if bar_hot { 6.5 } else { 4.8 };
                    ui.painter().circle_filled(pos2(played_x, cy), knob_r, Color32::from_rgb(255, 20, 45));
                    if bar_hot
                        && let Some(ptr) = bar_resp.hover_pos()
                    {
                        let hover_sec = ((ptr.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0) as f64 * dur;
                        let tip = fmt_secs(hover_sec);
                        let cx = ptr.x.clamp(track.left() + 84.0, track.right() - 84.0);
                        if let Some(spec) = state.plan.as_ref().and_then(|p| p.storyboard_spec.as_deref()) {
                            paint_storyboard_preview(ui, spec, hover_sec, dur, pos2(cx, track.top() - 8.0), &tip);
                        } else {
                            let tip_pos = pos2(ptr.x.clamp(track.left() + 24.0, track.right() - 24.0), track.top() - 14.0);
                            ui.painter().text(tip_pos, Align2::CENTER_CENTER, tip, egui::FontId::proportional(11.5), Color32::WHITE);
                        }
                    }
                    if (bar_resp.clicked() || bar_resp.dragged())
                        && let Some(ptr) = bar_resp.interact_pointer_pos()
                        && let Some(player) = &state.player
                    {
                        overlay_interacted = true;
                        let target = ((ptr.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0) as f64 * dur;
                        pos = target;
                        let _ = player.seek_abs(target);
                    }
                }

                // 2. Frosted bottom controls row matching real YouTube's modern player overlay
                let ctrl_rect = Rect::from_min_max(
                    pos2(rect.left() + 12.0, rect.bottom() - 44.0),
                    pos2(rect.right() - 12.0, rect.bottom() - 6.0),
                );
                if ui.rect_contains_pointer(ctrl_rect) {
                    overlay_interacted = true;
                }
                let mut cui = ui.new_child(egui::UiBuilder::new().max_rect(ctrl_rect));
                cui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;

                    // LEFT: Frosted Play/Pause circle, Hover-expanding Volume pill, Frosted Time pill
                    if let Some(player) = &state.player {
                        let pp_glyph = if status.paused { crate::theme::icon::PLAY } else { crate::theme::icon::PAUSE };
                        if circle_overlay_btn(ui, pp_glyph, if status.paused { "Play (K)" } else { "Pause (K)" }).clicked() {
                            overlay_interacted = true;
                            let _ = player.toggle_pause();
                        }

                        // Volume: compact 38x38 frosted circle at rest; smoothly expands to white slider on hover!
                        let vol = status.volume;
                        let vol_w = if state.volume_expanded { 114.0 } else { 38.0 };
                        let (vol_rect, _) = ui.allocate_exact_size(vec2(vol_w, 38.0), Sense::hover());
                        let vol_hovered = ui.rect_contains_pointer(vol_rect.expand(4.0));
                        ui.painter().rect_filled(vol_rect, CornerRadius::same(19), Color32::from_black_alpha(140));

                        let mute_r = Rect::from_min_size(vol_rect.min, vec2(38.0, 38.0));
                        let mute_resp = ui.interact(mute_r, egui::Id::unique("yt-watch-mute"), Sense::click());
                        if status.muted || vol <= 0.1 {
                            yt_icon(ui, mute_r.center(), 20.0, "bytes://yt-icons/volume_mute.png", include_bytes!("../../assets/yt-icons/volume_mute.png"), Color32::WHITE);
                        } else {
                            yt_icon(ui, mute_r.center(), 20.0, "bytes://yt-icons/volume_on.png", include_bytes!("../../assets/yt-icons/volume_on.png"), Color32::WHITE);
                        }
                        if mute_resp.on_hover_text("Mute (M)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            overlay_interacted = true;
                            let _ = player.set_muted(!status.muted);
                        }

                        let mut dragging_vol = false;
                        if state.volume_expanded {
                            let sl_hit = Rect::from_min_max(pos2(vol_rect.left() + 38.0, vol_rect.top() + 6.0), pos2(vol_rect.right() - 12.0, vol_rect.bottom() - 6.0));
                            let sl_resp = ui.interact(sl_hit, egui::Id::unique("yt-watch-vol-slider"), Sense::click_and_drag());
                            dragging_vol = sl_resp.dragged();
                            let vfrac = if status.muted { 0.0 } else { (vol / 100.0).clamp(0.0, 1.0) as f32 };
                            let tr = Rect::from_min_max(pos2(sl_hit.left(), sl_hit.center().y - 1.5), pos2(sl_hit.right(), sl_hit.center().y + 1.5));
                            ui.painter().rect_filled(tr, CornerRadius::same(2), Color32::from_white_alpha(80));
                            let kx = tr.left() + tr.width() * vfrac;
                            ui.painter().rect_filled(Rect::from_min_max(tr.left_top(), pos2(kx, tr.bottom())), CornerRadius::same(2), Color32::WHITE);
                            ui.painter().circle_filled(pos2(kx, tr.center().y), 5.5, Color32::WHITE);
                            if (sl_resp.clicked() || sl_resp.dragged())
                                && let Some(ptr) = sl_resp.interact_pointer_pos()
                            {
                                overlay_interacted = true;
                                let nv = ((ptr.x - tr.left()) / tr.width().max(1.0)).clamp(0.0, 1.0) as f64 * 100.0;
                                let _ = player.set_muted(false);
                                let _ = player.set_volume(nv);
                            }
                        }
                        state.volume_expanded = vol_hovered || dragging_vol;

                        // Frosted Time Pill (`0:29 / 28:33`) + active chapter
                        egui::Frame::new()
                            .fill(Color32::from_black_alpha(140))
                            .corner_radius(CornerRadius::same(19))
                            .inner_margin(egui::Margin::symmetric(14, 9))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    if is_live {
                                        ui.colored_label(Color32::from_rgb(255, 65, 65), RichText::new("● LIVE").strong().small());
                                    } else {
                                        let time_str = if state.show_remaining {
                                            format!("-{} / {}", fmt_secs((status.duration - pos).max(0.0)), fmt_secs(status.duration))
                                        } else {
                                            format!("{} / {}", fmt_secs(pos), fmt_secs(status.duration))
                                        };
                                        if ui.add(egui::Label::new(RichText::new(time_str).color(Color32::WHITE).size(12.5)).sense(Sense::click())).on_hover_text("Click to toggle remaining time").clicked() {
                                            overlay_interacted = true;
                                            state.show_remaining = !state.show_remaining;
                                        }
                                        if let Some(ch_title) = state
                                            .watch
                                            .as_ref()
                                            .and_then(|w| w.chapters.iter().rev().find(|c| pos >= c.start_secs))
                                            .map(|c| c.title.as_str())
                                        {
                                            ui.add(egui::Label::new(RichText::new(format!("•  {ch_title}")).size(12.0).color(Color32::from_gray(205))).truncate());
                                        }
                                    }
                                });
                            });
                    }

                    // RIGHT: Single frosted pill containing Autoplay switch, CC toggle, ⚙ Settings panel, Theater, Fullscreen
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::Frame::new()
                            .fill(Color32::from_black_alpha(140))
                            .corner_radius(CornerRadius::same(19))
                            .inner_margin(egui::Margin::symmetric(12, 5))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 10.0;
                                    // Right-to-left: Fullscreen, Theater, ⚙ Settings, CC, Autoplay

                                    // Fullscreen 4-corner official YouTube icon
                                    let (fs_r, fs_resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                                    if fs_resp.hovered() {
                                        ui.painter().circle_filled(fs_r.center(), 14.0, Color32::from_white_alpha(24));
                                    }
                                    yt_icon(ui, fs_r.center(), 20.0, "bytes://yt-icons/fullscreen.png", include_bytes!("../../assets/yt-icons/fullscreen.png"), Color32::WHITE);
                                    if fs_resp.on_hover_text("Full screen (f)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        overlay_interacted = true;
                                        *nav = YtNav::ToggleFullscreen;
                                    }

                                    // Theater mode icon (crisp rounded rectangle outline with horizontal arrows)
                                    let (th_r, th_resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                                    if th_resp.hovered() || state.theater {
                                        ui.painter().circle_filled(th_r.center(), 14.0, Color32::from_white_alpha(if state.theater { 36 } else { 24 }));
                                    }
                                    paint_yt_theater_icon(ui.painter(), th_r.center(), state.theater);
                                    if th_resp.on_hover_text(if state.theater { "Default view (t)" } else { "Theater mode (t)" }).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        overlay_interacted = true;
                                        state.theater = !state.theater;
                                    }

                                    // Miniplayer / PiP button (returns to previous tab with floating corner PiP)
                                    let (mp_r, mp_resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                                    if mp_resp.hovered() {
                                        ui.painter().circle_filled(mp_r.center(), 14.0, Color32::from_white_alpha(24));
                                    }
                                    paint_yt_miniplayer_icon(ui.painter(), mp_r.center());
                                    if mp_resp.on_hover_text("Miniplayer (i)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        overlay_interacted = true;
                                        *nav = YtNav::MiniPlayer;
                                    }

                                    // ⚙ Settings gear (official YouTube gear icon)
                                    let (sg_r, sg_resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                                    if sg_resp.hovered() || state.settings_menu != SettingsMenu::Closed {
                                        ui.painter().circle_filled(sg_r.center(), 14.0, Color32::from_white_alpha(if state.settings_menu != SettingsMenu::Closed { 40 } else { 24 }));
                                    }
                                    yt_icon(ui, sg_r.center(), 20.0, "bytes://yt-icons/settings.png", include_bytes!("../../assets/yt-icons/settings.png"), Color32::WHITE);
                                    if sg_resp.on_hover_text("Settings").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        overlay_interacted = true;
                                        state.settings_menu = if state.settings_menu == SettingsMenu::Closed {
                                            SettingsMenu::Main
                                        } else {
                                            SettingsMenu::Closed
                                        };
                                    }

                                    // CC badge (direct one-click toggle like real YouTube!)
                                    if let Some(plan) = state.plan.clone()
                                        && !plan.captions.is_empty()
                                        && let Some(player) = &state.player
                                    {
                                        let cc_on = state.active_caption_idx.is_some();
                                        let (cc_r, cc_resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                                        if cc_resp.hovered() {
                                            ui.painter().circle_filled(cc_r.center(), 14.0, Color32::from_white_alpha(24));
                                        }
                                        paint_yt_cc_icon(ui.painter(), cc_r.center(), cc_on);
                                        if cc_resp.on_hover_text("Subtitles/closed captions (c)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                            overlay_interacted = true;
                                            if cc_on {
                                                state.active_caption_idx = None;
                                                let _ = player.set_subtitle(None);
                                            } else {
                                                state.active_caption_idx = Some(0);
                                                let c = &plan.captions[0];
                                                let _ = player.add_subtitle(&c.url, &c.name, &c.lang_code);
                                            }
                                        }
                                    }

                                    // Autoplay pill switch with ▶ / ❚❚ inside thumb (matches real YouTube)
                                    let (ap_r, ap_resp) = ui.allocate_exact_size(vec2(32.0, 18.0), Sense::click());
                                    let ap_bg = if state.autoplay { Color32::from_white_alpha(150) } else { Color32::from_white_alpha(65) };
                                    ui.painter().rect_filled(ap_r, CornerRadius::same(9), ap_bg);
                                    let knob_c = pos2(if state.autoplay { ap_r.right() - 9.0 } else { ap_r.left() + 9.0 }, ap_r.center().y);
                                    ui.painter().circle_filled(knob_c, 7.5, Color32::WHITE);
                                    let ap_glyph = if state.autoplay { "▶" } else { "❚❚" };
                                    ui.painter().text(knob_c, Align2::CENTER_CENTER, ap_glyph, egui::FontId::proportional(7.5), Color32::from_rgb(20, 20, 20));
                                    if ap_resp.on_hover_text(if state.autoplay { "Autoplay is on" } else { "Autoplay is off" }).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        overlay_interacted = true;
                                        state.autoplay = !state.autoplay;
                                    }
                                });
                            });
                    });
                });

                // 3. In-player translucent YouTube Glass Settings Panel (Main + Subtitles / Sleep timer / Speed / Quality / Audio)
                if state.settings_menu != SettingsMenu::Closed && show_watch_settings_panel(ui, rect, state, pos, now) {
                    overlay_interacted = true;
                }
            }

            if !overlay_interacted
                && let Some(player) = &state.player
            {
                if resp.double_clicked() {
                    if let Some(ptr) = resp.interact_pointer_pos() {
                        let rel_x = (ptr.x - rect.left()) / rect.width().max(1.0);
                        if rel_x < 0.30 {
                            let _ = player.seek_rel(-10.0);
                            state.seek_anim = Some((-10, now));
                        } else if rel_x > 0.70 {
                            let _ = player.seek_rel(10.0);
                            state.seek_anim = Some((10, now));
                        } else {
                            *nav = YtNav::ToggleFullscreen;
                        }
                    } else {
                        *nav = YtNav::ToggleFullscreen;
                    }
                } else if resp.clicked() {
                    if state.settings_menu != SettingsMenu::Closed {
                        state.settings_menu = SettingsMenu::Closed;
                    } else {
                        let now_playing = state.status.paused;
                        let _ = player.toggle_pause();
                        state.center_anim = Some((now_playing, now));
                    }
                }
            }
        }

        if let Some(err) = &state.error {
            ui.add_space(4.0);
            ui.colored_label(Color32::LIGHT_RED, format!("Playback error: {err}"));
        }

        ui.add_space(12.0);

        // Video title + YouTube-style Action Bar (monochrome white vector icons, no yellow emojis!)
        if let Some(w) = state.watch.clone() {
            ui.label(RichText::new(&w.title).size(19.0).strong().color(Color32::WHITE));
            ui.add_space(10.0);
            let narrow_actions = ui.available_width() < 560.0;
            let draw_like_dislike = |ui: &mut Ui, state: &mut YoutubeState, w: &WatchData| {
                // Unified YouTube Like | Dislike pill: pin exact inner width so a right-to-left
                // parent layout never stretches empty space inside the pill.
                let like_w = if w.like_count.is_empty() { 24.0 } else { 28.0 + w.like_count.len() as f32 * 7.8 };
                let dis_text = state.dislikes.filter(|&n| n > 0).map(fmt_compact);
                let dis_w = match &dis_text {
                    Some(dt) => 28.0 + dt.len() as f32 * 7.8,
                    None => 24.0,
                };
                let pill_inner_w = like_w + 8.0 + 1.0 + 8.0 + dis_w;
                egui::Frame::new()
                    .fill(Color32::from_white_alpha(22))
                    .corner_radius(CornerRadius::same(18))
                    .inner_margin(egui::Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        ui.set_min_width(pill_inner_w);
                        ui.set_max_width(pill_inner_w);
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            let (lr, lresp) = ui.allocate_exact_size(vec2(like_w, 24.0), Sense::click());
                            let like_col = if w.liked { Color32::from_rgb(62, 166, 255) } else { Color32::WHITE };
                            if w.liked {
                                yt_icon(ui, pos2(lr.left() + 10.0, lr.center().y), 19.0, "bytes://yt-icons/thumb_up_filled.png", include_bytes!("../../assets/yt-icons/thumb_up_filled.png"), like_col);
                            } else {
                                yt_icon(ui, pos2(lr.left() + 10.0, lr.center().y), 19.0, "bytes://yt-icons/thumb_up.png", include_bytes!("../../assets/yt-icons/thumb_up.png"), like_col);
                            }
                            if !w.like_count.is_empty() {
                                ui.painter().text(pos2(lr.left() + 26.0, lr.center().y), Align2::LEFT_CENTER, &w.like_count, egui::FontId::proportional(13.0), like_col);
                            }
                            if lresp.on_hover_text(if w.liked { "Unlike" } else { "I like this" }).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                let next = if w.liked { None } else { Some(true) };
                                if let Some(wm) = &mut state.watch {
                                    wm.liked = next == Some(true);
                                    if wm.liked {
                                        wm.disliked = false;
                                    }
                                }
                                backend.request(Req::YtRate { video_id: w.video_id.clone(), like: next });
                            }

                            let (div_r, _) = ui.allocate_exact_size(vec2(1.0, 18.0), Sense::hover());
                            ui.painter().line_segment([div_r.center_top(), div_r.center_bottom()], egui::Stroke::new(1.0, Color32::from_white_alpha(45)));

                            let (dr, dresp) = ui.allocate_exact_size(vec2(dis_w, 24.0), Sense::click());
                            let dis_col = if w.disliked { Color32::from_rgb(62, 166, 255) } else { Color32::WHITE };
                            if w.disliked {
                                yt_icon(ui, pos2(dr.left() + 10.0, dr.center().y), 19.0, "bytes://yt-icons/thumb_down_filled.png", include_bytes!("../../assets/yt-icons/thumb_down_filled.png"), dis_col);
                            } else {
                                yt_icon(ui, pos2(dr.left() + 10.0, dr.center().y), 19.0, "bytes://yt-icons/thumb_down.png", include_bytes!("../../assets/yt-icons/thumb_down.png"), dis_col);
                            }
                            if let Some(dt) = &dis_text {
                                ui.painter().text(pos2(dr.left() + 26.0, dr.center().y), Align2::LEFT_CENTER, dt, egui::FontId::proportional(13.0), dis_col);
                            }
                            if dresp.on_hover_text("I dislike this").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                let next = if w.disliked { None } else { Some(false) };
                                if let Some(wm) = &mut state.watch {
                                    wm.disliked = next == Some(false);
                                    if wm.disliked {
                                        wm.liked = false;
                                    }
                                }
                                backend.request(Req::YtRate { video_id: w.video_id.clone(), like: next });
                            }
                        });
                    });
            };

            let draw_share_btn = |ui: &mut Ui, state: &mut YoutubeState, w: &WatchData| {
                let (sh_r, sh_resp) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::click());
                ui.painter().circle_filled(
                    sh_r.center(),
                    18.0,
                    if sh_resp.hovered() || state.share_open { Color32::from_white_alpha(38) } else { Color32::from_white_alpha(22) },
                );
                yt_icon(ui, sh_r.center(), 20.0, "bytes://yt-icons/share.png", include_bytes!("../../assets/yt-icons/share.png"), Color32::WHITE);
                if sh_resp.on_hover_text("Share").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    state.share_target = Some((w.video_id.clone(), false));
                    state.share_open = true;
                }
            };

            let draw_save_btn = |ui: &mut Ui, state: &mut YoutubeState, w: &WatchData| {
                let (bm_r, bm_resp) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::click());
                ui.painter().circle_filled(
                    bm_r.center(),
                    18.0,
                    if bm_resp.hovered() || state.save_dialog.is_some() { Color32::from_white_alpha(38) } else { Color32::from_white_alpha(22) },
                );
                paint_bookmark_icon(ui.painter(), bm_r.center(), state.save_dialog.is_some());
                if bm_resp.on_hover_text("Save").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    let thumb = format!("https://i.ytimg.com/vi/{}/mqdefault.jpg", w.video_id);
                    state.open_save_dialog(w.video_id.clone(), thumb, bm_r.left_bottom(), backend);
                }
            };

            let draw_download_btn = |ui: &mut Ui, state: &mut YoutubeState, w: &WatchData| {
                let (dl_r, dl_resp) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::click());
                ui.painter().circle_filled(
                    dl_r.center(),
                    18.0,
                    if dl_resp.hovered() { Color32::from_white_alpha(38) } else { Color32::from_white_alpha(22) },
                );
                yt_icon(ui, dl_r.center(), 20.0, "bytes://yt-icons/download.png", include_bytes!("../../assets/yt-icons/download.png"), Color32::WHITE);
                if dl_resp.on_hover_text("Download").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    state.start_download(w.video_id.clone(), w.title.clone(), backend);
                }
            };

            let draw_more_btn = |ui: &mut Ui, state: &mut YoutubeState| {
                ui.scope(|ui| {
                    let v = ui.visuals_mut();
                    v.widgets.inactive.weak_bg_fill = Color32::from_white_alpha(22);
                    v.widgets.hovered.weak_bg_fill = Color32::from_white_alpha(36);
                    v.widgets.open.weak_bg_fill = Color32::from_white_alpha(40);
                    v.widgets.inactive.bg_stroke = egui::Stroke::NONE;
                    v.widgets.hovered.bg_stroke = egui::Stroke::NONE;
                    v.widgets.inactive.corner_radius = CornerRadius::same(18);
                    v.widgets.hovered.corner_radius = CornerRadius::same(18);
                    v.widgets.open.corner_radius = CornerRadius::same(18);
                    ui.spacing_mut().button_padding = vec2(10.0, 8.0);
                    ui.menu_button(RichText::new("⋯").size(16.0).color(Color32::WHITE), |ui| {
                        ui.set_min_width(190.0);
                        if ui.button("⧉  Picture-in-Picture (OS PiP)").clicked() {
                            toggle_os_pip(ui.ctx(), state);
                            ui.close();
                        }
                        if ui.selectable_label(state.stats_for_nerds, "Stats for nerds").clicked() {
                            state.stats_for_nerds = !state.stats_for_nerds;
                            ui.close();
                        }
                    });
                });
            };

            ui.horizontal(|ui| {
                if let Some(av) = &w.channel_avatar {
                    let (ar, aresp) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::click());
                    paint_cover_image(ui, av, ar, 20.0);
                    if aresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                        && let Some(cid) = &w.channel_id
                    {
                        *nav = YtNav::Channel(cid.clone());
                    }
                    ui.add_space(10.0);
                }
                ui.vertical(|ui| {
                    if ui.add(egui::Label::new(RichText::new(&w.channel_name).size(15.0).strong().color(Color32::WHITE)).sense(Sense::click())).clicked()
                        && let Some(cid) = &w.channel_id
                    {
                        *nav = YtNav::Channel(cid.clone());
                    }
                    if !w.subscriber_count.is_empty() {
                        ui.label(RichText::new(&w.subscriber_count).size(12.0).color(Color32::from_gray(170)));
                    }
                });
                if let Some(cid) = &w.channel_id {
                    ui.add_space(14.0);
                    let sub_btn = egui::Button::new(
                        RichText::new(if w.subscribed { "Subscribed" } else { "Subscribe" })
                            .strong()
                            .size(13.5)
                            .color(if w.subscribed { Color32::WHITE } else { Color32::BLACK }),
                    )
                    .fill(if w.subscribed { Color32::from_white_alpha(26) } else { Color32::WHITE })
                    .corner_radius(CornerRadius::same(18))
                    .min_size(vec2(98.0, 36.0));
                    if ui.add(sub_btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        backend.request(Req::YtSubscribe { channel_id: cid.clone(), on: !w.subscribed });
                    }
                }
                if !narrow_actions {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        draw_more_btn(ui, state);
                        draw_download_btn(ui, state, &w);
                        draw_save_btn(ui, state, &w);
                        draw_share_btn(ui, state, &w);
                        draw_like_dislike(ui, state, &w);
                    });
                }
            });
            if narrow_actions {
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    draw_like_dislike(ui, state, &w);
                    draw_share_btn(ui, state, &w);
                    draw_save_btn(ui, state, &w);
                    draw_download_btn(ui, state, &w);
                    draw_more_btn(ui, state);
                });
            }

            // YouTube-style full-width dark rounded description box with Views/Date + clickable timestamps
            ui.add_space(10.0);
            let desc_w = ui.available_width();
            egui::Frame::new()
                .fill(Color32::from_white_alpha(14))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.set_min_width((desc_w - 24.0).max(160.0));
                    ui.vertical(|ui| {
                        let meta = [w.views_text.as_str(), w.published_text.as_str()]
                            .into_iter()
                            .filter(|s| !s.is_empty())
                            .collect::<Vec<_>>()
                            .join("  •  ");
                        if !meta.is_empty() {
                            ui.label(RichText::new(meta).strong().color(Color32::WHITE));
                            ui.add_space(4.0);
                        }
                        if !w.description.is_empty() {
                            let lines: Vec<&str> = w.description.lines().collect();
                            let shown = if state.show_desc { lines.len() } else { 3.min(lines.len()) };
                            for line in lines.iter().take(shown) {
                                render_description_line(ui, line, state.player.as_ref());
                            }
                            if lines.len() > 3 {
                                ui.add_space(4.0);
                                let lbl = if state.show_desc { "Show less" } else { "...more" };
                                if ui.add(egui::Label::new(RichText::new(lbl).strong().color(Color32::WHITE)).sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                    state.show_desc = !state.show_desc;
                                }
                            }
                        }
                    });
                });

            // Chapters strip
            if !w.chapters.is_empty() {
                ui.add_space(8.0);
                egui::ScrollArea::horizontal().id_salt("yt-chapters").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for ch in &w.chapters {
                            if ui.button(format!("{} {}", fmt_secs(ch.start_secs), ch.title)).clicked()
                                && let Some(player) = &state.player
                            {
                                let _ = player.seek_abs(ch.start_secs);
                            }
                        }
                    });
                });
            }

            // Native YouTube Comments section (fetched via www.youtube.com/youtubei/v1/next)
            ui.add_space(18.0);
            if state.comments_requested_for.as_deref() != Some(w.video_id.as_str())
                && let Some(tok) = w.comments_token.clone()
            {
                state.comments_requested_for = Some(w.video_id.clone());
                state.comments_loading = true;
                backend.request(Req::YtComments {
                    video_id: w.video_id.clone(),
                    continuation: tok,
                    append: false,
                });
            }

            let hdr = if !state.comments.total_text.is_empty() {
                state.comments.total_text.clone()
            } else if !state.comments.comments.is_empty() {
                format!("{} Comments", state.comments.comments.len())
            } else {
                "Comments".into()
            };
            ui.label(RichText::new(hdr).size(17.5).strong().color(Color32::WHITE));
            ui.add_space(12.0);

            if state.comments_loading && state.comments.comments.is_empty() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new("Loading comments...").weak());
                });
            } else if state.comments.comments.is_empty() {
                ui.label(RichText::new("Comments are unavailable or turned off for this video.").weak());
            } else {
                let mut comment_actions: Vec<String> = Vec::new();
                let mut reply_fetches: Vec<(String, String, bool)> = Vec::new();
                let mut toggle_open: Option<String> = None;

                for idx in 0..state.comments.comments.len() {
                    let cid = state.comments.comments[idx].id.clone();
                    let rtok = state.comments.comments[idx].replies_token.clone();
                    let replies_count = state.comments.comments[idx].replies.clone();
                    let is_open = state.open_replies.contains(&cid);
                    let is_loading_rep = state.loading_replies.contains(&cid);

                    ui.horizontal_top(|ui| {
                        let (av_r, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
                        if let Some(av) = &state.comments.comments[idx].avatar {
                            paint_cover_image(ui, av, av_r, 19.0);
                        } else {
                            ui.painter().circle_filled(av_r.center(), 19.0, Color32::from_gray(45));
                        }
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            {
                                let c = &mut state.comments.comments[idx];
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(&c.author).size(13.0).strong().color(Color32::from_gray(238)));
                                    if !c.published.is_empty() {
                                        ui.label(RichText::new(&c.published).size(12.0).color(Color32::from_gray(155)));
                                    }
                                });
                                ui.add_space(2.0);
                                render_description_line(ui, &c.text, state.player.as_ref());
                                ui.add_space(6.0);
                                // Interactive YouTube comment action bar: Thumbs Up + count, Thumbs Down
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 8.0;
                                    let (lu_r, lu_resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                                    if lu_resp.hovered() {
                                        ui.painter().circle_filled(lu_r.center(), 13.0, Color32::from_white_alpha(20));
                                    }
                                    if c.liked {
                                        yt_icon(ui, lu_r.center(), 17.0, "bytes://yt-icons/thumb_up_filled.png", include_bytes!("../../assets/yt-icons/thumb_up_filled.png"), Color32::WHITE);
                                    } else {
                                        yt_icon(ui, lu_r.center(), 17.0, "bytes://yt-icons/thumb_up.png", include_bytes!("../../assets/yt-icons/thumb_up.png"), Color32::from_gray(205));
                                    }
                                    if lu_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        c.liked = !c.liked;
                                        if c.liked {
                                            c.disliked = false;
                                            if let Some(act) = c.like_action.clone() {
                                                comment_actions.push(act);
                                            }
                                        } else if let Some(act) = c.unlike_action.clone() {
                                            comment_actions.push(act);
                                        }
                                    }
                                    let like_txt = if c.liked && !c.likes_liked.is_empty() {
                                        c.likes_liked.as_str()
                                    } else {
                                        c.likes.as_str()
                                    };
                                    if !like_txt.is_empty() && like_txt != "0" {
                                        ui.label(RichText::new(like_txt).size(12.0).color(if c.liked { Color32::WHITE } else { Color32::from_gray(175) }));
                                    }
                                    let (ld_r, ld_resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                                    if ld_resp.hovered() {
                                        ui.painter().circle_filled(ld_r.center(), 13.0, Color32::from_white_alpha(20));
                                    }
                                    if c.disliked {
                                        yt_icon(ui, ld_r.center(), 17.0, "bytes://yt-icons/thumb_down_filled.png", include_bytes!("../../assets/yt-icons/thumb_down_filled.png"), Color32::WHITE);
                                    } else {
                                        yt_icon(ui, ld_r.center(), 17.0, "bytes://yt-icons/thumb_down.png", include_bytes!("../../assets/yt-icons/thumb_down.png"), Color32::from_gray(205));
                                    }
                                    if ld_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        c.disliked = !c.disliked;
                                        if c.disliked {
                                            c.liked = false;
                                            if let Some(act) = c.dislike_action.clone() {
                                                comment_actions.push(act);
                                            }
                                        } else if let Some(act) = c.undislike_action.clone() {
                                            comment_actions.push(act);
                                        }
                                    }
                                });
                            }
                            if !replies_count.is_empty() && replies_count != "0" {
                                ui.add_space(4.0);
                                let arrow = if is_open { "⌃" } else { "⌄" };
                                let rep_lbl = if replies_count == "1" {
                                    format!("1 reply  {arrow}")
                                } else {
                                    format!("{replies_count} replies  {arrow}")
                                };
                                let btn = egui::Button::new(RichText::new(rep_lbl).size(12.8).strong().color(Color32::from_rgb(62, 166, 255)))
                                    .fill(Color32::TRANSPARENT)
                                    .frame(false);
                                if ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                    toggle_open = Some(cid.clone());
                                    if !is_open && !state.comment_replies.contains_key(&cid)
                                        && let Some(tok) = rtok.clone()
                                    {
                                        reply_fetches.push((cid.clone(), tok, false));
                                    }
                                }
                                if is_open {
                                    ui.add_space(6.0);
                                    if is_loading_rep && state.comment_replies.get(&cid).is_none_or(|p| p.comments.is_empty()) {
                                        ui.horizontal(|ui| {
                                            ui.spinner();
                                            ui.label(RichText::new("Loading replies...").size(12.0).weak());
                                        });
                                    } else if let Some(rep_page) = state.comment_replies.get_mut(&cid) {
                                        for rep in &mut rep_page.comments {
                                            ui.horizontal_top(|ui| {
                                                let (rav_r, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
                                                if let Some(av) = &rep.avatar {
                                                    paint_cover_image(ui, av, rav_r, 13.0);
                                                } else {
                                                    ui.painter().circle_filled(rav_r.center(), 13.0, Color32::from_gray(45));
                                                }
                                                ui.add_space(8.0);
                                                ui.vertical(|ui| {
                                                    ui.horizontal(|ui| {
                                                        ui.label(RichText::new(&rep.author).size(12.5).strong().color(Color32::from_gray(235)));
                                                        if !rep.published.is_empty() {
                                                            ui.label(RichText::new(&rep.published).size(11.5).color(Color32::from_gray(150)));
                                                        }
                                                    });
                                                    render_description_line(ui, &rep.text, state.player.as_ref());
                                                    ui.horizontal(|ui| {
                                                        ui.spacing_mut().item_spacing.x = 6.0;
                                                        let (rlu_r, rlu_resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
                                                        if rlu_resp.hovered() {
                                                            ui.painter().circle_filled(rlu_r.center(), 11.0, Color32::from_white_alpha(20));
                                                        }
                                                        if rep.liked {
                                                            yt_icon(ui, rlu_r.center(), 15.0, "bytes://yt-icons/thumb_up_filled.png", include_bytes!("../../assets/yt-icons/thumb_up_filled.png"), Color32::WHITE);
                                                        } else {
                                                            yt_icon(ui, rlu_r.center(), 15.0, "bytes://yt-icons/thumb_up.png", include_bytes!("../../assets/yt-icons/thumb_up.png"), Color32::from_gray(200));
                                                        }
                                                        if rlu_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                                            rep.liked = !rep.liked;
                                                            if rep.liked {
                                                                rep.disliked = false;
                                                                if let Some(act) = rep.like_action.clone() {
                                                                    comment_actions.push(act);
                                                                }
                                                            } else if let Some(act) = rep.unlike_action.clone() {
                                                                comment_actions.push(act);
                                                            }
                                                        }
                                                        let rlike = if rep.liked && !rep.likes_liked.is_empty() { rep.likes_liked.as_str() } else { rep.likes.as_str() };
                                                        if !rlike.is_empty() && rlike != "0" {
                                                            ui.label(RichText::new(rlike).size(11.5).color(if rep.liked { Color32::WHITE } else { Color32::from_gray(170) }));
                                                        }
                                                        let (rld_r, rld_resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
                                                        if rld_resp.hovered() {
                                                            ui.painter().circle_filled(rld_r.center(), 11.0, Color32::from_white_alpha(20));
                                                        }
                                                        if rep.disliked {
                                                            yt_icon(ui, rld_r.center(), 15.0, "bytes://yt-icons/thumb_down_filled.png", include_bytes!("../../assets/yt-icons/thumb_down_filled.png"), Color32::WHITE);
                                                        } else {
                                                            yt_icon(ui, rld_r.center(), 15.0, "bytes://yt-icons/thumb_down.png", include_bytes!("../../assets/yt-icons/thumb_down.png"), Color32::from_gray(200));
                                                        }
                                                        if rld_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                                            rep.disliked = !rep.disliked;
                                                            if rep.disliked {
                                                                rep.liked = false;
                                                                if let Some(act) = rep.dislike_action.clone() {
                                                                    comment_actions.push(act);
                                                                }
                                                            } else if let Some(act) = rep.undislike_action.clone() {
                                                                comment_actions.push(act);
                                                            }
                                                        }
                                                    });
                                                });
                                            });
                                            ui.add_space(8.0);
                                        }
                                        if let Some(more_tok) = rep_page.continuation.clone() {
                                            if is_loading_rep {
                                                ui.spinner();
                                            } else if ui
                                                .add(egui::Button::new(RichText::new("Show more replies").size(12.2).strong().color(Color32::from_rgb(62, 166, 255))).frame(false))
                                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                                .clicked()
                                            {
                                                reply_fetches.push((cid.clone(), more_tok, true));
                                            }
                                        }
                                    }
                                }
                            }
                        });
                    });
                    ui.add_space(14.0);
                }
                if let Some(cid) = toggle_open
                    && !state.open_replies.remove(&cid)
                {
                    state.open_replies.insert(cid);
                }
                for act in comment_actions {
                    backend.request(Req::YtCommentAction(act));
                }
                for (cid, tok, append) in reply_fetches {
                    state.loading_replies.insert(cid.clone());
                    backend.request(Req::YtCommentReplies { comment_id: cid, continuation: tok, append });
                }
                if let Some(tok) = state.comments.continuation.clone() {
                    if state.comments_loading {
                        ui.spinner();
                    } else if ui
                        .add(
                            egui::Button::new(RichText::new("Show more comments").strong().color(Color32::WHITE))
                                .fill(Color32::from_white_alpha(20))
                                .corner_radius(CornerRadius::same(16)),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        state.comments_loading = true;
                        backend.request(Req::YtComments {
                            video_id: w.video_id.clone(),
                            continuation: tok,
                            append: true,
                        });
                    }
                }
            }
        }
    };

    let draw_up_next = |ui: &mut Ui, state: &mut YoutubeState, nav: &mut YtNav| {
        // Live Chat (active livestreams) & Top Chat Replay (archived livestream VODs)
        if !state.live_chat_closed
            && let Some(tok) = state.live_chat_token.clone()
        {
            let is_live_now = state.plan.as_ref().is_some_and(|p| p.is_live) || state.watch.as_ref().is_some_and(|w| w.is_live);
            let now = ui.input(|i| i.time);
            if now - state.live_chat_last_poll >= 3.5 {
                state.live_chat_last_poll = now;
                if is_live_now {
                    backend.request(Req::YtLiveChat(tok));
                } else {
                    let offset_ms = (state.status.position.max(0.0) * 1000.0) as u64;
                    backend.request(Req::YtLiveChatReplay { continuation: tok, offset_ms });
                }
            }
            egui::Frame::new()
                .fill(Color32::from_rgb(15, 15, 16))
                .stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(28)))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let title = if is_live_now { "Top chat  ⌄" } else { "Top chat replay  ⌄" };
                        ui.label(RichText::new(title).size(15.0).color(Color32::WHITE));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(egui::Button::new(RichText::new("✕").size(14.5).color(Color32::from_gray(205))).frame(false))
                                .on_hover_text("Hide chat")
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                state.live_chat_closed = true;
                            }
                        });
                    });
                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical()
                        .id_salt("yt-live-chat")
                        .min_scrolled_height(380.0)
                        .max_height(420.0)
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            if state.live_chat.is_empty() {
                                ui.add_space(36.0);
                                ui.vertical_centered(|ui| {
                                    ui.spinner();
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new(if is_live_now { "Connecting to live chat..." } else { "Loading chat replay..." })
                                            .size(12.5)
                                            .color(Color32::from_gray(155)),
                                    );
                                });
                                ui.add_space(36.0);
                            } else {
                                for m in &state.live_chat {
                                    if let Some(amt) = &m.superchat_amount {
                                        egui::Frame::new()
                                            .fill(Color32::from_rgb(30, 88, 175))
                                            .corner_radius(CornerRadius::same(8))
                                            .inner_margin(egui::Margin::symmetric(10, 6))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    let (av_r, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
                                                    if let Some(av) = &m.avatar {
                                                        paint_cover_image(ui, av, av_r, 12.0);
                                                    } else {
                                                        ui.painter().circle_filled(av_r.center(), 12.0, Color32::from_gray(60));
                                                    }
                                                    ui.add_space(6.0);
                                                    ui.vertical(|ui| {
                                                        ui.label(RichText::new(format!("{}  •  {amt}", m.author)).size(12.5).strong().color(Color32::WHITE));
                                                        if !m.text.is_empty() {
                                                            ui.label(RichText::new(&m.text).size(12.5).color(Color32::from_gray(245)));
                                                        }
                                                    });
                                                });
                                            });
                                        ui.add_space(6.0);
                                    } else {
                                        ui.horizontal_top(|ui| {
                                            let (av_r, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
                                            if let Some(av) = &m.avatar {
                                                paint_cover_image(ui, av, av_r, 12.0);
                                            } else {
                                                ui.painter().circle_filled(av_r.center(), 12.0, Color32::from_gray(50));
                                            }
                                            ui.add_space(8.0);
                                            let mut job = egui::text::LayoutJob::default();
                                            let author_color = if m.is_owner {
                                                Color32::from_rgb(255, 214, 0)
                                            } else {
                                                Color32::from_gray(165)
                                            };
                                            job.append(
                                                &m.author,
                                                0.0,
                                                egui::TextFormat {
                                                    font_id: egui::FontId::proportional(12.5),
                                                    color: author_color,
                                                    ..Default::default()
                                                },
                                            );
                                            job.append(
                                                "  ",
                                                0.0,
                                                egui::TextFormat {
                                                    font_id: egui::FontId::proportional(12.5),
                                                    color: Color32::TRANSPARENT,
                                                    ..Default::default()
                                                },
                                            );
                                            job.append(
                                                &m.text,
                                                0.0,
                                                egui::TextFormat {
                                                    font_id: egui::FontId::proportional(12.8),
                                                    color: Color32::from_gray(240),
                                                    ..Default::default()
                                                },
                                            );
                                            ui.add(egui::Label::new(job).wrap());
                                        });
                                        ui.add_space(6.0);
                                    }
                                }
                            }
                        });
                    ui.add_space(6.0);
                    egui::Frame::new()
                        .fill(Color32::from_rgb(28, 28, 30))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(egui::Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            let notice = if is_live_now {
                                "Welcome to live chat! Remember to guard your privacy and abide by our community guidelines."
                            } else {
                                "Live chat replay is on. Messages that appeared when the stream was live will show up here."
                            };
                            ui.label(RichText::new(notice).size(11.5).color(Color32::from_gray(175)));
                        });
                });
            ui.add_space(10.0);
        }

        // Playlist queue card (when playing from Liked videos / Watch later / Playlist)
        if state.queue.len() > 1 {
            egui::Frame::group(ui.style()).corner_radius(CornerRadius::same(10)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let qtitle = state.queue_title.as_deref().unwrap_or("Queue");
                    ui.strong(format!("{qtitle} ({}/{})", state.queue_idx + 1, state.queue.len()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Clear").clicked() {
                            state.queue.clear();
                            state.queue_idx = 0;
                            state.queue_title = None;
                        }
                    });
                });
                ui.add_space(4.0);
                egui::ScrollArea::vertical().id_salt("yt-watch-queue").max_height(240.0).show(ui, |ui| {
                    let q_clone = state.queue.clone();
                    for (idx, card) in q_clone.iter().enumerate() {
                        let active = idx == state.queue_idx;
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(if active { "▶" } else { "" }).small().color(Color32::from_rgb(255, 60, 60)));
                            let (trect, tresp) = ui.allocate_exact_size(vec2(96.0, 54.0), Sense::click());
                            paint_cover_image(ui, &card.thumbnail, trect, 5.0);
                            if tresp.clicked() {
                                state.queue_idx = idx;
                                *nav = YtNav::Watch(card.video_id.clone());
                            }
                            ui.vertical(|ui| {
                                let lbl = if active { RichText::new(&card.title).strong().color(Color32::WHITE) } else { RichText::new(&card.title).small() };
                                if ui.add(egui::Label::new(lbl).truncate().sense(Sense::click())).clicked() {
                                    state.queue_idx = idx;
                                    *nav = YtNav::Watch(card.video_id.clone());
                                }
                                ui.label(RichText::new(&card.channel_name).small().weak());
                            });
                        });
                        ui.add_space(4.0);
                    }
                });
            });
            ui.add_space(10.0);
        }

        ui.horizontal(|ui| {
            ui.strong("Up Next");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.checkbox(&mut state.autoplay, "Autoplay");
            });
        });
        ui.add_space(8.0);
        // Inline hover preview in Up Next (tracked frame-wide by finish_hover_frame).
        let allow_up_hover = state.settings.video_previews && state.save_dialog.is_none() && !ui.ctx().any_popup_open();

        if let Some(up_list) = state.watch.as_ref().map(|w| w.up_next.clone()) {
            let row_w = (ui.available_width() - 6.0).max(240.0);
            let thumb_w = (row_w * 0.44).clamp(132.0, 168.0).floor();
            let thumb_h = (thumb_w * 9.0 / 16.0).floor();
            let info_w = (row_w - thumb_w - 8.0 - 26.0).max(80.0);
            for card in &up_list {
                if state.hidden_videos.contains(&card.video_id)
                    || card.channel_id.as_ref().is_some_and(|cid| state.hidden_channels.contains(cid))
                {
                    continue;
                }
                let row_origin = ui.cursor().min;
                let row_rect = Rect::from_min_size(row_origin, vec2(row_w, thumb_h));
                let is_hov = allow_up_hover && ui.rect_contains_pointer(row_rect);
                if is_hov {
                    state.hover_seen_this_frame = Some(card.video_id.clone());
                    let hrect = row_rect.expand2(vec2(5.0, 4.0));
                    ui.painter().rect_filled(hrect, CornerRadius::same(10), Color32::from_rgba_unmultiplied(110, 82, 70, 54));
                    ui.painter().rect_stroke(hrect, CornerRadius::same(10), egui::Stroke::new(1.0, Color32::from_white_alpha(16)), egui::StrokeKind::Inside);
                }
                let is_playing_preview = is_hov
                    && state.hover_loaded_id.as_deref() == Some(card.video_id.as_str())
                    && state.hover_player.is_some();

                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let (trect, tresp) = ui.allocate_exact_size(vec2(thumb_w, thumb_h), Sense::click());
                    paint_cover_image(ui, &card.thumbnail, trect, 8.0);
                    let mut preview_pos: Option<(f64, f64)> = None;
                    if is_playing_preview
                        && let Some(hp) = &state.hover_player
                    {
                        hp.paint(ui, trect, use_opengl);
                        let st = hp.status();
                        if st.position > 1.0 && st.duration > 1.0 {
                            preview_pos = Some((st.position, st.duration));
                        }
                    }
                    // Duration / LIVE badge overlaid in bottom-right of thumbnail
                    let badge = if card.is_live { "LIVE" } else { card.duration_text.as_str() };
                    if !badge.is_empty() {
                        let bg = if card.is_live { Color32::from_rgb(204, 0, 0) } else { Color32::from_black_alpha(205) };
                        let g = ui.painter().layout_no_wrap(badge.to_owned(), egui::FontId::proportional(10.5), Color32::WHITE);
                        let br = Rect::from_min_size(pos2(trect.right() - g.size().x - 12.0, trect.bottom() - g.size().y - 8.0), g.size() + vec2(8.0, 4.0));
                        ui.painter().rect_filled(br, CornerRadius::same(4), bg);
                        ui.painter().galley(br.min + vec2(4.0, 2.0), g, Color32::WHITE);
                    }
                    // Hover Overlay Controls (Quick Actions): Watch later + Add to queue in top-right of thumbnail
                    let mut overlay_clicked = false;
                    if is_hov {
                        let wl_rect = Rect::from_min_size(pos2(trect.right() - 30.0, trect.top() + 5.0), vec2(25.0, 25.0));
                        let q_rect = Rect::from_min_size(pos2(trect.right() - 30.0, trect.top() + 34.0), vec2(25.0, 25.0));
                        let wl_resp = ui.interact(wl_rect, ui.scope_id().with(("up-wl", &card.video_id)), Sense::click());
                        let q_resp = ui.interact(q_rect, ui.scope_id().with(("up-q", &card.video_id)), Sense::click());
                        ui.painter().rect_filled(wl_rect, CornerRadius::same(6), Color32::from_black_alpha(if wl_resp.hovered() { 235 } else { 190 }));
                        yt_icon(ui, wl_rect.center(), 15.0, "bytes://yt-icons/watch_later.png", include_bytes!("../../assets/yt-icons/watch_later.png"), Color32::WHITE);
                        ui.painter().rect_filled(q_rect, CornerRadius::same(6), Color32::from_black_alpha(if q_resp.hovered() { 235 } else { 190 }));
                        super::widgets::icon_at(ui, q_rect.center(), crate::theme::icon::LIST_PLUS, 14.0, Color32::WHITE);
                        if wl_resp.on_hover_text("Watch later").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            overlay_clicked = true;
                            state.last_saved_thumb = Some((card.video_id.clone(), card.thumbnail.clone()));
                            backend.request(Req::YtSaveToPlaylist { playlist_id: "WL".into(), video_id: card.video_id.clone() });
                        }
                        if q_resp.on_hover_text("Add to queue").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            overlay_clicked = true;
                            state.queue.push(card.clone());
                            state.saved_toast = Some("Added to queue".into());
                        }
                    }
                    if !overlay_clicked && tresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        // Seamless click-through: preserve inline preview timestamp when opening
                        if let Some((p, d)) = preview_pos
                            && !state.incognito
                        {
                            state.watch_progress.insert(card.video_id.clone(), (p, d));
                        }
                        state.stop_hover();
                        *nav = YtNav::Watch(card.video_id.clone());
                    }
                    ui.add_space(8.0);
                    ui.allocate_ui(vec2(info_w, thumb_h), |ui| {
                        ui.set_min_width(info_w);
                        ui.set_max_width(info_w);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 3.0;
                            let short_title = truncate_ellipsis(&card.title, 46);
                            let title_resp = ui
                                .add(
                                    egui::Label::new(RichText::new(&short_title).size(13.2).strong().color(Color32::from_gray(242)))
                                        .wrap()
                                        .sense(Sense::click()),
                                )
                                .on_hover_text(&card.title)
                                .on_hover_cursor(egui::CursorIcon::PointingHand);
                            if title_resp.clicked() {
                                if let Some((p, d)) = preview_pos
                                    && !state.incognito
                                {
                                    state.watch_progress.insert(card.video_id.clone(), (p, d));
                                }
                                state.stop_hover();
                                *nav = YtNav::Watch(card.video_id.clone());
                            }
                            if !card.channel_name.is_empty() {
                                let ch_resp = ui.add(
                                    egui::Label::new(RichText::new(&card.channel_name).size(12.0).color(Color32::from_gray(176)))
                                        .truncate()
                                        .sense(Sense::click()),
                                );
                                if let Some(cid) = &card.channel_id
                                    && ch_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                                {
                                    state.stop_hover();
                                    *nav = YtNav::Channel(cid.clone());
                                }
                            }
                            let sub = [card.views_text.as_str(), card.published_text.as_str()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("  •  ");
                            if !sub.is_empty() {
                                ui.add(egui::Label::new(RichText::new(sub).size(11.8).color(Color32::from_gray(162))).truncate());
                            }
                        });
                    });
                    let menu_anchor = pos2(row_rect.right() - 316.0, row_rect.bottom() + 4.0);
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
                        ui.spacing_mut().button_padding = vec2(5.0, 2.0);
                        ui.menu_button(RichText::new("⋮").size(16.0).color(Color32::from_gray(215)), |ui| {
                            ui.set_min_width(210.0);
                            ui.set_max_width(225.0);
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
                ui.add_space(8.0);
            }
        }
    };

    if two_col {
        ui.horizontal_top(|ui| {
            ui.allocate_ui(vec2(left_w, ui.available_height()), |ui| {
                ui.vertical(|ui| draw_left(ui, state, &mut nav));
            });
            ui.add_space(12.0);
            ui.allocate_ui(vec2(right_w, ui.available_height()), |ui| {
                ui.vertical(|ui| draw_up_next(ui, state, &mut nav));
            });
        });
    } else {
        ui.vertical(|ui| {
            draw_left(ui, state, &mut nav);
            ui.add_space(12.0);
            draw_up_next(ui, state, &mut nav);
        });
    }

    nav
}

/// Sleek YouTube-style floating corner Miniplayer (PiP) when navigating away from Watch
/// or scrolling past the video player while a video is active.
pub fn show_mini_player(ctx: &egui::Context, state: &mut YoutubeState, use_opengl: bool) -> YtNav {
    let mut nav = YtNav::None;
    if !state.status.active {
        return nav;
    }
    let Some(vid_id) = state.active_video_id.clone() else { return nav };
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
                        yt_icon(ui, fs_r.center(), 15.0, "bytes://yt-icons/fullscreen.png", include_bytes!("../../assets/yt-icons/fullscreen.png"), Color32::WHITE);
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
                        super::widgets::icon_at(ui, pp_r.center(), pp_glyph, 20.0, Color32::WHITE);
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
                                        super::widgets::icon_at(ui, r.center(), glyph, 14.5, Color32::from_gray(235));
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
                                    yt_icon(ui, bfs_r.center(), 14.5, "bytes://yt-icons/fullscreen.png", include_bytes!("../../assets/yt-icons/fullscreen.png"), Color32::from_gray(235));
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

fn video_grid(ui: &mut Ui, videos: &[VideoCard], state: &mut YoutubeState, backend: &Backend) -> YtNav {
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
                            super::shell::smooth_vgradient(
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
                            yt_icon(ui, wl_rect.center(), 18.0, "bytes://yt-icons/watch_later.png", include_bytes!("../../assets/yt-icons/watch_later.png"), Color32::WHITE);
                            if wl_resp.on_hover_text("Watch later").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                overlay_clicked = true;
                                state.last_saved_thumb = Some((card.video_id.clone(), card.thumbnail.clone()));
                                backend.request(Req::YtSaveToPlaylist { playlist_id: "WL".into(), video_id: card.video_id.clone() });
                            }

                            let q_resp = ui.interact(q_rect, egui::Id::unique(("yt-hover-q", &card.video_id)), Sense::click());
                            ui.painter().circle_filled(q_rect.center(), 15.5, Color32::from_black_alpha(if q_resp.hovered() { 205 } else { 135 }));
                            super::widgets::icon_at(ui, q_rect.center(), crate::theme::icon::LIST_PLUS, 15.0, Color32::WHITE);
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
/// into a clickable blue link that seeks the video directly to that second.
fn render_description_line(ui: &mut Ui, line: &str, player: Option<&VideoPlayer>) {
    if line.is_empty() {
        ui.add_space(4.0);
        return;
    }
    let has_ts = line.split_whitespace().any(|w| parse_timestamp(w).is_some());
    if !has_ts {
        ui.label(line);
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for word in line.split_whitespace() {
            if let Some(secs) = parse_timestamp(word) {
                if ui.add(egui::Label::new(RichText::new(word).color(Color32::from_rgb(62, 166, 255))).sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                    && let Some(p) = player
                {
                    let _ = p.seek_abs(secs);
                }
            } else {
                ui.label(word);
            }
        }
    });
}

fn parse_timestamp(token: &str) -> Option<f64> {
    let clean = token.trim_matches(|c: char| !c.is_ascii_digit() && c != ':');
    let parts: Vec<&str> = clean.split(':').collect();
    match parts.as_slice() {
        [m, s] if s.len() == 2 => {
            let mm: u64 = m.parse().ok()?;
            let ss: u64 = s.parse().ok()?;
            (ss < 60).then_some((mm * 60 + ss) as f64)
        }
        [h, m, s] if m.len() == 2 && s.len() == 2 => {
            let hh: u64 = h.parse().ok()?;
            let mm: u64 = m.parse().ok()?;
            let ss: u64 = s.parse().ok()?;
            (mm < 60 && ss < 60).then_some((hh * 3600 + mm * 60 + ss) as f64)
        }
        _ => None,
    }
}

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
    super::widgets::icon_at(ui, pos2(rect.left() + 16.0, rect.center().y), glyph, 16.0, Color32::from_gray(230));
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
    super::widgets::icon_at(ui, rect.center(), glyph, 16.0, Color32::WHITE);
    resp.on_hover_text(tooltip).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Toggle native Always-on-Top OS Picture-in-Picture window.
/// Edge-to-edge full-screen YouTube video surface (hides sidebar, topbar, description, and Up Next).
/// Press `F`, `Esc`, double-click, or click the exit-fullscreen button to return to the Watch page.
pub fn show_fullscreen(ui: &mut egui::Ui, state: &mut YoutubeState, use_opengl: bool) -> YtNav {
    let mut nav = YtNav::None;
    let ctx = ui.ctx().clone();
    let now = ctx.input(|i| i.time);

    let typing = ctx.egui_wants_keyboard_input();
    if ctx.input(|i| i.key_pressed(egui::Key::Escape) || (!typing && i.key_pressed(egui::Key::F))) {
        state.settings_menu = SettingsMenu::Closed;
        return YtNav::ToggleFullscreen;
    }

    // Full YouTube playback shortcuts in fullscreen
    if !typing
        && let Some(player) = &state.player
    {
        let dur = state.status.duration;
        let mut osd_msg: Option<String> = None;
        let mut toggled_play: Option<bool> = None;
        let mut toggle_cc = false;
        ctx.input(|i| {
            let shift = i.modifiers.shift;
            if i.key_pressed(egui::Key::Space) || i.key_pressed(egui::Key::K) {
                let _ = player.toggle_pause();
                toggled_play = Some(state.status.paused);
            }
            if i.key_pressed(egui::Key::J) {
                let _ = player.seek_rel(-10.0);
                osd_msg = Some("⏪ -10s".into());
            } else if i.key_pressed(egui::Key::ArrowLeft) {
                let _ = player.seek_rel(-5.0);
                osd_msg = Some("⏪ -5s".into());
            }
            if i.key_pressed(egui::Key::L) {
                let _ = player.seek_rel(10.0);
                osd_msg = Some("⏩ +10s".into());
            } else if i.key_pressed(egui::Key::ArrowRight) {
                let _ = player.seek_rel(5.0);
                osd_msg = Some("⏩ +5s".into());
            }
            for (digit, key) in [
                (0, egui::Key::Num0), (1, egui::Key::Num1), (2, egui::Key::Num2),
                (3, egui::Key::Num3), (4, egui::Key::Num4), (5, egui::Key::Num5),
                (6, egui::Key::Num6), (7, egui::Key::Num7), (8, egui::Key::Num8),
                (9, egui::Key::Num9),
            ] {
                if i.key_pressed(key) && dur > 1.0 {
                    let target = dur * (digit as f64 * 0.1);
                    let _ = player.seek_abs(target);
                    osd_msg = Some(format!("{}%  ({})", digit * 10, fmt_secs(target)));
                }
            }
            if i.key_pressed(egui::Key::Comma) {
                if shift {
                    let next = (state.status.speed - 0.25).clamp(0.25, 2.0);
                    let _ = player.set_speed(next);
                    osd_msg = Some(format!("{next:.2}x"));
                } else {
                    let _ = player.frame_back_step();
                    osd_msg = Some("◀ Frame".into());
                }
            }
            if i.key_pressed(egui::Key::Period) {
                if shift {
                    let next = (state.status.speed + 0.25).clamp(0.25, 2.0);
                    let _ = player.set_speed(next);
                    osd_msg = Some(format!("{next:.2}x"));
                } else {
                    let _ = player.frame_step();
                    osd_msg = Some("Frame ▶".into());
                }
            }
            if i.key_pressed(egui::Key::X) {
                let next = if (state.status.speed - 2.0).abs() < 0.05 { 1.0 } else { 2.0 };
                let _ = player.set_speed(next);
                osd_msg = Some(if next > 1.5 { "2x".into() } else { "1x (Normal)".into() });
            }
            if i.key_pressed(egui::Key::ArrowUp) {
                let v = (state.status.volume + 5.0).clamp(0.0, 100.0);
                let _ = player.set_volume(v);
                osd_msg = Some(format!("🔊 {}%", v.round() as i32));
            } else if i.key_pressed(egui::Key::ArrowDown) {
                let v = (state.status.volume - 5.0).clamp(0.0, 100.0);
                let _ = player.set_volume(v);
                osd_msg = Some(format!("🔊 {}%", v.round() as i32));
            }
            if i.key_pressed(egui::Key::M) {
                let next = !state.status.muted;
                let _ = player.set_muted(next);
                osd_msg = Some(if next { "🔇 Muted".into() } else { "🔊 Unmuted".into() });
            }
            if i.key_pressed(egui::Key::C) {
                toggle_cc = true;
            }
        });
        if toggle_cc
            && let Some(plan) = state.plan.clone()
            && !plan.captions.is_empty()
        {
            if state.active_caption_idx.is_some() {
                state.active_caption_idx = None;
                let _ = player.set_subtitle(None);
                osd_msg = Some("CC Off".into());
            } else {
                state.active_caption_idx = Some(0);
                let c = &plan.captions[0];
                let _ = player.add_subtitle(&c.url, &c.name, &c.lang_code);
                osd_msg = Some(format!("CC: {}", c.name));
            }
        }
        if let Some(now_playing) = toggled_play {
            state.center_anim = Some((now_playing, now));
        }
        if let Some(m) = osd_msg {
            state.show_osd(m, now);
        }
    }

    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(Color32::BLACK))
        .show(ui, |ui| {
            let rect = ui.max_rect().intersect(ctx.content_rect());
            if !rect.is_positive() {
                return;
            }
            let resp = ui.interact(rect, egui::Id::unique("yt-fullscreen-video"), Sense::click());
            if let Some(player) = &state.player {
                player.paint(ui, rect, use_opengl);
            }

            // Centered Play/Pause ripple animation
            if let Some((is_play, started)) = state.center_anim {
                let t = ((now - started) / 0.45) as f32;
                if (0.0..1.0).contains(&t) {
                    let ease = 1.0 - (1.0 - t).powi(2);
                    let r = 30.0 + ease * 24.0;
                    let alpha = (1.0 - t).clamp(0.0, 1.0);
                    ui.painter().circle_filled(rect.center(), r, Color32::from_black_alpha((175.0 * alpha) as u8));
                    let glyph = if is_play { crate::theme::icon::PLAY } else { crate::theme::icon::PAUSE };
                    super::widgets::icon_at(ui, rect.center(), glyph, 28.0 + ease * 10.0, Color32::from_white_alpha((255.0 * alpha) as u8));
                    ui.ctx().request_repaint();
                } else if t >= 1.0 {
                    state.center_anim = None;
                }
            }

            // Floating OSD badge
            if let Some((msg, until)) = &state.osd {
                let rem = *until - now;
                if rem > 0.0 {
                    let alpha = (rem / 0.25).clamp(0.0, 1.0) as f32;
                    let galley = ui.painter().layout_no_wrap(msg.clone(), egui::FontId::proportional(16.0), Color32::WHITE);
                    let pill_r = Rect::from_center_size(pos2(rect.center().x, rect.top() + 56.0), galley.size() + vec2(28.0, 14.0));
                    ui.painter().rect_filled(pill_r, CornerRadius::same(18), Color32::from_black_alpha((185.0 * alpha) as u8));
                    ui.painter().galley(pill_r.min + vec2(14.0, 7.0), galley, Color32::from_white_alpha((255.0 * alpha) as u8));
                    ui.ctx().request_repaint();
                } else {
                    state.osd = None;
                }
            }

            let mut overlay_interacted = false;
            let show_controls = ui.rect_contains_pointer(rect) || state.status.paused || state.settings_menu != SettingsMenu::Closed;
            if show_controls {
                let status = state.status.clone();
                let dur = status.duration.max(1.0);
                let mut pos = status.position.clamp(0.0, dur);
                let is_live = state.plan.as_ref().is_some_and(|p| p.is_live) || state.watch.as_ref().is_some_and(|w| w.is_live);

                // Top title fade + title
                if let Some(title) = state.watch.as_ref().map(|w| w.title.as_str()).filter(|s| !s.is_empty()) {
                    super::shell::smooth_vgradient(
                        ui.painter(),
                        Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + 80.0)),
                        Color32::from_black_alpha(180),
                        Color32::TRANSPARENT,
                    );
                    ui.painter().text(
                        pos2(rect.left() + 20.0, rect.top() + 28.0),
                        Align2::LEFT_CENTER,
                        title,
                        egui::FontId::proportional(17.0),
                        Color32::WHITE,
                    );
                }

                // Bottom fade gradient
                super::shell::smooth_vgradient(
                    ui.painter(),
                    Rect::from_min_max(pos2(rect.left(), rect.bottom() - 108.0), rect.right_bottom()),
                    Color32::TRANSPARENT,
                    Color32::from_black_alpha(215),
                );

                // Full-width red seekbar
                let bar_rect = Rect::from_min_max(pos2(rect.left() + 18.0, rect.bottom() - 68.0), pos2(rect.right() - 18.0, rect.bottom() - 50.0));
                let bar_resp = ui.interact(bar_rect, egui::Id::unique("yt-fs-seek"), Sense::click_and_drag());
                let bar_hot = bar_resp.hovered() || bar_resp.dragged();
                let half_h = if bar_hot { 3.0 } else { 2.0 };
                let cy = bar_rect.center().y;
                let track = Rect::from_min_max(pos2(bar_rect.left(), cy - half_h), pos2(bar_rect.right(), cy + half_h));
                ui.painter().rect_filled(track, CornerRadius::same(2), Color32::from_white_alpha(80));
                for seg in &state.sponsor_segments {
                    let x0 = track.left() + ((seg.start / dur).clamp(0.0, 1.0) as f32) * track.width();
                    let x1 = track.left() + ((seg.end / dur).clamp(0.0, 1.0) as f32) * track.width();
                    ui.painter().rect_filled(Rect::from_min_max(pos2(x0, track.top()), pos2(x1, track.bottom())), CornerRadius::same(1), Color32::from_rgb(0, 212, 0));
                }
                let frac = if is_live { 1.0 } else { (pos / dur).clamp(0.0, 1.0) as f32 };
                let played_x = track.left() + frac * track.width();
                ui.painter().rect_filled(Rect::from_min_max(track.left_top(), pos2(played_x, track.bottom())), CornerRadius::same(2), Color32::from_rgb(255, 20, 45));
                if !is_live {
                    ui.painter().circle_filled(pos2(played_x, cy), if bar_hot { 7.0 } else { 5.0 }, Color32::from_rgb(255, 20, 45));
                    if bar_hot
                        && let Some(ptr) = bar_resp.hover_pos()
                    {
                        let hover_sec = ((ptr.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0) as f64 * dur;
                        let tip = fmt_secs(hover_sec);
                        let cx = ptr.x.clamp(track.left() + 84.0, track.right() - 84.0);
                        if let Some(spec) = state.plan.as_ref().and_then(|p| p.storyboard_spec.as_deref()) {
                            paint_storyboard_preview(ui, spec, hover_sec, dur, pos2(cx, track.top() - 8.0), &tip);
                        }
                    }
                    if (bar_resp.clicked() || bar_resp.dragged())
                        && let Some(ptr) = bar_resp.interact_pointer_pos()
                        && let Some(player) = &state.player
                    {
                        overlay_interacted = true;
                        let target = ((ptr.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0) as f64 * dur;
                        pos = target;
                        let _ = player.seek_abs(target);
                    }
                }

                // Controls row
                let ctrl_rect = Rect::from_min_max(pos2(rect.left() + 18.0, rect.bottom() - 48.0), pos2(rect.right() - 18.0, rect.bottom() - 10.0));
                if ui.rect_contains_pointer(ctrl_rect) {
                    overlay_interacted = true;
                }
                let mut cui = ui.new_child(egui::UiBuilder::new().max_rect(ctrl_rect));
                cui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    if let Some(player) = &state.player {
                        let pp = if status.paused { crate::theme::icon::PLAY } else { crate::theme::icon::PAUSE };
                        if circle_overlay_btn(ui, pp, if status.paused { "Play (K)" } else { "Pause (K)" }).clicked() {
                            overlay_interacted = true;
                            let _ = player.toggle_pause();
                        }
                        let vol_g = if status.muted || status.volume <= 0.1 { crate::theme::icon::VOLUME_X } else { crate::theme::icon::VOLUME_2 };
                        if circle_overlay_btn(ui, vol_g, "Mute (M)").clicked() {
                            overlay_interacted = true;
                            let _ = player.set_muted(!status.muted);
                        }
                        egui::Frame::new()
                            .fill(Color32::from_black_alpha(140))
                            .corner_radius(CornerRadius::same(19))
                            .inner_margin(egui::Margin::symmetric(14, 9))
                            .show(ui, |ui| {
                                let tstr = if is_live { "● LIVE".into() } else { format!("{} / {}", fmt_secs(pos), fmt_secs(status.duration)) };
                                ui.label(RichText::new(tstr).size(13.0).color(Color32::WHITE));
                            });
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::Frame::new()
                            .fill(Color32::from_black_alpha(140))
                            .corner_radius(CornerRadius::same(19))
                            .inner_margin(egui::Margin::symmetric(12, 5))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 10.0;
                                    let (ex_r, ex_resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                                    if ex_resp.hovered() {
                                        ui.painter().circle_filled(ex_r.center(), 14.0, Color32::from_white_alpha(24));
                                    }
                                    yt_icon(ui, ex_r.center(), 20.0, "bytes://yt-icons/fullscreen_exit.png", include_bytes!("../../assets/yt-icons/fullscreen_exit.png"), Color32::WHITE);
                                    if ex_resp.on_hover_text("Exit full screen (f)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        overlay_interacted = true;
                                        state.settings_menu = SettingsMenu::Closed;
                                        nav = YtNav::ToggleFullscreen;
                                    }
                                    let (sg_r, sg_resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                                    if sg_resp.hovered() || state.settings_menu != SettingsMenu::Closed {
                                        ui.painter().circle_filled(sg_r.center(), 14.0, Color32::from_white_alpha(28));
                                    }
                                    yt_icon(ui, sg_r.center(), 20.0, "bytes://yt-icons/settings.png", include_bytes!("../../assets/yt-icons/settings.png"), Color32::WHITE);
                                    if sg_resp.on_hover_text("Settings").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        overlay_interacted = true;
                                        state.settings_menu = if state.settings_menu == SettingsMenu::Closed { SettingsMenu::Main } else { SettingsMenu::Closed };
                                    }
                                    if let Some(plan) = state.plan.clone()
                                        && !plan.captions.is_empty()
                                        && let Some(player) = &state.player
                                    {
                                        let cc_on = state.active_caption_idx.is_some();
                                        let (cc_r, cc_resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                                        paint_yt_cc_icon(ui.painter(), cc_r.center(), cc_on);
                                        if cc_resp.on_hover_text("Subtitles/closed captions (c)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                            overlay_interacted = true;
                                            if cc_on {
                                                state.active_caption_idx = None;
                                                let _ = player.set_subtitle(None);
                                            } else {
                                                state.active_caption_idx = Some(0);
                                                let c = &plan.captions[0];
                                                let _ = player.add_subtitle(&c.url, &c.name, &c.lang_code);
                                            }
                                        }
                                    }
                                });
                            });
                    });
                });

                if state.settings_menu != SettingsMenu::Closed && show_watch_settings_panel(ui, rect, state, pos, now) {
                    overlay_interacted = true;
                }
            }

            if !overlay_interacted
                && let Some(player) = &state.player
            {
                if resp.double_clicked() {
                    state.settings_menu = SettingsMenu::Closed;
                    nav = YtNav::ToggleFullscreen;
                } else if resp.clicked() {
                    if state.settings_menu != SettingsMenu::Closed {
                        state.settings_menu = SettingsMenu::Closed;
                    } else {
                        let now_playing = state.status.paused;
                        let _ = player.toggle_pause();
                        state.center_anim = Some((now_playing, now));
                    }
                }
            }
        });

    nav
}

/// Toggle OS-level Always-on-Top Picture-in-Picture window mode.
/// Properly un-maximizes, lowers `MinInnerSize` (otherwise the WM clamps the PiP window to
/// `crate::MIN_SIZE`), removes window decorations, and restores everything cleanly on exit.
pub fn toggle_os_pip(ctx: &egui::Context, state: &mut YoutubeState) {
    state.os_pip = !state.os_pip;
    if state.os_pip {
        state.pre_pip_size = Some(ctx.content_rect().size());
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(vec2(240.0, 135.0)));
        ctx.send_viewport_cmd(egui::ViewportCommand::MaxInnerSize(vec2(1280.0, 720.0)));
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(egui::WindowLevel::AlwaysOnTop));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(480.0, 270.0)));
    } else {
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(egui::WindowLevel::Normal));
        ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(!super::titlebar::custom()));
        ctx.send_viewport_cmd(egui::ViewportCommand::MaxInnerSize(Vec2::INFINITY));
        ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(Vec2::from(crate::MIN_SIZE)));
        if let Some(sz) = state.pre_pip_size.take() {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(sz));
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
                super::shell::smooth_vgradient(
                    ui.painter(),
                    Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + 56.0)),
                    Color32::from_black_alpha(180),
                    Color32::TRANSPARENT,
                );
                super::shell::smooth_vgradient(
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
                super::widgets::icon_at(ui, close_rect.center(), crate::theme::icon::X, 13.0, Color32::WHITE);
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
                    super::widgets::icon_at(ui, back_r.center(), crate::theme::icon::SKIP_BACK, 16.0, Color32::WHITE);
                    if br.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        control_clicked = true;
                        let _ = player.seek_rel(-10.0);
                    }

                    let pr = ui.interact(play_r, egui::Id::unique("yt-pip-play"), Sense::click());
                    ui.painter().circle_filled(play_r.center(), 23.0, if pr.hovered() { Color32::from_black_alpha(215) } else { Color32::from_black_alpha(150) });
                    let pp = if status.paused { crate::theme::icon::PLAY } else { crate::theme::icon::PAUSE };
                    super::widgets::icon_at(ui, play_r.center(), pp, 22.0, Color32::WHITE);
                    if pr.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        control_clicked = true;
                        let _ = player.toggle_pause();
                    }

                    let fr = ui.interact(fwd_r, egui::Id::unique("yt-pip-fwd"), Sense::click());
                    ui.painter().circle_filled(fwd_r.center(), 18.0, if fr.hovered() { Color32::from_black_alpha(200) } else { Color32::from_black_alpha(135) });
                    super::widgets::icon_at(ui, fwd_r.center(), crate::theme::icon::SKIP_FORWARD, 16.0, Color32::WHITE);
                    if fr.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        control_clicked = true;
                        let _ = player.seek_rel(10.0);
                    }

                    // Bottom bar: Mute + Timestamp + interactive red seekbar
                    let mute_r = Rect::from_min_size(pos2(rect.left() + 10.0, rect.bottom() - 36.0), vec2(26.0, 22.0));
                    let mr = ui.interact(mute_r, egui::Id::unique("yt-pip-mute"), Sense::click());
                    let mg = if status.muted { crate::theme::icon::VOLUME_X } else { crate::theme::icon::VOLUME_2 };
                    super::widgets::icon_at(ui, mute_r.center(), mg, 15.0, Color32::WHITE);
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

/// Dedicated YouTube Shorts Player matching real YouTube:
/// - Adaptive aspect ratio: slim 9:16 puts channel/subscribe/title to the bottom-left
///   outside the video; wider/square Shorts expand to match video aspect and overlay details.
/// - Top frosted circular Play/Pause, Mute/Volume, and `⋮` Playback Settings (Quality, Speed,
///   Captions, Download, Open in Watch).
/// - Bottom thin red interactive seek bar.
/// - Adjacent circular action rail (Like + count, Comments toggle, Share, Dislike + count).
/// - Far-right vertically centered Up/Down navigation arrows.
pub fn show_shorts_player(ui: &mut Ui, state: &mut YoutubeState, backend: &Backend, use_opengl: bool) -> YtNav {
    let mut nav = YtNav::None;
    if state.shorts.videos.is_empty() {
        if state.loading_feed {
            skeleton_grid(ui, 1);
        } else {
            ui.label("No Shorts found.");
        }
        return nav;
    }

    let total = state.shorts.videos.len();
    if state.shorts_idx >= total {
        state.shorts_idx = 0;
    }

    // Keyboard shortcuts & debounced mouse-wheel scroll switch Shorts (real YouTube behavior).
    let now_s = ui.input(|i| i.time);
    if !ui.ctx().egui_wants_keyboard_input() {
        ui.input(|i| {
            let wheel_y = i.smooth_scroll_delta.y;
            if now_s - state.shorts_last_wheel > 0.35 && !state.shorts_comments_open {
                if wheel_y < -28.0 && state.shorts_idx + 1 < total {
                    state.shorts_idx += 1;
                    state.shorts_last_wheel = now_s;
                } else if wheel_y > 28.0 && state.shorts_idx > 0 {
                    state.shorts_idx -= 1;
                    state.shorts_last_wheel = now_s;
                }
            }
            if i.key_pressed(egui::Key::ArrowDown) && state.shorts_idx + 1 < total {
                state.shorts_idx += 1;
            } else if i.key_pressed(egui::Key::ArrowUp) && state.shorts_idx > 0 {
                state.shorts_idx -= 1;
            }
            if let Some(player) = &state.player {
                if i.key_pressed(egui::Key::Space) || i.key_pressed(egui::Key::K) {
                    let _ = player.toggle_pause();
                }
                if i.key_pressed(egui::Key::M) {
                    let _ = player.set_muted(!state.status.muted);
                }
            }
            if i.key_pressed(egui::Key::C) {
                state.shorts_comments_open = !state.shorts_comments_open;
            }
        });
    }

    let current = state.shorts.videos[state.shorts_idx].clone();
    if state.active_video_id.as_deref() != Some(current.video_id.as_str()) {
        state.open_watch(&current.video_id, backend);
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
    let is_slim = aspect <= 0.72;

    let avail_w = ui.available_width();
    let avail_h = (ui.ctx().content_rect().height() - 108.0).clamp(440.0, 760.0);
    let vid_h = avail_h;
    // Always reserve enough room on the right for BOTH the action column (70px)
    // and the far-right Up/Down navigation arrows (56px) + gaps so they never collide.
    let right_gutter = 160.0;
    let max_vid_w = (avail_w - right_gutter - if is_slim { 220.0 } else { 20.0 }).max(240.0);
    let vid_w = (vid_h * aspect).clamp(240.0, max_vid_w);

    let full_rect = Rect::from_min_size(ui.cursor().min, vec2(avail_w, vid_h));
    let _ = ui.allocate_exact_size(vec2(avail_w, vid_h), Sense::hover());

    // Center the video within the usable area left of the right gutter.
    let usable_right = full_rect.right() - right_gutter;
    let center_x = (full_rect.left() + usable_right) * 0.5;
    let vid_x = (center_x - vid_w * 0.5).clamp(full_rect.left() + 8.0, (usable_right - vid_w).max(full_rect.left() + 8.0));
    let vid_rect = Rect::from_min_size(pos2(vid_x, full_rect.top()), vec2(vid_w, vid_h));
    let vid_resp = ui.interact(vid_rect, egui::Id::unique("yt-shorts-surface"), Sense::click());

    // Draw video surface
    ui.painter().rect_filled(vid_rect, CornerRadius::same(14), Color32::BLACK);
    if let Some(player) = &state.player {
        player.paint(ui, vid_rect, use_opengl);
        if vid_resp.clicked() {
            let _ = player.toggle_pause();
        }
    }

    // ---- Top frosted circular controls inside video: Play/Pause, Mute + Volume slider, and `⋮` menu
    let top_bar_rect = Rect::from_min_size(vid_rect.min + vec2(12.0, 12.0), vec2(vid_w - 24.0, 40.0));
    let mut top_ui = ui.new_child(egui::UiBuilder::new().max_rect(top_bar_rect));
    top_ui.horizontal(|ui| {
        if let Some(player) = &state.player {
            let pp = if state.status.paused { crate::theme::icon::PLAY } else { crate::theme::icon::PAUSE };
            if circle_overlay_btn(ui, pp, if state.status.paused { "Play (K)" } else { "Pause (K)" }).clicked() {
                let _ = player.toggle_pause();
            }
            ui.add_space(6.0);
            // Compact frosted circular Mute button that expands a thin white slider on hover (like YouTube Shorts)
            let vol = state.status.volume;
            let vol_w = if state.volume_expanded { 114.0 } else { 38.0 };
            let (vol_rect, _) = ui.allocate_exact_size(vec2(vol_w, 38.0), Sense::hover());
            let vol_hovered = ui.rect_contains_pointer(vol_rect.expand(4.0));
            ui.painter().rect_filled(vol_rect, CornerRadius::same(19), Color32::from_black_alpha(135));
            let mute_r = Rect::from_min_size(vol_rect.min, vec2(38.0, 38.0));
            let mute_resp = ui.interact(mute_r, egui::Id::unique("yt-shorts-mute"), Sense::click());
            if state.status.muted || vol <= 0.1 {
                yt_icon(ui, mute_r.center(), 19.0, "bytes://yt-icons/volume_mute.png", include_bytes!("../../assets/yt-icons/volume_mute.png"), Color32::WHITE);
            } else {
                yt_icon(ui, mute_r.center(), 19.0, "bytes://yt-icons/volume_on.png", include_bytes!("../../assets/yt-icons/volume_on.png"), Color32::WHITE);
            }
            if mute_resp.on_hover_text("Mute (m)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                let _ = player.set_muted(!state.status.muted);
            }
            let mut dragging_vol = false;
            if state.volume_expanded {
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
        // Top-right `⋮` Playback Settings menu (matching YouTube Shorts' real 3-dot panel)
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let pos = state.status.position;
            ui.menu_button(RichText::new("⋮").size(18.0).color(Color32::WHITE), |ui| {
                ui.set_min_width(225.0);
                if ui.button("☰  Description").clicked() {
                    state.show_desc = !state.show_desc;
                    ui.close();
                }
                if ui.selectable_label(state.ambient_mode, "☼  Ambient mode").clicked() {
                    state.ambient_mode = !state.ambient_mode;
                }
                ui.menu_button("🔖  Save to playlist", |ui| {
                    if ui.button("Watch later").clicked() {
                        backend.request(Req::YtSaveToPlaylist { playlist_id: "WL".into(), video_id: current.video_id.clone() });
                        ui.close();
                    }
                    if !state.playlists.playlists.is_empty() {
                        ui.separator();
                        for pl in &state.playlists.playlists {
                            if ui.button(&pl.title).clicked() {
                                backend.request(Req::YtSaveToPlaylist { playlist_id: pl.id.clone(), video_id: current.video_id.clone() });
                                ui.close();
                            }
                        }
                    }
                });
                // Captions submenu
                if let Some(plan) = state.plan.clone()
                    && !plan.captions.is_empty()
                    && let Some(player) = &state.player
                {
                    let cc_cur = state
                        .active_caption_idx
                        .and_then(|i| plan.captions.get(i))
                        .map(|c| c.name.as_str())
                        .unwrap_or("Off");
                    ui.menu_button(format!("CC  Captions ({cc_cur})"), |ui| {
                        if ui.selectable_label(state.active_caption_idx.is_none(), "Off").clicked() {
                            state.active_caption_idx = None;
                            let _ = player.set_subtitle(None);
                            ui.close();
                        }
                        for (i, c) in plan.captions.iter().enumerate() {
                            if ui.selectable_label(state.active_caption_idx == Some(i), &c.name).clicked() {
                                state.active_caption_idx = Some(i);
                                let _ = player.add_subtitle(&c.url, &c.name, &c.lang_code);
                                ui.close();
                            }
                        }
                    });
                }
                if ui.button("⛶  Full screen").clicked() {
                    nav = YtNav::ToggleFullscreen;
                    ui.close();
                }
                // Audio Track submenu
                if let Some(plan) = state.plan.clone()
                    && plan.audios.len() > 1
                {
                    let cur_aud = plan.audios.get(state.active_audio_idx).and_then(|a| a.lang.as_deref()).unwrap_or("Original");
                    ui.menu_button(format!("🔊  Audio Track ({cur_aud})"), |ui| {
                        for (i, a) in plan.audios.iter().enumerate() {
                            let lbl = a.lang.as_deref().unwrap_or("Original");
                            if ui.selectable_label(i == state.active_audio_idx, lbl).clicked() {
                                state.active_audio_idx = i;
                                state.start_current_plan(pos);
                                ui.close();
                            }
                        }
                    });
                }
                // Quality submenu
                if let Some(plan) = state.plan.clone()
                    && !plan.videos.is_empty()
                {
                    let cur_lbl = plan.videos.get(state.active_quality_idx).map(|v| v.label.as_str()).unwrap_or("Auto");
                    let cur_q = if state.auto_quality { format!("Auto ({cur_lbl})") } else { cur_lbl.to_owned() };
                    ui.menu_button(format!("⚙  Quality ({cur_q})"), |ui| {
                        let auto_lbl = format!("Auto ({cur_lbl})");
                        if ui.selectable_label(state.auto_quality, auto_lbl).clicked() {
                            state.auto_quality = true;
                            let target = state.auto_target_height();
                            state.active_quality_idx = plan.pick_quality_index(target);
                            let new_lbl = plan.videos.get(state.active_quality_idx).map(|v| v.label.as_str()).unwrap_or("Auto");
                            state.show_osd(format!("Quality: Auto ({new_lbl})"), ui.ctx().input(|i| i.time));
                            state.start_current_plan(pos);
                            ui.close();
                        }
                        for (i, v) in plan.videos.iter().enumerate() {
                            let lbl = format!("{} ({})", v.label, v.codec.label());
                            if ui.selectable_label(!state.auto_quality && i == state.active_quality_idx, lbl).clicked() {
                                state.auto_quality = false;
                                state.active_quality_idx = i;
                                state.preferred_height = v.quality_tier();
                                state.show_osd(format!("Quality: {}", v.label), ui.ctx().input(|i| i.time));
                                state.start_current_plan(pos);
                                ui.close();
                            }
                        }
                    });
                }
                // Playback speed submenu
                if let Some(player) = &state.player {
                    let sp_cur = if (state.status.speed - 1.0).abs() < 0.01 { "Normal".into() } else { format!("{:.2}x", state.status.speed) };
                    ui.menu_button(format!("⏱  Playback speed ({sp_cur})"), |ui| {
                        for sp in [0.5_f64, 0.75, 1.0, 1.25, 1.5, 2.0] {
                            let lbl = if (sp - 1.0).abs() < 0.01 { "Normal".into() } else { format!("{sp}x") };
                            if ui.selectable_label((state.status.speed - sp).abs() < 0.01, lbl).clicked() {
                                let _ = player.set_speed(sp);
                                ui.close();
                            }
                        }
                    });
                }
                ui.separator();
                if ui.button("⬇  Download Short").clicked() {
                    state.start_download(current.video_id.clone(), current.title.clone(), backend);
                    ui.close();
                }
                if ui.button("↗  Open in full Watch page").clicked() {
                    nav = YtNav::Watch(current.video_id.clone());
                    ui.close();
                }
            });
        });
    });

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
    if (seek_resp.clicked() || seek_resp.dragged())
        && let Some(ptr) = seek_resp.interact_pointer_pos()
        && let Some(player) = &state.player
    {
        let target = ((ptr.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0) as f64 * dur;
        let _ = player.seek_abs(target);
    }

    // ---- Channel, Subscribe & Title details:
    // Slim 9:16 → placed OUTSIDE to the bottom-left of the video;
    // Wide / Square → overlaid cleanly at the bottom-left inside the video.
    let details_rect = if is_slim && (vid_rect.left() - full_rect.left()) >= 210.0 {
        Rect::from_min_max(
            pos2(full_rect.left() + 12.0, vid_rect.bottom() - 115.0),
            pos2(vid_rect.left() - 16.0, vid_rect.bottom() - 8.0),
        )
    } else {
        let r = Rect::from_min_max(
            pos2(vid_rect.left() + 14.0, vid_rect.bottom() - 110.0),
            pos2(vid_rect.right() - 14.0, vid_rect.bottom() - 14.0),
        );
        ui.painter().rect_filled(r, CornerRadius::same(8), Color32::from_black_alpha(120));
        r.shrink(8.0)
    };
    let watch_info = state.watch.clone();
    let mut det_ui = ui.new_child(egui::UiBuilder::new().max_rect(details_rect));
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
            if !cname.is_empty()
                && ui.add(egui::Label::new(RichText::new(cname).strong().color(Color32::WHITE)).sense(Sense::click())).clicked()
                && let Some(cid) = watch_info.as_ref().and_then(|w| w.channel_id.clone()).or(current.channel_id.clone())
            {
                nav = YtNav::Channel(cid);
            }
            if let Some(w) = &watch_info
                && let Some(cid) = &w.channel_id
            {
                ui.add_space(6.0);
                let sub_btn = egui::Button::new(RichText::new(if w.subscribed { "Subscribed" } else { "Subscribe" }).small().strong().color(if w.subscribed { Color32::WHITE } else { Color32::BLACK }))
                    .fill(if w.subscribed { Color32::from_white_alpha(32) } else { Color32::WHITE })
                    .corner_radius(CornerRadius::same(14));
                if ui.add(sub_btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    backend.request(Req::YtSubscribe { channel_id: cid.clone(), on: !w.subscribed });
                }
            }
        });
        ui.add_space(6.0);
        let title = watch_info
            .as_ref()
            .map(|w| w.title.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(current.title.as_str());
        ui.add(egui::Label::new(RichText::new(title).size(14.5).strong().color(Color32::WHITE)).wrap());
    });

    // ---- Adjacent Right Action Column (70px wide, guaranteed clear of far-right Up/Down arrows)
    let action_x = vid_rect.right() + 14.0;
    let action_rect = Rect::from_min_size(pos2(action_x, (vid_rect.bottom() - 400.0).max(vid_rect.top())), vec2(74.0, 395.0));
    let mut act_ui = ui.new_child(egui::UiBuilder::new().max_rect(action_rect));
    act_ui.vertical_centered(|ui| {
        let liked = watch_info.as_ref().is_some_and(|w| w.liked);
        let disliked = watch_info.as_ref().is_some_and(|w| w.disliked);
        let like_lbl = watch_info.as_ref().map(|w| w.like_count.as_str()).filter(|s| !s.is_empty()).unwrap_or("Like");
        let like_resp = if liked {
            shorts_icon_btn(ui, "bytes://yt-icons/thumb_up_filled.png", include_bytes!("../../assets/yt-icons/thumb_up_filled.png"), like_lbl, true)
        } else {
            shorts_icon_btn(ui, "bytes://yt-icons/thumb_up.png", include_bytes!("../../assets/yt-icons/thumb_up.png"), like_lbl, false)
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
        let dislike_lbl = state.dislikes.filter(|&n| n > 0).map(fmt_compact).unwrap_or_else(|| "Dislike".into());
        let dislike_resp = if disliked {
            shorts_icon_btn(ui, "bytes://yt-icons/thumb_down_filled.png", include_bytes!("../../assets/yt-icons/thumb_down_filled.png"), &dislike_lbl, true)
        } else {
            shorts_icon_btn(ui, "bytes://yt-icons/thumb_down.png", include_bytes!("../../assets/yt-icons/thumb_down.png"), &dislike_lbl, false)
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
        let cmt_resp = shorts_icon_btn(ui, "bytes://yt-icons/comment_filled.png", include_bytes!("../../assets/yt-icons/comment_filled.png"), "Comments", state.shorts_comments_open);
        if cmt_resp.clicked() {
            state.shorts_comments_open = !state.shorts_comments_open;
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
        ui.add(egui::Label::new(RichText::new("Save").size(12.0).color(Color32::from_gray(232))).extend());
        if sv_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            let thumb = format!("https://i.ytimg.com/vi/{}/oar2.jpg", current.video_id);
            state.open_save_dialog(current.video_id.clone(), thumb, sv_r.left_top() - vec2(320.0, 0.0), backend);
        }
        ui.add_space(8.0);
        if shorts_icon_btn(ui, "bytes://yt-icons/share_filled.png", include_bytes!("../../assets/yt-icons/share_filled.png"), "Share", state.share_open).clicked() {
            state.share_target = Some((current.video_id.clone(), true));
            state.share_open = true;
        }
    });

    // Auto-fetch more Shorts when approaching the end of the loaded list.
    if state.shorts_idx + 3 >= total
        && !state.loading_feed
        && let Some(tok) = state.shorts.continuation.clone()
        && state.last_continuation.as_deref() != Some(tok.as_str())
    {
        state.last_continuation = Some(tok.clone());
        state.loading_feed = true;
        backend.request(Req::YtShorts(Some(tok)));
    }

    // ---- Far-right vertically centered Up / Down navigation arrows (direct hit rects, never clipped)
    let up_rect = Rect::from_center_size(pos2(full_rect.right() - 32.0, full_rect.center().y - 32.0), vec2(48.0, 48.0));
    let dn_rect = Rect::from_center_size(pos2(full_rect.right() - 32.0, full_rect.center().y + 32.0), vec2(48.0, 48.0));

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
    if can_up && up_resp.on_hover_text("Previous Short (↑)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        state.shorts_idx = state.shorts_idx.saturating_sub(1);
        let next_id = state.shorts.videos[state.shorts_idx].video_id.clone();
        state.open_watch(&next_id, backend);
        ui.ctx().request_repaint();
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
    if can_dn && dn_resp.on_hover_text("Next Short (↓)").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        state.shorts_idx += 1;
        let next_id = state.shorts.videos[state.shorts_idx].video_id.clone();
        state.open_watch(&next_id, backend);
        ui.ctx().request_repaint();
    }

    // Native YouTube Shorts Comments side panel (floating beside the Short, matching real YouTube)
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
        let panel_w = 340.0_f32.min((full_rect.width() * 0.42).max(260.0));
        let panel_h = (vid_h - 16.0).max(320.0);
        let panel_pos = pos2((full_rect.right() - panel_w - 64.0).max(full_rect.left() + 8.0), full_rect.top() + 8.0);
        egui::Area::new(egui::Id::unique("yt-shorts-comments-panel"))
            .order(egui::Order::Foreground)
            .fixed_pos(panel_pos)
            .constrain(true)
            .show(ui.ctx(), |ui| {
                egui::Frame::NONE
                    .fill(Color32::from_rgb(20, 20, 22))
                    .stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(26)))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(14))
                    .show(ui, |ui| {
                        ui.set_min_size(vec2(panel_w - 28.0, panel_h - 28.0));
                        ui.set_max_size(vec2(panel_w - 28.0, panel_h - 28.0));
                        ui.horizontal(|ui| {
                            let hdr = if !state.comments.total_text.is_empty() {
                                state.comments.total_text.clone()
                            } else if !state.comments.comments.is_empty() {
                                format!("Comments ({})", state.comments.comments.len())
                            } else {
                                "Comments".into()
                            };
                            ui.label(RichText::new(hdr).size(15.5).strong().color(Color32::WHITE));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add(egui::Button::new(RichText::new("✕").size(15.0).color(Color32::from_gray(215))).frame(false))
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
                        egui::ScrollArea::vertical().id_salt("yt-shorts-comments-scroll").show(ui, |ui| {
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
                                            ui.horizontal(|ui| {
                                                ui.label(RichText::new(&c.author).size(12.2).strong().color(Color32::from_gray(235)));
                                                if !c.published.is_empty() {
                                                    ui.label(RichText::new(&c.published).size(11.2).color(Color32::from_gray(150)));
                                                }
                                            });
                                            ui.add(egui::Label::new(RichText::new(&c.text).size(12.8).color(Color32::from_gray(240))).wrap());
                                            ui.add_space(4.0);
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = 6.0;
                                                let (lr, lresp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
                                                if c.liked {
                                                    yt_icon(ui, lr.center(), 15.0, "bytes://yt-icons/thumb_up_filled.png", include_bytes!("../../assets/yt-icons/thumb_up_filled.png"), Color32::WHITE);
                                                } else {
                                                    yt_icon(ui, lr.center(), 15.0, "bytes://yt-icons/thumb_up.png", include_bytes!("../../assets/yt-icons/thumb_up.png"), Color32::from_gray(195));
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
                                if let Some(tok) = state.comments.continuation.clone()
                                    && !state.comments_loading
                                    && ui
                                        .add(egui::Button::new(RichText::new("Show more comments").size(12.5).color(Color32::WHITE)).fill(Color32::from_white_alpha(20)).corner_radius(CornerRadius::same(14)))
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .clicked()
                                {
                                    state.comments_loading = true;
                                    backend.request(Req::YtComments { video_id: vid_id.clone(), continuation: tok, append: true });
                                }
                            }
                        });
                    });
            });
    }

    if state.show_desc
        && let Some(w) = &watch_info
        && !w.description.is_empty()
    {
        ui.add_space(10.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.strong("Description");
            ui.add_space(4.0);
            ui.label(&w.description);
        });
    }

    nav
}

fn circle_overlay_btn(ui: &mut Ui, glyph: char, tooltip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::click());
    let bg = if resp.hovered() { Color32::from_black_alpha(185) } else { Color32::from_black_alpha(130) };
    ui.painter().circle_filled(rect.center(), 19.0, bg);
    super::widgets::icon_at(ui, rect.center(), glyph, 16.0, Color32::WHITE);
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
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Paint YouTube storyboard seek-bar frame preview above `anchor_bottom_center`.
fn paint_storyboard_preview(ui: &Ui, spec: &str, hover_sec: f64, duration: f64, anchor_bottom_center: egui::Pos2, time_label: &str) {
    let mut parts = spec.split('|');
    let Some(base) = parts.next() else { return };
    // Pick the highest-resolution storyboard level (usually the last one).
    let Some(level_str) = parts.next_back() else { return };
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

    let per_sheet = (cols * rows).max(1);
    let sheet = frame_idx / per_sheet;
    let in_sheet = frame_idx % per_sheet;
    let col = in_sheet % cols;
    let row = in_sheet / cols;

    let sheet_name = name_tpl.replace("$M", &sheet.to_string());
    let base_url = base.replace("$L", "2").replace("$N", &sheet_name);
    let sep = if base_url.contains('?') { '&' } else { '?' };
    let url = format!("{base_url}{sep}sigh={sigh}");

    let box_size = vec2(160.0, 90.0);
    let rect = Rect::from_min_size(pos2(anchor_bottom_center.x - box_size.x * 0.5, anchor_bottom_center.y - box_size.y - 20.0), box_size);
    let cr = CornerRadius::same(8);
    ui.painter().rect_filled(rect, cr, Color32::from_rgb(16, 16, 16));
    ui.painter().rect_stroke(rect, cr, egui::Stroke::new(1.5, Color32::WHITE), egui::StrokeKind::Outside);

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

/// Bounded LRU cache of remote YouTube image URIs so `egui_extras` never leaks RAM/VRAM
/// during long infinite-scroll browsing sessions.
fn track_remote_image(ctx: &egui::Context, url: &str) {
    use std::collections::VecDeque;
    use std::sync::{Mutex, OnceLock};
    const MAX_IMAGES: usize = 220;
    if !url.starts_with("http") {
        return;
    }
    static LRU: OnceLock<Mutex<VecDeque<String>>> = OnceLock::new();
    let lock = LRU.get_or_init(|| Mutex::new(VecDeque::with_capacity(MAX_IMAGES + 8)));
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
    while q.len() > MAX_IMAGES {
        if let Some(oldest) = q.pop_front() {
            ctx.forget_image(&oldest);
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
    if let Ok(egui::load::TexturePoll::Ready { texture }) = egui::Image::from_uri(url).load_for_size(ui.ctx(), rect.size()) {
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

/// YouTube-style 9:16 vertical Shorts shelf shown inline on the Home tab.
fn shorts_shelf(ui: &mut Ui, shorts: &[VideoCard], state: &mut YoutubeState, backend: &Backend) -> YtNav {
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
        yt_icon(ui, ir.center(), 22.0, "bytes://yt-icons/shorts_filled.png", include_bytes!("../../assets/yt-icons/shorts_filled.png"), Color32::from_rgb(255, 0, 51));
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

/// YouTube-style floating `Save to...` playlist popover:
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

/// Draw YouTube's solid white speaker icon with bold `×` (muted) or curved sound waves (unmuted).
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

/// YouTube's in-player floating translucent dark-glass Settings panel (Main + sub-views).
/// Returns `true` if the pointer is inside or interacted with the panel.
fn show_watch_settings_panel(ui: &mut Ui, vid_rect: Rect, state: &mut YoutubeState, pos: f64, now: f64) -> bool {
    let panel_w = 278.0;
    let panel_h: f32 = match state.settings_menu {
        SettingsMenu::Main => 286.0_f32,
        SettingsMenu::SleepTimer => 270.0,
        SettingsMenu::Speed => 270.0,
        SettingsMenu::Quality => 270.0,
        SettingsMenu::Subtitles | SettingsMenu::AudioTrack => 210.0,
        SettingsMenu::Closed => return false,
    }
    .min((vid_rect.height() - 80.0).max(160.0));

    let panel_rect = Rect::from_min_size(
        pos2((vid_rect.right() - panel_w - 12.0).max(vid_rect.left() + 8.0), (vid_rect.bottom() - panel_h - 62.0).max(vid_rect.top() + 8.0)),
        vec2(panel_w, panel_h),
    );
    let status = state.status.clone();

    let toggle_row = |ui: &mut Ui, icon_txt: &str, label: &str, on: bool| -> bool {
        let w = ui.available_width();
        let (r, resp) = ui.allocate_exact_size(vec2(w, 34.0), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(8), Color32::from_white_alpha(20));
        }
        ui.painter().text(pos2(r.left() + 14.0, r.center().y), Align2::CENTER_CENTER, icon_txt, egui::FontId::proportional(14.0), Color32::from_gray(235));
        ui.painter().text(pos2(r.left() + 34.0, r.center().y), Align2::LEFT_CENTER, label, egui::FontId::proportional(13.0), Color32::WHITE);
        let sw = Rect::from_center_size(pos2(r.right() - 22.0, r.center().y), vec2(32.0, 17.0));
        ui.painter().rect_filled(sw, CornerRadius::same(9), if on { Color32::from_white_alpha(150) } else { Color32::from_white_alpha(55) });
        let kx = if on { sw.right() - 8.5 } else { sw.left() + 8.5 };
        ui.painter().circle_filled(pos2(kx, sw.center().y), 7.0, Color32::WHITE);
        resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
    };

    let nav_row = |ui: &mut Ui, icon_txt: &str, label: &str, value: &str| -> bool {
        let w = ui.available_width();
        let (r, resp) = ui.allocate_exact_size(vec2(w, 34.0), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(8), Color32::from_white_alpha(20));
        }
        ui.painter().text(pos2(r.left() + 14.0, r.center().y), Align2::CENTER_CENTER, icon_txt, egui::FontId::proportional(14.0), Color32::from_gray(235));
        ui.painter().text(pos2(r.left() + 34.0, r.center().y), Align2::LEFT_CENTER, label, egui::FontId::proportional(13.0), Color32::WHITE);
        ui.painter().text(pos2(r.right() - 20.0, r.center().y), Align2::RIGHT_CENTER, value, egui::FontId::proportional(12.5), Color32::from_gray(195));
        ui.painter().text(pos2(r.right() - 9.0, r.center().y), Align2::CENTER_CENTER, "›", egui::FontId::proportional(15.0), Color32::from_gray(195));
        resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
    };

    let sub_header = |ui: &mut Ui, title: &str| -> bool {
        let w = ui.available_width();
        let (r, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(8), Color32::from_white_alpha(18));
        }
        ui.painter().text(pos2(r.left() + 12.0, r.center().y), Align2::CENTER_CENTER, "‹", egui::FontId::proportional(18.0), Color32::WHITE);
        ui.painter().text(pos2(r.left() + 30.0, r.center().y), Align2::LEFT_CENTER, title, egui::FontId::proportional(13.5), Color32::WHITE);
        ui.add_space(2.0);
        let (sep, _) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
        ui.painter().line_segment([sep.left_center(), sep.right_center()], egui::Stroke::new(1.0, Color32::from_white_alpha(24)));
        ui.add_space(4.0);
        resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
    };

    let check_row = |ui: &mut Ui, label: &str, selected: bool| -> bool {
        let w = ui.available_width();
        let (r, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(8), Color32::from_white_alpha(20));
        }
        if selected {
            ui.painter().text(pos2(r.left() + 14.0, r.center().y), Align2::CENTER_CENTER, "✓", egui::FontId::proportional(14.0), Color32::WHITE);
        }
        ui.painter().text(pos2(r.left() + 32.0, r.center().y), Align2::LEFT_CENTER, label, egui::FontId::proportional(13.0), Color32::WHITE);
        resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
    };

    let area_resp = egui::Area::new(egui::Id::unique("yt-watch-settings-area"))
        .order(egui::Order::Foreground)
        .fixed_pos(panel_rect.min)
        .constrain(true)
        .show(ui.ctx(), |ui| {
            egui::Frame::NONE
                .fill(Color32::from_rgba_unmultiplied(18, 18, 18, 232))
                .stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(20)))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    ui.set_min_size(vec2(panel_w - 16.0, panel_h - 16.0));
                    ui.set_max_size(vec2(panel_w - 16.0, panel_h - 16.0));
                    ui.vertical(|ui| match state.settings_menu {
        SettingsMenu::Main => {
            egui::ScrollArea::vertical().id_salt("yt-settings-main").show(ui, |ui| {
                if toggle_row(ui, "◉", "Stable Volume", state.stable_volume) {
                    state.stable_volume = !state.stable_volume;
                    if let Some(p) = &state.player {
                        let _ = p.set_stable_volume(state.stable_volume);
                    }
                }
                if toggle_row(ui, "☼", "Ambient mode", state.ambient_mode) {
                    state.ambient_mode = !state.ambient_mode;
                }
                let cc_val = state
                    .active_caption_idx
                    .and_then(|idx| state.plan.as_ref()?.captions.get(idx))
                    .map(|c| c.name.clone())
                    .unwrap_or_else(|| "Off".into());
                if nav_row(ui, "CC", "Subtitles/CC", &cc_val) {
                    state.settings_menu = SettingsMenu::Subtitles;
                }
                let sleep_val = if let Some(end_t) = state.sleep_timer_end {
                    let mins = ((end_t - now).max(0.0) / 60.0).ceil() as u64;
                    format!("{mins}m")
                } else {
                    state.sleep_timer_label.clone().unwrap_or_else(|| "Off".into())
                };
                if nav_row(ui, "☾", "Sleep timer", &sleep_val) {
                    state.settings_menu = SettingsMenu::SleepTimer;
                }
                let sp_val = if (status.speed - 1.0).abs() < 0.01 { "Normal".into() } else { format!("{:.2}x", status.speed) };
                if nav_row(ui, "⏱", "Playback speed", &sp_val) {
                    state.settings_menu = SettingsMenu::Speed;
                }
                let cur_q_lbl = state
                    .plan
                    .as_ref()
                    .and_then(|p| p.videos.get(state.active_quality_idx))
                    .map(|v| v.label.clone())
                    .unwrap_or_else(|| "Auto".into());
                let q_val = if state.auto_quality { format!("Auto ({cur_q_lbl})") } else { cur_q_lbl };
                if nav_row(ui, "≡", "Quality", &q_val) {
                    state.settings_menu = SettingsMenu::Quality;
                }
                if let Some(plan) = &state.plan
                    && plan.audios.len() > 1
                {
                    let aud_val = plan.audios.get(state.active_audio_idx).and_then(|a| a.lang.as_deref()).unwrap_or("Original");
                    if nav_row(ui, "♪", "Audio track", aud_val) {
                        state.settings_menu = SettingsMenu::AudioTrack;
                    }
                }
                if toggle_row(ui, "ⓘ", "Stats for nerds", state.stats_for_nerds) {
                    state.stats_for_nerds = !state.stats_for_nerds;
                }
            });
        }
        SettingsMenu::Subtitles => {
            if sub_header(ui, "Subtitles/CC") {
                state.settings_menu = SettingsMenu::Main;
                return;
            }
            egui::ScrollArea::vertical().id_salt("yt-settings-cc").show(ui, |ui| {
                if check_row(ui, "Off", state.active_caption_idx.is_none()) {
                    state.active_caption_idx = None;
                    if let Some(p) = &state.player {
                        let _ = p.set_subtitle(None);
                    }
                    state.settings_menu = SettingsMenu::Closed;
                }
                if let Some(plan) = state.plan.clone() {
                    for (i, c) in plan.captions.iter().enumerate() {
                        if check_row(ui, &c.name, state.active_caption_idx == Some(i)) {
                            state.active_caption_idx = Some(i);
                            if let Some(p) = &state.player {
                                let _ = p.add_subtitle(&c.url, &c.name, &c.lang_code);
                            }
                            state.settings_menu = SettingsMenu::Closed;
                        }
                    }
                }
            });
        }
        SettingsMenu::SleepTimer => {
            if sub_header(ui, "Sleep timer") {
                state.settings_menu = SettingsMenu::Main;
                return;
            }
            egui::ScrollArea::vertical().id_salt("yt-settings-sleep").show(ui, |ui| {
                if check_row(ui, "Off", state.sleep_timer_end.is_none() && !state.sleep_end_of_video) {
                    state.sleep_timer_end = None;
                    state.sleep_timer_label = None;
                    state.sleep_end_of_video = false;
                    state.settings_menu = SettingsMenu::Closed;
                }
                for mins in [10_u64, 15, 20, 30, 45, 60] {
                    let lbl = format!("{mins} minutes");
                    let sel = state.sleep_timer_label.as_deref() == Some(lbl.as_str());
                    if check_row(ui, &lbl, sel) {
                        state.sleep_timer_end = Some(now + (mins as f64) * 60.0);
                        state.sleep_timer_label = Some(lbl);
                        state.sleep_end_of_video = false;
                        state.show_osd(format!("Sleep timer: {mins}m"), now);
                        state.settings_menu = SettingsMenu::Closed;
                    }
                }
            });
        }
        SettingsMenu::Speed => {
            if sub_header(ui, "Playback speed") {
                state.settings_menu = SettingsMenu::Main;
                return;
            }
            egui::ScrollArea::vertical().id_salt("yt-settings-speed").show(ui, |ui| {
                for sp in [0.25_f64, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0] {
                    let lbl = if (sp - 1.0).abs() < 0.01 { "Normal".into() } else { format!("{sp}x") };
                    if check_row(ui, &lbl, (status.speed - sp).abs() < 0.01) {
                        if let Some(p) = &state.player {
                            let _ = p.set_speed(sp);
                        }
                        state.settings_menu = SettingsMenu::Closed;
                    }
                }
            });
        }
        SettingsMenu::Quality => {
            if sub_header(ui, "Quality") {
                state.settings_menu = SettingsMenu::Main;
                return;
            }
            egui::ScrollArea::vertical().id_salt("yt-settings-quality").show(ui, |ui| {
                if let Some(plan) = state.plan.clone() {
                    let cur_lbl = plan.videos.get(state.active_quality_idx).map(|v| v.label.as_str()).unwrap_or("Auto");
                    let auto_lbl = format!("Auto ({cur_lbl})");
                    if check_row(ui, &auto_lbl, state.auto_quality) {
                        state.auto_quality = true;
                        let target = state.auto_target_height();
                        state.active_quality_idx = plan.pick_quality_index(target);
                        let new_lbl = plan.videos.get(state.active_quality_idx).map(|v| v.label.as_str()).unwrap_or("Auto");
                        state.show_osd(format!("Quality: Auto ({new_lbl})"), now);
                        state.start_current_plan(pos);
                        state.settings_menu = SettingsMenu::Closed;
                    }
                    for (i, v) in plan.videos.iter().enumerate() {
                        let lbl = format!("{} ({})", v.label, v.codec.label());
                        if check_row(ui, &lbl, !state.auto_quality && i == state.active_quality_idx) {
                            state.auto_quality = false;
                            state.active_quality_idx = i;
                            state.preferred_height = v.quality_tier();
                            state.show_osd(format!("Quality: {}", v.label), now);
                            state.start_current_plan(pos);
                            state.settings_menu = SettingsMenu::Closed;
                        }
                    }
                }
            });
        }
        SettingsMenu::AudioTrack => {
            if sub_header(ui, "Audio track") {
                state.settings_menu = SettingsMenu::Main;
                return;
            }
            egui::ScrollArea::vertical().id_salt("yt-settings-audio").show(ui, |ui| {
                if let Some(plan) = state.plan.clone() {
                    for (i, a) in plan.audios.iter().enumerate() {
                        let lbl = a.lang.as_deref().unwrap_or("Original");
                        if check_row(ui, lbl, i == state.active_audio_idx) {
                            state.active_audio_idx = i;
                            state.start_current_plan(pos);
                            state.settings_menu = SettingsMenu::Closed;
                        }
                    }
                }
            });
        }
        SettingsMenu::Closed => {}
                    });
                });
        });

    ui.ctx().pointer_latest_pos().is_some_and(|p| area_resp.response.rect.contains(p))
}

/// Draw YouTube's crisp ribbon bookmark icon (filled when saved, outline when unsaved).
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

/// YouTube-style floating Keyboard Shortcuts cheat-sheet modal (`Shift+?`).
pub fn show_shortcuts_modal(ctx: &egui::Context, state: &mut YoutubeState) {
    if !state.shortcuts_open {
        return;
    }
    let mut open = true;
    egui::Window::new("Keyboard shortcuts")
        .id(egui::Id::unique("yt-shortcuts-modal"))
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .fixed_size(vec2(560.0, 420.0))
        .open(&mut open)
        .show(ctx, |ui| {
            let row = |ui: &mut Ui, key: &str, desc: &str| {
                ui.horizontal(|ui| {
                    egui::Frame::new()
                        .fill(Color32::from_white_alpha(22))
                        .corner_radius(CornerRadius::same(5))
                        .inner_margin(egui::Margin::symmetric(7, 3))
                        .show(ui, |ui| {
                            ui.label(RichText::new(key).monospace().size(12.0).strong().color(Color32::WHITE));
                        });
                    ui.add_space(6.0);
                    ui.label(RichText::new(desc).size(13.0).color(Color32::from_gray(225)));
                });
                ui.add_space(4.0);
            };

            ui.columns(2, |cols| {
                cols[0].label(RichText::new("Playback").size(14.5).strong().color(Color32::WHITE));
                cols[0].add_space(6.0);
                row(&mut cols[0], "Space / K", "Play / Pause");
                row(&mut cols[0], "J / L", "Seek -10s / +10s");
                row(&mut cols[0], "← / →", "Seek -5s / +5s");
                row(&mut cols[0], "0 – 9", "Jump to 0% – 90%");
                row(&mut cols[0], ", / .", "Frame step back / forward");
                row(&mut cols[0], "< / >", "Speed down / up");
                row(&mut cols[0], "X", "Toggle 2x / Normal speed");
                row(&mut cols[0], "↑ / ↓", "Volume up / down 5%");
                row(&mut cols[0], "M", "Mute / Unmute");
                row(&mut cols[0], "C", "Toggle Captions (CC)");

                cols[1].label(RichText::new("Navigation & Views").size(14.5).strong().color(Color32::WHITE));
                cols[1].add_space(6.0);
                row(&mut cols[1], "/", "Focus Search bar");
                row(&mut cols[1], "Shift + ?", "Toggle this shortcuts menu");
                row(&mut cols[1], "T", "Theater mode");
                row(&mut cols[1], "F", "Fullscreen");
                row(&mut cols[1], "P", "OS Always-on-Top PiP");
                row(&mut cols[1], "I", "Corner Mini-Player");
                row(&mut cols[1], "Shift + N / P", "Next / Previous in queue");
                row(&mut cols[1], "Alt + ← / →", "Back / Forward");
                row(&mut cols[1], "Ctrl + R / F5", "Refresh feed");
                row(&mut cols[1], "Ctrl + B", "Toggle sidebar");
                cols[1].add_space(6.0);
                cols[1].label(RichText::new("Shorts").size(14.5).strong().color(Color32::WHITE));
                cols[1].add_space(4.0);
                row(&mut cols[1], "↑ / ↓ / Wheel", "Previous / Next Short");
                row(&mut cols[1], "Space / M / C", "Pause / Mute / Comments");
            });
        });
    if !open {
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

/// Dedicated YouTube Downloads tab: live streaming download progress bars (with speed, ETA,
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
