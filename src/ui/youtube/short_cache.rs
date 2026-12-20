//! The active player owns its files. Only the next six Shorts can own speculative files.
use super::*;
use std::{
    collections::HashMap,
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};
use tempfile::TempDir;
use tokio::{
    io::AsyncWriteExt,
    sync::{Semaphore, oneshot},
};

pub(super) const AHEAD: usize = 6;
const MAX_BYTES: u64 = 32 * 1024 * 1024;
const MAX_AGE: Duration = Duration::from_secs(15 * 60);

struct Pending {
    started: Instant,
    ready: Option<Prepared>,
    metadata: oneshot::Receiver<Prepared>,
    details: oneshot::Receiver<WatchData>,
    media: oneshot::Receiver<u64>,
}

pub(super) struct Prepared {
    pub plan: PlaybackPlan,
    pub media: Option<Media>,
}

pub(super) struct Media {
    _lease: Option<std::fs::File>,
    dir: TempDir,
    pub index: usize,
    audio: bool,
    pub throughput: u64,
}

// Keep lock files inside an app-owned directory. Another instance may still
// be playing a file even when its download finished hours ago.
fn cache_root() -> std::path::PathBuf {
    crate::data_dir().join("shorts-temp")
}

pub(super) fn cleanup() {
    let Ok(entries) = std::fs::read_dir(cache_root()) else {
        return;
    };
    for entry in entries.flatten() {
        if !entry.file_name().to_string_lossy().starts_with("clip-") || !entry.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let path = entry.path();
        if let Ok(file) = std::fs::File::options().read(true).write(true).open(path.join("lease"))
            && file.try_lock().is_ok()
        {
            let _ = std::fs::remove_dir_all(path);
        }
    }
}

impl Media {
    fn create(index: usize, audio: bool) -> std::io::Result<Self> {
        let root = cache_root();
        std::fs::create_dir_all(&root)?;
        let dir = tempfile::Builder::new().prefix("clip-").tempdir_in(root)?;
        let file = std::fs::File::create_new(dir.path().join("lease"))?;
        file.try_lock()?;
        Ok(Self {
            _lease: Some(file),
            dir,
            index,
            audio,
            throughput: 0,
        })
    }

    pub fn paths(&self, index: usize, audio: usize) -> Option<(String, Option<String>)> {
        if self.index != index || audio != 0 {
            return None;
        }
        let video = self.dir.path().join("video").to_str()?.to_owned();
        let audio = self
            .audio
            .then(|| self.dir.path().join("audio").to_string_lossy().into_owned());
        Some((video, audio))
    }
}

// Move unfinished lookups to the foreground. Each result is consumed once,
// independently, and only for the selected ID and account.
pub(super) struct Selection {
    id: String,
    session: (u64, bool),
    deadline: Instant,
    pending: Pending,
    previous: PlayerStatus,
    need_plan: bool,
    need_details: bool,
}

