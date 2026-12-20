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
    metadata: oneshot::Receiver<Prepared>,
    media: oneshot::Receiver<u64>,
}

pub(super) struct Prepared {
    pub plan: PlaybackPlan,
    pub watch: Option<WatchData>,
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
    let Ok(entries) = std::fs::read_dir(cache_root()) else { return };
    for entry in entries.flatten() {
        if !entry.file_name().to_string_lossy().starts_with("clip-")
            || !entry.file_type().is_ok_and(|t| t.is_dir()) {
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
        Ok(Self { _lease: Some(file), dir, index, audio, throughput: 0 })
    }

    pub fn paths(&self, index: usize, audio: usize) -> Option<(String, Option<String>)> {
        if self.index != index || audio != 0 {
            return None;
        }
        let video = self.dir.path().join("video").to_str()?.to_owned();
        let audio = self.audio.then(|| self.dir.path().join("audio").to_string_lossy().into_owned());
        Some((video, audio))
    }
}

pub(super) struct Cache {
    session: (u64, bool),
    pending: HashMap<String, Pending>,
    lookups: Arc<Semaphore>,
    downloads: Arc<Semaphore>,
}

impl Default for Cache {
    fn default() -> Self {
        Self {
            session: (0, false),
            pending: HashMap::new(),
            lookups: Arc::new(Semaphore::new(2)),
            downloads: Arc::new(Semaphore::new(1)),
        }
    }
}

impl Cache {
    pub fn clear(&mut self) {
        self.pending.clear();
    }

    pub fn take(&mut self, id: &str, backend: &Backend) -> Option<Prepared> {
        let mut entry = self.pending.remove(id)?;
        if self.session != backend.shorts_session() || entry.started.elapsed() > MAX_AGE {
            return None;
        }
        let mut prepared = entry.metadata.try_recv().ok()?;
        if prepared.plan.video_id != id {
            return None;
        }
        prepared.watch = prepared.watch.filter(|watch| watch.video_id == id);
        if let (Ok(throughput), Some(media)) = (entry.media.try_recv(), &mut prepared.media) {
            media.throughput = throughput;
        } else {
            prepared.media = None;
        }
        Some(prepared)
    }

    pub fn update(&mut self, upcoming: &[VideoCard], backend: &Backend, target: u32, buffering: bool) {
        let session = backend.shorts_session();
        if self.session != session {
            self.clear();
            self.session = session;
        }
        let upcoming = &upcoming[..upcoming.len().min(AHEAD)];
        self.pending
            .retain(|id, p| p.started.elapsed() < MAX_AGE && upcoming.iter().any(|v| v.video_id == *id));
        if buffering {
            return;
        }
        for card in upcoming {
            let id = &card.video_id;
            if id.is_empty() || card.is_live || self.pending.contains_key(id) {
                continue;
            }
            let (meta_tx, metadata) = oneshot::channel();
            let (mut media_tx, media) = oneshot::channel();
            self.pending.insert(
                id.clone(),
                Pending {
                    started: Instant::now(),
                    metadata,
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
                        let (plan, watch) = worker.prepare_short(&id).await.ok()?;
                        drop(permit);
                        if plan.is_live || plan.videos.is_empty() {
                            return None;
                        }
                        let index = plan.pick_quality_index(target);
                        let user_agent = plan.user_agent;
                        let video = plan.videos[index].url.clone();
                        let audio = plan.audios.first().or(plan.best_audio.as_ref()).map(|a| a.url.clone());
                        // Hand ownership to the UI before writing. Even a partial download is
                        // removed synchronously when the window closes or the item is evicted.
                        let media = Media::create(index, audio.is_some()).ok();
                        let path = media.as_ref().map(|m| m.dir.path().to_owned());
                        meta_tx.send(Prepared { plan, watch, media }).ok()?;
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
    pub fn update(&mut self, now: Instant, status: &PlayerStatus, current: usize, plan: &PlaybackPlan, target: u32) -> Option<usize> {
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
            || self.last.is_some_and(|last| now.duration_since(last) < Duration::from_secs(10))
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
        crate::innertube::extract_playback_plan(&serde_json::json!({"streamingData":{"adaptiveFormats":formats}}), "short").unwrap()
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
    fn exit_removes_ready_and_partial_files_and_cancels_workers() {
        let mut cache = Cache::default();
        let mut paths = Vec::new();
        let mut writers = Vec::new();
        for i in 0..AHEAD {
            let (tx, metadata) = oneshot::channel();
            let (done, media) = oneshot::channel();
            let dir = tempfile::tempdir().unwrap();
            paths.push(dir.path().to_owned());
            std::fs::write(dir.path().join("video"), [0; 8]).unwrap();
            let prepared = Prepared {
                plan: plan(),
                watch: None,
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
                    started: Instant::now(),
                    metadata,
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