impl Pending {
    fn collect(&mut self, foreground: bool) {
        if self.ready.is_none() {
            self.ready = self.metadata.try_recv().ok();
        }
        // Stop partial disk writes after receiving the plan. A completion
        // already sent can still be drained after closing the receiver.
        if foreground && self.ready.is_some() {
            self.media.close();
        }
        if let Some(clip) = &mut self.ready
            && let Some(media) = &mut clip.media
            && media.throughput == 0
        {
            match self.media.try_recv() {
                Ok(rate) => media.throughput = rate.max(1),
                Err(oneshot::error::TryRecvError::Empty) if !foreground => (),
                Err(_) => clip.media = None,
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Standby {
    player: Option<VideoPlayer>,
    creating: Option<oneshot::Receiver<VideoPlayer>>,
    owner: Option<(String, usize)>,
}

impl Standby {
    fn stop(&mut self) {
        if self.owner.take().is_some()
            && let Some(player) = &self.player
        {
            player.stop();
        }
    }

    pub fn activate(
        &mut self,
        active: &mut Option<VideoPlayer>,
        id: &str,
        index: usize,
        previous: &PlayerStatus,
        stable: bool,
    ) -> bool {
        if !self
            .owner
            .as_ref()
            .is_some_and(|(video, quality)| video == id && *quality == index)
        {
            self.stop();
            return false;
        }
        let Some(next) = &self.player else { return false };
        let status = next.status();
        if !status.active || status.idle || status.eof || status.video_w == 0 {
            self.stop();
            return false;
        }
        let _ = next.set_volume(previous.volume);
        let _ = next.set_speed(previous.speed);
        let _ = next.set_stable_volume(stable);
        if next.set_muted(previous.muted).is_err() || next.set_paused(false).is_err() {
            self.stop();
            return false;
        }
        self.owner = None;
        std::mem::swap(active, &mut self.player);
        true
    }
}

pub(super) fn low_memory() -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        let mut info = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        // SAFETY: info is initialized with the ABI size and writable for this call.
        unsafe { GlobalMemoryStatusEx(&mut info) }.is_ok() && (info.ullAvailPhys < 768 * 1024 * 1024 || info.dwMemoryLoad >= 90)
    }
    #[cfg(target_os = "linux")]
    {
        std::fs::read_to_string("/proc/meminfo")
            .ok()
            .and_then(|text| {
                text.lines().find_map(|l| {
                    l.strip_prefix("MemAvailable:")?
                        .split_whitespace()
                        .next()?
                        .parse::<u64>()
                        .ok()
                })
            })
            .is_some_and(|kb| kb < 768 * 1024)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        false
    }
}

pub(super) struct Cache {
    session: (u64, bool),
    pending: HashMap<String, Pending>,
    standby: Standby,
    recent: std::collections::VecDeque<(Instant, WatchData)>,
    pressure: Option<(Instant, bool)>,
    lookups: Arc<Semaphore>,
    descriptions: Arc<Semaphore>,
    downloads: Arc<Semaphore>,
}

impl Default for Cache {
    fn default() -> Self {
        Self {
            session: (0, false),
            pending: HashMap::new(),
            standby: Standby::default(),
            recent: Default::default(),
            pressure: None,
            lookups: Arc::new(Semaphore::new(2)),
            descriptions: Arc::new(Semaphore::new(2)),
            downloads: Arc::new(Semaphore::new(2)),
        }
    }
}

impl Cache {
    pub fn clear(&mut self) {
        self.standby = Standby::default();
        self.pending.clear();
        self.recent.clear();
    }

    pub fn session_matches(&self, session: (u64, bool)) -> bool {
        self.session == session
    }

    pub fn remember(&mut self, watch: &WatchData) {
        self.recent.retain(|(_, w)| w.video_id != watch.video_id);
        if self.recent.len() >= AHEAD {
            self.recent.pop_front();
        }
        self.recent.push_back((Instant::now(), watch.clone()));
    }

    pub fn select(&mut self, id: &str, session: (u64, bool)) -> (Option<Selection>, Option<WatchData>) {
        if self.session != session {
            self.clear();
            self.session = session;
        }
        let details = self
            .recent
            .iter()
            .find(|(t, w)| t.elapsed() < MAX_AGE && w.video_id == id)
            .map(|(_, w)| w.clone());
        let pending = self.pending.remove(id).filter(|p| p.started.elapsed() < MAX_AGE);
        if pending.is_none() || self.standby.owner.as_ref().is_some_and(|(video, _)| video != id) {
            self.standby.stop();
        }
        (
            pending.map(|pending| Selection {
                id: id.to_owned(),
                session,
                pending,
                deadline: Instant::now() + Duration::from_secs(2),
                previous: Default::default(),
                need_plan: true,
                need_details: details.is_none(),
            }),
            details,
        )
    }

    pub fn update(&mut self, upcoming: &[VideoCard], backend: &Backend, target: u32, ahead: usize) {
        let session = backend.shorts_session();
        if self.session != session {
            self.clear();
            self.session = session;
        }
        if self.pressure.is_none_or(|(last, _)| last.elapsed().as_secs() >= 3) {
            self.pressure = Some((Instant::now(), low_memory()));
        }
        let low = self.pressure.is_some_and(|(_, low)| low);
        let upcoming = &upcoming[..upcoming.len().min(if low { 1 } else { AHEAD })];
        if low {
            self.standby = Standby::default();
            self.recent.clear();
        } else if ahead >= 2 && !upcoming.is_empty() && self.standby.player.is_none() && self.standby.creating.is_none() {
            // Creating mpv can block. Keep rendering initialization on the UI thread.
            let (tx, rx) = oneshot::channel();
            self.standby.creating = Some(rx);
            let wake = backend.clone();
            backend.spawn(async move {
                if let Ok(Ok(player)) = tokio::task::spawn_blocking(VideoPlayer::new).await {
                    let _ = tx.send(player);
                    wake.wake();
                }
            });
        }
        if self.standby.owner.as_ref().is_some_and(|(id, _)| {
            upcoming.first().is_none_or(|c| &c.video_id != id)
                || self.pending.get(id).is_none_or(|p| p.started.elapsed() >= MAX_AGE)
        }) {
            self.standby.stop();
        }
        self.pending
            .retain(|id, p| p.started.elapsed() < MAX_AGE && upcoming.iter().any(|v| v.video_id == *id));
        // Throttle new work without evicting already prepared clips on a transient stall.
        for (offset, card) in upcoming.iter().take(ahead).enumerate() {
            // The immediate neighbour can buffer directly in mpv. Avoid also
            // downloading a second copy to disk.
            let stream_only = low || (offset == 0 && ahead >= 2);
            let id = &card.video_id;
            if id.is_empty() || card.is_live || self.pending.contains_key(id) {
                continue;
            }
            let (mut details_tx, details) = oneshot::channel();
            let known = self.recent.iter().any(|(t, w)| t.elapsed() < MAX_AGE && w.video_id == *id);
            let descriptions = self.descriptions.clone();
            let lookup = backend.clone();
            let video_id = id.clone();
            backend.spawn(async move {
                tokio::select! {
                    biased;
                    _ = details_tx.closed() => (),
                    result = async {
                        if known { return None; }
                        let _permit = descriptions.acquire().await.ok()?;
                        lookup.short_details(&video_id).await.ok()
                    } => {
                        if let Some(watch) = result {
                            let _ = details_tx.send(watch);
                        }
                    }
                }
            });
            let (meta_tx, metadata) = oneshot::channel();
            let (mut media_tx, media) = oneshot::channel();
            self.pending.insert(
                id.clone(),
                Pending {
                    ready: None,
                    started: Instant::now(),
                    metadata,
                    details,
                    media,
                },
            );
            let (lookups, downloads) = (self.lookups.clone(), self.downloads.clone());
            let worker = backend.clone();
            let id = id.clone();
            backend.spawn(async move {
                // Dropping an entry on scroll or exit also cancels queued and in-flight requests.
                tokio::select! {
                    biased;
                    _ = media_tx.closed() => (),
                    result = async {
                        let permit = lookups.acquire().await.ok()?;
                        let plan = worker.prepare_short(&id).await.ok()?;
                        drop(permit);
                        if plan.video_id != id || plan.is_live || plan.videos.is_empty() {
                            return None;
                        }
                        let index = plan.pick_quality_index(target);
                        let user_agent = plan.user_agent;
                        let video = plan.videos[index].url.clone();
                        let audio = plan.audios.first().or(plan.best_audio.as_ref()).map(|a| a.url.clone());
                        // Hand ownership to the UI before writing. Even a partial download is
                        // removed synchronously when the window closes or the item is evicted.
                        let media = if stream_only { None } else { Media::create(index, audio.is_some()).ok() };
                        let path = media.as_ref().map(|m| m.dir.path().to_owned());
                        meta_tx.send(Prepared { plan, media }).ok()?;
                        worker.wake();
                        let path = path?;
                        let _permit = downloads.acquire().await.ok()?;
                        let http = worker.http();
                        let started = Instant::now();
                        let mut bytes = fetch(&http, user_agent, &video, &path.join("video"), MAX_BYTES).await.ok()?;
                        if let Some(url) = &audio {
                            bytes += fetch(&http, user_agent, url, &path.join("audio"), MAX_BYTES - bytes).await.ok()?;
                        }
                        Some((bytes as f64 / started.elapsed().as_secs_f64().max(0.1)) as u64)
                    } => {
                        if let Some(ready) = result {
                            let _ = media_tx.send(ready);
                        }
                    }
                }
            });
        }
    }
}

impl YoutubeState {
    pub(super) fn select_short(&mut self, id: &str, backend: &Backend, previous: PlayerStatus) {
        let (selection, details) = self.short_cache.select(id, backend.shorts_session());
        self.watch = details;
        self.selection = selection;
        if let Some(selection) = &mut self.selection {
            selection.previous = previous;
            self.poll_short(backend);
        } else {
            backend.request(Req::YtPlaybackPlan {
                video_id: id.to_owned(),
                alternate: false,
            });
            if self.watch.is_none() {
                backend.request(Req::YtWatch(id.to_owned()));
            }
        }
    }

    pub(super) fn poll_short(&mut self, backend: &Backend) {
        let Some(mut selection) = self.selection.take() else { return };
        let id = &selection.id;
        if self.active_video_id.as_ref() != Some(id) {
            return;
        }
        let valid = backend.shorts_session() == selection.session && !self.settings.data_saver;
        let expired = !valid || Instant::now() >= selection.deadline;
        let entry = &mut selection.pending;
        if selection.need_details {
            match entry.details.try_recv() {
                Ok(data) if valid && data.video_id == *id => {
                    self.watch = Some(data);
                    selection.need_details = false;
                }
                Err(oneshot::error::TryRecvError::Empty) if !expired => (),
                _ => {
                    backend.request(Req::YtWatch(id.clone()));
                    selection.need_details = false;
                }
            }
        }
        if selection.need_plan {
            entry.collect(true);
            if let Some(Prepared { plan, media }) = entry.ready.take().filter(|p| valid && p.plan.video_id == *id) {
                selection.need_plan = false;
                self.loading_watch = false;
                if let Some(media) = media {
                    self.last_net_bps = media.throughput;
                    self.local_short = Some(media);
                }
                let ready_index = self.local_short.as_ref().map(|m| m.index).or_else(|| {
                    self.short_cache
                        .standby
                        .owner
                        .as_ref()
                        .filter(|(owner, _)| owner == id)
                        .map(|(_, i)| *i)
                });
                self.active_quality_idx = ready_index
                    .filter(|_| self.auto_quality)
                    .unwrap_or_else(|| plan.pick_quality_index(self.target_height()));
                self.plan = Some(Arc::new(plan));
                if !self.short_cache.standby.activate(
                    &mut self.player,
                    id,
                    self.active_quality_idx,
                    &selection.previous,
                    self.stable_volume,
                ) {
                    self.start_current_plan(0.0);
                }
            } else if expired || entry.metadata.is_terminated() {
                selection.need_plan = false;
                self.short_cache.standby.stop();
                backend.request(Req::YtPlaybackPlan {
                    video_id: id.clone(),
                    alternate: false,
                });
            }
        }
        if selection.need_plan || selection.need_details {
            self.selection = Some(selection);
        }
    }

    pub(super) fn warm_next(&mut self, ui: &Ui, rect: Rect, gl: bool) {
        let height = self.target_height();
        let cache = &mut self.short_cache;
        if (self.last_net_bps > 0 && self.last_net_bps < 600_000)
            || cache.pressure.is_some_and(|(_, low)| low)
            || self.audio_only
            || self.settings.data_saver
            || self.loading_watch
            || self.status.buffering
            || self.status.video_w <= 0
            || self.error.is_some()
        {
            return;
        }
        let Some(card) = self.shorts.videos.get(self.shorts_idx + 1) else {
            return;
        };
        let Some(entry) = cache.pending.get_mut(&card.video_id) else {
            return;
        };
        entry.collect(false);
        let Some(clip) = &entry.ready else { return };
        if clip.plan.video_id != card.video_id || clip.media.as_ref().is_some_and(|m| m.throughput == 0) {
            return;
        }
        let target = if self.auto_quality {
            clip.media
                .as_ref()
                .map(|m| m.index)
                .or_else(|| cache.standby.owner.as_ref().map(|(_, index)| *index))
        } else {
            None
        };
        let index = target.unwrap_or_else(|| clip.plan.pick_quality_index(height));
        let standby = &mut cache.standby;
        if standby.owner.as_ref().is_some_and(|(_, old)| *old != index) {
            standby.stop();
        }
        if standby.player.is_none() {
            let Some(rx) = standby.creating.as_mut() else { return };
            let Ok(player) = rx.try_recv() else { return };
            standby.creating = None;
            let ctx = ui.ctx().clone();
            player.set_repaint_callback(move || ctx.request_repaint());
            standby.player = Some(player);
        }
        let player = standby.player.as_ref().unwrap();
        if standby.owner.is_none() {
            let _ = player.set_hwdec(self.settings.hwdec);
            let _ = player.set_caption_style(self.settings.caption_scale as f64, self.settings.caption_bg_opacity);
            let result = if let Some((video, audio)) = clip.media.as_ref().and_then(|m| m.paths(index, 0)) {
                player.preload(&video, audio.as_deref(), None)
            } else {
                let audio = clip
                    .plan
                    .audios
                    .first()
                    .or(clip.plan.best_audio.as_ref())
                    .map(|a| a.url.as_str());
                player.preload(&clip.plan.videos[index].url, audio, Some(clip.plan.user_agent))
            };
            if result.is_err() {
                return;
            }
            standby.owner = Some((card.video_id.clone(), index));
        }
        player.prime_renderer(ui, rect, gl);
    }
}

async fn fetch(http: &reqwest::Client, user_agent: &str, url: &str, path: &Path, limit: u64) -> anyhow::Result<u64> {
    let mut response = http
        .get(url)
        .header(reqwest::header::USER_AGENT, user_agent)
        .timeout(Duration::from_secs(45))
        .send()
        .await?;
    // A partial response is not a playable cached file. Fall back to direct streaming.
    anyhow::ensure!(response.status() == reqwest::StatusCode::OK);
    let kind = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    anyhow::ensure!(kind.starts_with("video/") || kind.starts_with("audio/") || kind.starts_with("application/octet-stream"));
    let expected = response.content_length();
    anyhow::ensure!(expected.is_none_or(|n| n <= limit));
    let mut file = tokio::fs::File::create(path).await?;
    let mut size = 0;
    while let Some(chunk) = response.chunk().await? {
        size += chunk.len() as u64;
        anyhow::ensure!(size <= limit);
        file.write_all(&chunk).await?;
    }
    file.flush().await?;
    anyhow::ensure!(size > 0 && expected.is_none_or(|n| n == size));
    Ok(size)
}

#[derive(Default)]
pub(super) struct QualityChange {
    candidate: Option<(usize, Instant)>,
    last: Option<Instant>,
}

impl QualityChange {
    pub fn update(
        &mut self,
        now: Instant,
        status: &PlayerStatus,
        current: usize,
        plan: &PlaybackPlan,
        target: u32,
    ) -> Option<usize> {
        let tier = plan.videos.get(current)?.quality_tier();
        let next = if status.buffering {
            plan.pick_quality_index(target.min(tier.saturating_sub(1)))
        } else {
            plan.pick_quality_index(target)
        };
        if next == current
            || status.position < 1.0
            || status.duration - status.position < 4.0
            || (!status.buffering && status.cache_speed_bps == 0)
            || self
                .last
                .is_some_and(|last| now.duration_since(last) < Duration::from_secs(10))
        {
            self.candidate = None;
            return None;
        }
        // A brief throughput spike shouldn't restart playback. React faster to sustained stalls.
        let delay = if status.buffering {
            1
        } else if next > current {
            3
        } else {
            6
        };
        if let Some((idx, since)) = self.candidate
            && idx == next
        {
            if now.duration_since(since) >= Duration::from_secs(delay) {
                self.last = Some(now);
                self.candidate = None;
                return Some(next);
            }
        } else {
            self.candidate = Some((next, now));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan() -> PlaybackPlan {
        let formats = [1080, 720, 360].map(|w| {
            serde_json::json!({
                "width": w, "height": w*16/9, "qualityLabel": format!("{w}p"),
                "url": "https://example.invalid/video", "mimeType": "video/mp4; codecs=avc1"
            })
        });
        crate::innertube::extract_playback_plan(&serde_json::json!({"streamingData":{"adaptiveFormats":formats}}), "short")
            .unwrap()
    }

    #[tokio::test]
    async fn cache_only_accepts_complete_media_within_the_budget() {
        use tokio::io::AsyncReadExt;
        let dir = tempfile::tempdir().unwrap();
        let http = reqwest::Client::builder().no_proxy().build().unwrap();
        for (status, kind, limit, ok) in [
            ("200 OK", "video/mp4", 4, true),
            ("206 Partial Content", "video/mp4", 4, false),
            ("200 OK", "text/html", 4, false),
            ("200 OK", "audio/webm", 3, false),
        ] {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let url = format!("http://{}", listener.local_addr().unwrap());
            let serve = async {
                let (mut client, _) = listener.accept().await.unwrap();
                let mut buf = [0; 1024];
                let _ = client.read(&mut buf).await.unwrap();
                let reply = format!("HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: 4\r\n\r\ndata");
                client.write_all(reply.as_bytes()).await.unwrap();
            };
            let path = dir.path().join("media");
            let (result, ()) = tokio::join!(fetch(&http, crate::innertube::UA, &url, &path, limit), serve);
            assert_eq!(result.is_ok(), ok);
            if ok {
                assert_eq!(std::fs::read(path).unwrap(), b"data");
            }
        }
    }

    #[test]
    fn details_and_playback_can_be_used_independently() {
        for details_first in [false, true] {
            let mut cache = Cache::default();
            let (tx, metadata) = oneshot::channel();
            let (info, details) = oneshot::channel();
            let (_, media) = oneshot::channel();
            cache.pending.insert(
                "short".into(),
                Pending {
                    ready: None,
                    started: Instant::now(),
                    metadata,
                    details,
                    media,
                },
            );
            if details_first {
                info.send(WatchData {
                    video_id: "short".into(),
                    ..Default::default()
                })
                .unwrap();
            } else {
                assert!(
                    tx.send(Prepared {
                        plan: plan(),
                        media: None
                    })
                    .is_ok()
                );
            }
            let (selected, _) = cache.select("short", cache.session);
            let mut entry = selected.unwrap().pending;
            entry.collect(true);
            assert_eq!(entry.details.try_recv().is_ok(), details_first);
            assert_eq!(entry.ready.is_some(), !details_first);
        }
    }

    #[test]
    fn selection_keeps_unfinished_requests_alive_and_isolates_accounts() {
        let mut cache = Cache::default();
        let (tx, metadata) = oneshot::channel();
        let (info, details) = oneshot::channel();
        let (_, media) = oneshot::channel();
        cache.pending.insert(
            "short".into(),
            Pending {
                ready: None,
                started: Instant::now(),
                metadata,
                details,
                media,
            },
        );
        let mut selected = cache.select("short", cache.session).0.unwrap();
        selected.pending.collect(true);
        assert!(!selected.pending.metadata.is_terminated());
        let data = WatchData {
            video_id: "short".into(),
            ..Default::default()
        };
        info.send(data.clone()).unwrap();
        assert!(
            tx.send(Prepared {
                plan: plan(),
                media: None
            })
            .is_ok()
        );
        selected.pending.collect(true);
        assert!(selected.pending.ready.is_some());
        cache.remember(&selected.pending.details.try_recv().unwrap());
        assert_eq!(cache.select("short", cache.session).1, Some(data));
        assert!(cache.select("short", (1, true)).1.is_none());
    }

    #[test]
    fn standby_decodes_muted_and_only_plays_after_handoff() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("next.y4m");
        let mut clip = b"YUV4MPEG2 W32 H18 F10:1 Ip A1:1 C420jpeg\n".to_vec();
        for _ in 0..40 {
            clip.extend_from_slice(b"FRAME\n");
            clip.extend_from_slice(&[128; 32 * 27]);
        }
        std::fs::write(&path, clip).unwrap();
        let player = VideoPlayer::new().unwrap();
        player.set_hwdec(false).unwrap();
        player.preload(path.to_str().unwrap(), None, None).unwrap();
        let ctx = egui::Context::default();
        let rect = Rect::from_min_size(egui::Pos2::ZERO, vec2(64.0, 36.0));
        ctx.run_ui(Default::default(), |ui| player.prime_renderer(ui, rect, false))
            .textures_delta
            .clear();
        let deadline = Instant::now() + Duration::from_secs(5);
        while player.status().video_w != 32 {
            assert!(Instant::now() < deadline, "standby did not decode");
            std::thread::sleep(Duration::from_millis(10));
        }
        let paused = player.status();
        assert!(paused.muted && paused.paused && paused.position < 0.2);
        let _ = player.seekable_end(paused.position);
        let mut slot = Standby {
            player: Some(player),
            owner: Some(("short".into(), 1)),
            ..Default::default()
        };
        let mut active = None;
        let previous = PlayerStatus {
            muted: false,
            volume: 43.0,
            speed: 1.5,
            ..Default::default()
        };
        assert!(slot.activate(&mut active, "short", 1, &previous, false));
        let active = active.unwrap();
        let status = active.status();
        assert!(!status.paused && !status.muted);
        assert_eq!(status.speed, 1.5);
        assert_eq!(status.volume, 43.0);
        active.stop();
    }

    #[test]
    fn exit_removes_ready_and_partial_files_and_cancels_workers() {
        let mut cache = Cache::default();
        let mut paths = Vec::new();
        let mut writers = Vec::new();
        for i in 0..AHEAD {
            let (tx, metadata) = oneshot::channel();
            let (_, details) = oneshot::channel();
            let (done, media) = oneshot::channel();
            let dir = tempfile::tempdir().unwrap();
            paths.push(dir.path().to_owned());
            std::fs::write(dir.path().join("video"), [0; 8]).unwrap();
            let prepared = Prepared {
                plan: plan(),
                media: Some(Media {
                    _lease: None,
                    dir,
                    index: 1,
                    audio: false,
                    throughput: 0,
                }),
            };
            assert!(tx.send(prepared).is_ok());
            if i % 2 == 0 {
                done.send(500_000).unwrap();
            } else {
                writers.push(done);
            }
            cache.pending.insert(
                i.to_string(),
                Pending {
                    ready: None,
                    started: Instant::now(),
                    metadata,
                    details,
                    media,
                },
            );
        }
        cache.clear();
        assert!(paths.iter().all(|p| !p.exists()));
        assert!(writers.iter().all(oneshot::Sender::is_closed));
    }

    #[test]
    fn auto_waits_for_sustained_bandwidth_and_downshifts_on_stalls() {
        let mut change = QualityChange::default();
        let mut status = PlayerStatus {
            duration: 60.0,
            position: 7.0,
            cache_speed_bps: 2_500_000,
            ..Default::default()
        };
        let plan = plan();
        let start = Instant::now();
        let at = |s| start + Duration::from_secs(s);
        assert_eq!(change.update(start, &status, 1, &plan, 1080), None);
        assert_eq!(change.update(at(2), &status, 1, &plan, 1080), None);
        assert_eq!(change.update(at(6), &status, 1, &plan, 1080), Some(0));
        status.buffering = true;
        status.cache_speed_bps = 0;
        assert_eq!(change.update(at(7), &status, 0, &plan, 1080), None);
        assert_eq!(change.update(at(16), &status, 0, &plan, 1080), None);
        assert_eq!(change.update(at(17), &status, 0, &plan, 1080), Some(1));
    }
}
