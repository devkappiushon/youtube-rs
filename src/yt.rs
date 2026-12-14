//! YouTube (`www.youtube.com`) `WEB` InnerTube data models, API calls, and parsers:
//! Home (`FEwhat_to_watch`), Subscriptions (`FEsubscriptions`), History (`FEhistory`),
//! Search, Watch Page (`next`), Channel pages, and Like/Subscribe mutations.

#![allow(dead_code)]

use serde_json::{Value, json};

use crate::ytmapi::Api;

// ---------------------------------------------------------------------------- Downloads Storage

/// Single source of truth for offline YouTube video downloads (`~/Videos/yt-rs`).
pub fn downloads_dir() -> std::path::PathBuf {
    directories::UserDirs::new()
        .and_then(|u| u.video_dir().map(std::path::Path::to_path_buf))
        .unwrap_or_else(|| crate::data_dir().join("videos"))
        .join("yt-rs")
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SavedDownloadMeta {
    pub video_id: String,
    pub title: String,
}

const DOWNLOADS_INDEX: &str = "downloads-index.json";

pub fn load_download_index(dir: &std::path::Path) -> std::collections::HashMap<String, SavedDownloadMeta> {
    std::fs::read_to_string(dir.join(DOWNLOADS_INDEX))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn record_download_meta(dir: &std::path::Path, file_name: &str, video_id: &str, title: &str) {
    let mut map = load_download_index(dir);
    map.insert(
        file_name.to_owned(),
        SavedDownloadMeta {
            video_id: video_id.to_owned(),
            title: title.to_owned(),
        },
    );
    if let Ok(json) = serde_json::to_string_pretty(&map) {
        let _ = std::fs::write(dir.join(DOWNLOADS_INDEX), json);
    }
}

pub fn remove_download_meta(dir: &std::path::Path, file_name: &str) {
    let mut map = load_download_index(dir);
    if map.remove(file_name).is_some()
        && let Ok(json) = serde_json::to_string_pretty(&map)
    {
        let _ = std::fs::write(dir.join(DOWNLOADS_INDEX), json);
    }
}

// ---------------------------------------------------------------------------- Data Models

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VideoCard {
    pub video_id: String,
    pub title: String,
    pub channel_name: String,
    pub channel_id: Option<String>,
    pub channel_avatar: Option<String>,
    pub thumbnail: String,
    pub duration_text: String,
    pub views_text: String,
    pub published_text: String,
    pub is_live: bool,
    pub description_snippet: String,
    pub badges: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FeedChip {
    pub title: String,
    pub continuation: Option<String>,
    pub selected: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlaylistCard {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub count_text: String,
    pub thumbnail: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlaylistsPage {
    pub chips: Vec<FeedChip>,
    pub playlists: Vec<PlaylistCard>,
    pub continuation: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlaylistDetail {
    pub id: String,
    pub title: String,
    pub owner: String,
    pub stats: String,
    pub cover: Option<String>,
    pub videos: Vec<VideoCard>,
    pub continuation: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HistorySection {
    pub title: String,
    pub shorts: Vec<VideoCard>,
    pub videos: Vec<VideoCard>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HistoryPage {
    pub sections: Vec<HistorySection>,
    pub continuation: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FeedPage {
    pub chips: Vec<FeedChip>,
    pub videos: Vec<VideoCard>,
    pub shorts: Vec<VideoCard>,
    pub continuation: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Chapter {
    pub title: String,
    pub start_secs: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NotificationItem {
    pub title: String,
    pub time_text: String,
    pub video_id: Option<String>,
    pub avatar: Option<String>,
    pub thumbnail: Option<String>,
    pub read: bool,
    pub section: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LiveChatMessage {
    pub author: String,
    pub avatar: Option<String>,
    pub text: String,
    pub is_owner: bool,
    pub superchat_amount: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LiveChatPage {
    pub messages: Vec<LiveChatMessage>,
    pub continuation: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct YtComment {
    pub id: String,
    pub author: String,
    pub avatar: Option<String>,
    pub published: String,
    pub text: String,
    pub attachment_url: Option<String>,
    pub likes: String,
    pub likes_liked: String,
    pub replies: String,
    pub liked: bool,
    pub disliked: bool,
    pub like_action: Option<String>,
    pub unlike_action: Option<String>,
    pub dislike_action: Option<String>,
    pub undislike_action: Option<String>,
    pub replies_token: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct YtCommentsPage {
    pub total_text: String,
    pub comments: Vec<YtComment>,
    pub continuation: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WatchData {
    pub video_id: String,
    pub title: String,
    pub views_text: String,
    pub published_text: String,
    pub description: String,
    pub channel_name: String,
    pub channel_id: Option<String>,
    pub channel_avatar: Option<String>,
    pub subscriber_count: String,
    pub subscribed: bool,
    pub like_count: String,
    pub liked: bool,
    pub disliked: bool,
    pub chapters: Vec<Chapter>,
    pub up_next: Vec<VideoCard>,
    pub up_next_continuation: Option<String>,
    pub comments_token: Option<String>,
    pub live_chat_token: Option<String>,
    pub is_live: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChannelTab {
    pub title: String,
    pub params: Option<String>,
    pub selected: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubscribedChannel {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub has_new: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChannelData {
    pub id: String,
    pub name: String,
    pub handle: String,
    pub avatar: Option<String>,
    pub banner: Option<String>,
    pub subscribers: String,
    pub description: String,
    pub subscribed: bool,
    pub tabs: Vec<ChannelTab>,
    pub videos: Vec<VideoCard>,
    pub shorts: Vec<VideoCard>,
    pub continuation: Option<String>,
}

// ---------------------------------------------------------------------------- API Calls

fn seen_home_path() -> std::path::PathBuf {
    crate::data_dir().join("yt-seen-home.json")
}

fn load_seen_home() -> Vec<String> {
    std::fs::read(seen_home_path())
        .ok()
        .and_then(|b| serde_json::from_slice::<Vec<String>>(&b).ok())
        .unwrap_or_default()
}

fn save_seen_home(ids: &[String]) {
    let p = seen_home_path();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(bytes) = serde_json::to_vec(ids) {
        let _ = std::fs::write(p, bytes);
    }
}

pub async fn home(api: &Api, continuation: Option<&str>, auth: bool) -> anyhow::Result<FeedPage> {
    if let Some(token) = continuation {
        let resp = api.call_web("browse", json!({ "continuation": token }), auth).await?;
        return Ok(parse_feed(&resp));
    }

    // Fetch fresh `GET https://www.youtube.com/` `ytInitialData` (just like opening YouTube
    // in a browser) so YouTube's server generates a brand-new Home recommendation batch;
    // fall back to `youtubei/v1/browse` if HTML parsing ever fails.
    let resp = match api.fetch_web_home(auth).await {
        Ok(v) => v,
        Err(e) => {
            log::debug!("fetch_web_home fallback to browse: {e:#}");
            api.refresh_web_visitor().await;
            api.call_web("browse", json!({ "browseId": "FEwhat_to_watch" }), auth).await?
        }
    };
    let mut page = parse_feed(&resp);

    // Promote unseen recommendations above previously-shown Home videos (matching
    // real YouTube's impression-based refresh across app launches and reloads).
    let mut seen = load_seen_home();
    let seen_set: std::collections::HashSet<String> = seen.iter().cloned().collect();

    // If most of page 1 was already shown in a previous open, pull up to 3 continuation
    // pages automatically so the user immediately gets a fresh top feed.
    for _ in 0..3 {
        let unseen_count = page.videos.iter().filter(|v| !seen_set.contains(&v.video_id)).count();
        if unseen_count >= 18 {
            break;
        }
        let Some(tok) = page.continuation.clone() else { break };
        let Ok(next_resp) = api.call_web("browse", json!({ "continuation": tok }), auth).await else { break };
        let next_page = parse_feed(&next_resp);
        for v in next_page.videos {
            if !page.videos.iter().any(|e| e.video_id == v.video_id) {
                page.videos.push(v);
            }
        }
        for s in next_page.shorts {
            if !page.shorts.iter().any(|e| e.video_id == s.video_id) {
                page.shorts.push(s);
            }
        }
        page.continuation = next_page.continuation;
    }

    let (mut fresh_v, mut old_v): (Vec<_>, Vec<_>) = page.videos.into_iter().partition(|v| !seen_set.contains(&v.video_id));
    let (mut fresh_s, mut old_s): (Vec<_>, Vec<_>) = page.shorts.into_iter().partition(|s| !seen_set.contains(&s.video_id));

    // Rotate any fallback previously-seen items by current time so the top row never repeats identically.
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as usize)
        .unwrap_or(1);
    if !old_v.is_empty() {
        let r = seed % old_v.len();
        old_v.rotate_left(r);
    }
    if !old_s.is_empty() {
        let r = seed % old_s.len();
        old_s.rotate_left(r);
    }

    fresh_v.extend(old_v);
    fresh_s.extend(old_s);
    page.videos = fresh_v;
    page.shorts = fresh_s;

    // Record the top displayed videos & shorts so the next open advances to a fresh batch.
    let displayed: Vec<String> = page
        .videos
        .iter()
        .take(24)
        .map(|v| v.video_id.clone())
        .chain(page.shorts.iter().take(6).map(|s| s.video_id.clone()))
        .collect();
    if !displayed.is_empty() {
        for id in displayed {
            if !seen.contains(&id) {
                seen.push(id);
            }
        }
        if seen.len() > 180 {
            let drain = seen.len() - 180;
            seen.drain(..drain);
        }
        save_seen_home(&seen);
    }

    Ok(page)
}

pub async fn subscriptions(api: &Api, continuation: Option<&str>) -> anyhow::Result<FeedPage> {
    let body = match continuation {
        Some(token) => json!({ "continuation": token }),
        None => json!({ "browseId": "FEsubscriptions" }),
    };
    let resp = api.call_web("browse", body, true).await?;
    Ok(parse_feed(&resp))
}

pub async fn history(api: &Api, query: Option<&str>, continuation: Option<&str>) -> anyhow::Result<HistoryPage> {
    let body = match continuation {
        Some(token) => json!({ "continuation": token }),
        None => {
            let mut b = json!({ "browseId": "FEhistory" });
            if let Some(q) = query.filter(|s| !s.trim().is_empty()) {
                b["query"] = json!(q.trim());
            }
            b
        }
    };
    let resp = api.call_web("browse", body, true).await?;
    Ok(parse_history(&resp))
}

fn parse_reel_sequence(root: &Value) -> FeedPage {
    let mut out = FeedPage::default();
    if let Some(entries) = root["entries"].as_array() {
        for entry in entries {
            let Some(ep) = entry["command"].get("reelWatchEndpoint") else { continue };
            let Some(vid) = ep["videoId"].as_str().filter(|s| !s.is_empty()) else { continue };
            // Skip interleaved ad creatives (same filter as Flow's ReelSequencePage.kt).
            if ep["videoType"].as_str() == Some("REEL_VIDEO_TYPE_AD")
                || ep["adClientParams"]["isAd"].as_bool() == Some(true)
            {
                continue;
            }
            if out.videos.iter().any(|v| v.video_id == vid) {
                continue;
            }
            let thumb = best_thumb(&ep["thumbnail"]).unwrap_or_else(|| format!("https://i.ytimg.com/vi/{vid}/oar2.jpg"));
            out.videos.push(VideoCard {
                video_id: vid.to_owned(),
                title: String::new(),
                channel_name: String::new(),
                channel_id: None,
                channel_avatar: None,
                thumbnail: thumb,
                duration_text: String::new(),
                views_text: String::new(),
                published_text: String::new(),
                is_live: false,
                ..Default::default()
            });
        }
    }
    out.continuation = root["continuation"]
        .as_str()
        .or_else(|| root["continuationEndpoint"]["continuationCommand"]["token"].as_str())
        .or_else(|| root["continuationEndpoint"]["reelWatchSequenceEndpoint"]["sequenceParams"].as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    out
}

async fn call_ios_reel_sequence(sequence_params: &str, visitor_data: &str) -> anyhow::Result<Value> {
    let mut client = json!({
        "clientName": "IOS",
        "clientVersion": "20.10.4",
        "deviceMake": "Apple",
        "deviceModel": "iPhone16,2",
        "osName": "iPhone",
        "osVersion": "18.3.2.22D82",
        "hl": "en",
        "gl": "US",
    });
    if !visitor_data.is_empty() {
        client["visitorData"] = json!(visitor_data);
    }
    let body = json!({
        "context": { "client": client },
        "sequenceParams": sequence_params,
    });
    let mut req = crate::proxy::http()
        .post("https://www.youtube.com/youtubei/v1/reel/reel_watch_sequence?prettyPrint=false")
        .header("User-Agent", "com.google.ios.youtube/20.10.4 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X;)")
        .header("X-YouTube-Client-Name", "5")
        .header("X-YouTube-Client-Version", "20.10.4")
        .timeout(std::time::Duration::from_secs(15));
    if !visitor_data.is_empty() {
        req = req.header("X-Goog-Visitor-Id", visitor_data);
    }
    Ok(req.json(&body).send().await?.error_for_status()?.json().await?)
}

pub async fn shorts(api: &Api, continuation: Option<&str>, auth: bool) -> anyhow::Result<FeedPage> {
    // Use YouTube's real vertical Shorts feed (`reel/reel_watch_sequence`, seedless token
    // `CA8%3D`, IOS client first just like Flow) so Shorts ONLY plays real 9:16 vertical Shorts.
    let seq = continuation.unwrap_or("CA8%3D");
    let visitor = api.visitor_data(false).await.unwrap_or_default();
    let first = match call_ios_reel_sequence(seq, &visitor).await {
        Ok(v) => Ok(v),
        Err(_) => api.call_web("reel/reel_watch_sequence", json!({ "sequenceParams": seq }), auth).await,
    };
    if let Ok(resp) = first {
        let mut page = parse_reel_sequence(&resp);
        // The seedless `CA8%3D` first page often returns 1 seed entry + a continuation for
        // the next 15–25 reels; follow it once so the user gets a full vertical queue immediately.
        if continuation.is_none()
            && page.videos.len() < 8
            && let Some(next_tok) = page.continuation.clone()
        {
            let second = match call_ios_reel_sequence(&next_tok, &visitor).await {
                Ok(v) => Ok(v),
                Err(_) => api.call_web("reel/reel_watch_sequence", json!({ "sequenceParams": next_tok }), auth).await,
            };
            if let Ok(resp2) = second {
                let p2 = parse_reel_sequence(&resp2);
                for v in p2.videos {
                    if !page.videos.iter().any(|e| e.video_id == v.video_id) {
                        page.videos.push(v);
                    }
                }
                page.continuation = p2.continuation;
            }
        }
        if !page.videos.is_empty() {
            return Ok(page);
        }
    }

    // Fallback: only keep genuine vertical Shorts (`page.shorts`), NEVER mix normal 16:9 `page.videos`!
    let body = match continuation {
        Some(token) => json!({ "continuation": token }),
        None => json!({ "query": "#shorts", "params": "EgIQAQ%3D%3D" }),
    };
    let resp = api.call_web("search", body, auth).await?;
    let mut page = parse_feed(&resp);
    page.videos = std::mem::take(&mut page.shorts);
    Ok(page)
}

pub async fn browse_feed(api: &Api, browse_id: &str, continuation: Option<&str>, auth: bool) -> anyhow::Result<FeedPage> {
    let body = match continuation {
        Some(token) => json!({ "continuation": token }),
        None => json!({ "browseId": browse_id }),
    };
    let resp = api.call_web("browse", body, auth).await?;
    Ok(parse_feed(&resp))
}

pub async fn playlists(api: &Api, continuation: Option<&str>) -> anyhow::Result<PlaylistsPage> {
    let body = match continuation {
        Some(token) => json!({ "continuation": token }),
        None => json!({ "browseId": "FEplaylist_aggregation" }),
    };
    let resp = api.call_web("browse", body, true).await?;
    Ok(parse_playlists(&resp))
}

pub async fn playlist_detail(api: &Api, browse_id: &str, continuation: Option<&str>, auth: bool) -> anyhow::Result<PlaylistDetail> {
    let normalized = if browse_id.starts_with("VL") { browse_id.to_owned() } else { format!("VL{browse_id}") };
    let body = match continuation {
        Some(token) => json!({ "continuation": token }),
        None => json!({ "browseId": normalized }),
    };
    let resp = api.call_web("browse", body, auth).await?;
    Ok(parse_playlist_detail(&resp, browse_id))
}

/// Fetch the signed-in user's subscribed channels for the left sidebar (`youtubei/v1/guide`).
pub async fn guide_subscriptions(api: &Api) -> anyhow::Result<Vec<SubscribedChannel>> {
    let resp = api.call_web("guide", json!({}), true).await?;
    Ok(parse_guide_subscriptions(&resp))
}

pub async fn search(api: &Api, query: &str, params: Option<&str>, continuation: Option<&str>, auth: bool) -> anyhow::Result<FeedPage> {
    let body = match continuation {
        Some(token) => json!({ "continuation": token }),
        None => {
            let mut b = json!({ "query": query });
            if let Some(p) = params {
                b["params"] = json!(p);
            }
            b
        }
    };
    let resp = api.call_web("search", body, auth).await?;
    Ok(parse_feed(&resp))
}

pub async fn notifications(api: &Api) -> anyhow::Result<Vec<NotificationItem>> {
    let resp = api
        .call_web(
            "notification/get_notification_menu",
            json!({ "notificationsMenuRequestType": "NOTIFICATIONS_MENU_REQUEST_TYPE_INBOX" }),
            true,
        )
        .await?;
    let mut items = parse_notifications(&resp);
    // YouTube frequently returns a lazy continuation token on the first inbox request; follow it once.
    if items.is_empty()
        && let Some(tok) = find_notification_continuation(&resp)
        && let Ok(resp2) = api
            .call_web(
                "notification/get_notification_menu",
                json!({
                    "ctoken": tok,
                    "continuation": tok,
                    "notificationsMenuRequestType": "NOTIFICATIONS_MENU_REQUEST_TYPE_INBOX"
                }),
                true,
            )
            .await
    {
        items = parse_notifications(&resp2);
    }
    log::info!("yt notifications: {} item(s)", items.len());
    Ok(items)
}

pub async fn live_chat(api: &Api, continuation: &str, auth: bool) -> anyhow::Result<LiveChatPage> {
    let resp = api.call_web("live_chat/get_live_chat", json!({ "continuation": continuation }), auth).await?;
    Ok(parse_live_chat(&resp))
}

pub async fn live_chat_replay(api: &Api, continuation: &str, offset_ms: u64, auth: bool) -> anyhow::Result<LiveChatPage> {
    let resp = api
        .call_web(
            "live_chat/get_live_chat_replay",
            json!({
                "continuation": continuation,
                "currentPlayerState": { "playerOffsetMs": offset_ms.to_string() }
            }),
            auth,
        )
        .await?;
    Ok(parse_live_chat(&resp))
}

pub async fn watch(api: &Api, video_id: &str, auth: bool) -> anyhow::Result<WatchData> {
    let resp = api.call_web("next", json!({ "videoId": video_id }), auth).await?;
    Ok(parse_watch(&resp, video_id))
}

/// Fetch the next page of Watch "Up Next" recommendations via `next` continuation.
pub async fn up_next(api: &Api, continuation: &str, auth: bool) -> anyhow::Result<FeedPage> {
    let resp = api.call_web("next", json!({ "continuation": continuation }), auth).await?;
    Ok(parse_feed(&resp))
}

pub async fn comments(api: &Api, continuation: &str, auth: bool) -> anyhow::Result<YtCommentsPage> {
    let resp = api.call_web("next", json!({ "continuation": continuation }), auth).await?;
    Ok(parse_comments(&resp))
}

pub async fn comment_action(api: &Api, action: &str) -> anyhow::Result<()> {
    api.call_web("comment/perform_comment_action", json!({ "actions": [action] }), true).await?;
    Ok(())
}

pub async fn channel(api: &Api, channel_id: &str, params: Option<&str>, continuation: Option<&str>, auth: bool) -> anyhow::Result<ChannelData> {
    let body = match continuation {
        Some(token) => json!({ "continuation": token }),
        None => {
            let mut b = json!({ "browseId": channel_id });
            if let Some(p) = params {
                b["params"] = json!(p);
            }
            b
        }
    };
    let resp = api.call_web("browse", body, auth).await?;
    Ok(parse_channel(&resp, channel_id))
}

pub async fn subscribe(api: &Api, channel_id: &str, do_subscribe: bool) -> anyhow::Result<()> {
    let endpoint = if do_subscribe { "subscription/subscribe" } else { "subscription/unsubscribe" };
    api.call_web(endpoint, json!({ "channelIds": [channel_id] }), true).await?;
    Ok(())
}

/// `Some(true)` = like, `Some(false)` = dislike, `None` = remove rating.
pub async fn rate_video(api: &Api, video_id: &str, like: Option<bool>) -> anyhow::Result<()> {
    let endpoint = match like {
        Some(true) => "like/like",
        Some(false) => "like/dislike",
        None => "like/removelike",
    };
    api.call_web(endpoint, json!({ "target": { "videoId": video_id } }), true).await?;
    Ok(())
}

/// Add a video to Watch later (`WL`) or any user playlist.
pub async fn save_to_playlist(api: &Api, playlist_id: &str, video_id: &str) -> anyhow::Result<()> {
    let clean_id = playlist_id.strip_prefix("VL").unwrap_or(playlist_id);
    api.call_web(
        "browse/edit_playlist",
        json!({
            "playlistId": clean_id,
            "actions": [{ "action": "ACTION_ADD_VIDEO", "addedVideoId": video_id }]
        }),
        true,
    )
    .await?;
    Ok(())
}

/// Create a new private YouTube playlist containing `video_id`.
pub async fn create_playlist(api: &Api, title: &str, video_id: &str) -> anyhow::Result<String> {
    let v = api
        .call_web(
            "playlist/create",
            json!({
                "title": title,
                "privacyStatus": "PRIVATE",
                "videoIds": [video_id]
            }),
            true,
        )
        .await?;
    Ok(v["playlistId"].as_str().unwrap_or_default().to_owned())
}

/// Report watch playback & watchtime to YouTube as the signed-in Google account so every video
/// watched in `youtube-rs` (with its resume timestamp) syncs directly into real YouTube Watch History.
pub async fn report_watch_history(api: &Api, video_id: &str, position_secs: f64) -> anyhow::Result<()> {
    let Some(account) = api.account() else { return Ok(()) };
    let player_resp = api.call_web("player", json!({ "videoId": video_id }), true).await?;
    let tracking = &player_resp["playbackTracking"];
    let cpn_raw = uuid::Uuid::new_v4().simple().to_string();
    let cpn = &cpn_raw[..16];

    let ping = |base_url: &str, extra: &str| {
        let sep = if base_url.contains('?') { '&' } else { '?' };
        let url = format!("{base_url}{sep}cpn={cpn}&ver=2&c=WEB&el=detailpage&ns=yt{extra}");
        let req = crate::proxy::http()
            .get(&url)
            .header("User-Agent", crate::webmusic::UA)
            .header("Origin", "https://www.youtube.com")
            .header("Referer", "https://www.youtube.com/")
            .timeout(std::time::Duration::from_secs(8));
        account.sign(req, "https://www.youtube.com")
    };

    if let Some(pb) = tracking["videostatsPlaybackUrl"]["baseUrl"].as_str()
        && let Ok(req) = ping(pb, "")
    {
        let _ = req.send().await;
    }
    if let Some(wt) = tracking["videostatsWatchtimeUrl"]["baseUrl"].as_str() {
        let et = position_secs.max(1.0);
        let st = (et - 10.0).max(0.0);
        let extra = format!("&cmt={et:.1}&st={st:.1}&et={et:.1}&state=playing&final=1");
        if let Ok(req) = ping(wt, &extra) {
            let _ = req.send().await;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------- JSON Helpers

fn text(v: &Value) -> String {
    if let Some(s) = v.as_str() {
        return s.to_owned();
    }
    if let Some(s) = v["simpleText"].as_str() {
        return s.to_owned();
    }
    if let Some(s) = v["content"].as_str() {
        return s.to_owned();
    }
    if let Some(runs) = v["runs"].as_array() {
        return runs.iter().filter_map(|r| r["text"].as_str()).collect();
    }
    String::new()
}

fn find_channel_browse_id(v: &Value) -> Option<String> {
    match v {
        Value::Array(arr) => arr.iter().find_map(find_channel_browse_id),
        Value::Object(map) => {
            if let Some(id) = map.get("browseEndpoint").and_then(|b| b["browseId"].as_str())
                && id.starts_with("UC")
            {
                return Some(id.to_owned());
            }
            map.values().find_map(find_channel_browse_id)
        }
        _ => None,
    }
}

fn best_thumb(v: &Value) -> Option<String> {
    let arr = v["thumbnails"].as_array().or_else(|| v["sources"].as_array()).or_else(|| v.as_array())?;
    arr.iter()
        .max_by_key(|t| t["width"].as_u64().unwrap_or(0))
        .and_then(|t| t["url"].as_str())
        .map(normalize_url)
}

fn normalize_url(url: &str) -> String {
    if url.starts_with("//") { format!("https:{url}") } else { url.to_owned() }
}

fn fallback_thumb(video_id: &str) -> String {
    format!("https://i.ytimg.com/vi/{video_id}/hq720.jpg")
}

fn continuation_token(v: &Value) -> Option<String> {
    v["continuationEndpoint"]["continuationCommand"]["token"]
        .as_str()
        .or_else(|| v["nextContinuationData"]["continuation"].as_str())
        .or_else(|| v["button"]["buttonRenderer"]["command"]["continuationCommand"]["token"].as_str())
        .or_else(|| {
            v["continuationEndpoint"]["commandExecutorCommand"]["commands"]
                .as_array()?
                .iter()
                .find_map(|c| c["continuationCommand"]["token"].as_str())
        })
        .map(str::to_owned)
}

// ---------------------------------------------------------------------------- Video Card Extraction

fn parse_video_renderer(v: &Value) -> Option<VideoCard> {
    let video_id = v["videoId"].as_str()?.to_owned();
    if video_id.is_empty() {
        return None;
    }
    let title = text(&v["title"]);
    let owner = &v["ownerText"];
    let short_byline = &v["shortBylineText"];
    let long_byline = &v["longBylineText"];
    let channel_src = if !text(owner).is_empty() {
        owner
    } else if !text(short_byline).is_empty() {
        short_byline
    } else {
        long_byline
    };
    let channel_name = text(channel_src);
    let channel_id = channel_src["runs"][0]["navigationEndpoint"]["browseEndpoint"]["browseId"]
        .as_str()
        .map(str::to_owned);
    let channel_avatar = best_thumb(&v["channelThumbnailSupportedRenderers"]["channelThumbnailWithLinkRenderer"]["thumbnail"])
        .or_else(|| best_thumb(&v["channelThumbnail"]));
    let thumbnail = best_thumb(&v["thumbnail"]).unwrap_or_else(|| fallback_thumb(&video_id));
    let duration_text = text(&v["lengthText"]);
    let views_text = text(&v["shortViewCountText"]).if_empty_then(|| text(&v["viewCountText"]));
    let published_text = text(&v["publishedTimeText"]);
    let is_live = duration_text.is_empty()
        && (v["badges"]
            .as_array()
            .is_some_and(|b| b.iter().any(|x| x["metadataBadgeRenderer"]["style"].as_str().is_some_and(|s| s.contains("LIVE"))))
            || views_text.to_ascii_lowercase().contains("watching"));

    let description_snippet = v["detailedMetadataSnippets"]
        .as_array()
        .and_then(|arr| arr.first())
        .map(|s| text(&s["snippetText"]))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| text(&v["descriptionSnippet"]));
    let badges: Vec<String> = v["badges"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|b| b["metadataBadgeRenderer"]["label"].as_str())
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("LIVE"))
        .map(str::to_owned)
        .collect();

    Some(VideoCard {
        video_id,
        title,
        channel_name,
        channel_id,
        channel_avatar,
        thumbnail,
        duration_text,
        views_text,
        published_text,
        is_live,
        description_snippet,
        badges,
    })
}

/// Parses YouTube's newer `lockupViewModel` cards (used on Home & Up Next since 2025).
fn parse_lockup_view_model(v: &Value) -> Option<VideoCard> {
    let content_type = v["contentType"].as_str().unwrap_or("");
    if !content_type.is_empty() && !content_type.contains("VIDEO") {
        return None;
    }
    let video_id = v["contentId"]
        .as_str()
        .or_else(|| v["rendererContext"]["commandContext"]["onTap"]["innertubeCommand"]["watchEndpoint"]["videoId"].as_str())?
        .to_owned();
    if video_id.len() != 11 {
        return None;
    }
    let meta = &v["metadata"]["lockupMetadataViewModel"];
    let title = text(&meta["title"]);
    if title.is_empty() {
        return None;
    }
    let rows = meta["metadata"]["contentMetadataViewModel"]["metadataRows"].as_array();
    let mut parts: Vec<String> = Vec::new();
    if let Some(rows) = rows {
        for row in rows {
            if let Some(mp) = row["metadataParts"].as_array() {
                for p in mp {
                    let s = text(&p["text"]);
                    if !s.is_empty() {
                        parts.push(s);
                    }
                }
            }
        }
    }
    let channel_name = parts.first().cloned().unwrap_or_default();
    let views_text = parts.get(1).cloned().unwrap_or_default();
    let published_text = parts.get(2).cloned().unwrap_or_default();
    let channel_id = meta["image"]["decoratedAvatarViewModel"]["rendererContext"]["commandContext"]["onTap"]["innertubeCommand"]["browseEndpoint"]["browseId"]
        .as_str()
        .map(str::to_owned)
        .or_else(|| find_channel_browse_id(meta));
    let channel_avatar = best_thumb(&meta["image"]["decoratedAvatarViewModel"]["avatar"]["avatarViewModel"]["image"]);
    let thumb_vm = &v["contentImage"]["thumbnailViewModel"];
    let thumbnail = best_thumb(&thumb_vm["image"]).unwrap_or_else(|| fallback_thumb(&video_id));
    let duration_text = thumb_vm["overlays"]
        .as_array()
        .and_then(|arr| {
            arr.iter().find_map(|o| {
                o["thumbnailOverlayBadgeViewModel"]["thumbnailBadges"]
                    .as_array()
                    .or_else(|| o["thumbnailBottomOverlayViewModel"]["badges"].as_array())?
                    .iter()
                    .find_map(|b| b["thumbnailBadgeViewModel"]["text"].as_str().map(str::to_owned))
            })
        })
        .unwrap_or_default();
    let is_live = duration_text.eq_ignore_ascii_case("LIVE");

    Some(VideoCard {
        video_id,
        title,
        channel_name,
        channel_id,
        channel_avatar,
        thumbnail,
        duration_text,
        views_text,
        published_text,
        is_live,
        ..Default::default()
    })
}

/// Parse YouTube's `FEplaylist_aggregation` response into playlist cards.
pub fn parse_playlists(root: &Value) -> PlaylistsPage {
    let mut out = PlaylistsPage::default();
    let mut seen = std::collections::HashSet::new();
    walk_playlists(root, &mut out, &mut seen);
    out
}

fn walk_playlists(v: &Value, out: &mut PlaylistsPage, seen: &mut std::collections::HashSet<String>) {
    match v {
        Value::Array(arr) => {
            for x in arr {
                walk_playlists(x, out, seen);
            }
        }
        Value::Object(map) => {
            if let Some(chip) = map.get("chipCloudChipRenderer") {
                let title = text(&chip["text"]);
                if !title.is_empty() {
                    let selected = chip["isSelected"].as_bool().unwrap_or(false);
                    let continuation = chip["navigationEndpoint"]["continuationCommand"]["token"].as_str().map(str::to_owned);
                    out.chips.push(FeedChip { title, continuation, selected });
                }
                return;
            }
            if let Some(cont) = map.get("continuationItemRenderer") {
                if let Some(tok) = continuation_token(cont) {
                    out.continuation = Some(tok);
                }
                return;
            }
            if let Some(cont) = map.get("nextContinuationData") {
                if let Some(tok) = cont["continuation"].as_str() {
                    out.continuation = Some(tok.to_owned());
                }
                return;
            }
            if let Some(lvm) = map.get("lockupViewModel") {
                if let Some(card) = parse_playlist_lockup(lvm)
                    && seen.insert(card.id.clone())
                {
                    out.playlists.push(card);
                }
                return;
            }
            for key in ["playlistRenderer", "gridPlaylistRenderer"] {
                if let Some(pr) = map.get(key) {
                    if let Some(card) = parse_playlist_renderer(pr)
                        && seen.insert(card.id.clone())
                    {
                        out.playlists.push(card);
                    }
                    return;
                }
            }
            for child in map.values() {
                walk_playlists(child, out, seen);
            }
        }
        _ => {}
    }
}

fn parse_playlist_lockup(v: &Value) -> Option<PlaylistCard> {
    let id = v["contentId"].as_str()?.to_owned();
    if id.is_empty() {
        return None;
    }
    let meta = &v["metadata"]["lockupMetadataViewModel"];
    let title = text(&meta["title"]);
    if title.is_empty() {
        return None;
    }
    let mut parts = Vec::new();
    if let Some(rows) = meta["metadata"]["contentMetadataViewModel"]["metadataRows"].as_array() {
        for r in rows {
            if let Some(mp) = r["metadataParts"].as_array() {
                for p in mp {
                    let s = text(&p["text"]);
                    if !s.is_empty() && !s.eq_ignore_ascii_case("View full playlist") && !s.eq_ignore_ascii_case("View full course") {
                        parts.push(s);
                    }
                }
            }
        }
    }
    let thumb_vm = &v["contentImage"]["collectionThumbnailViewModel"]["primaryThumbnail"]["thumbnailViewModel"];
    let fallback_vm = &v["contentImage"]["thumbnailViewModel"];
    let thumbnail = best_thumb(&thumb_vm["image"])
        .or_else(|| best_thumb(&fallback_vm["image"]))
        .unwrap_or_default();
    let count_text = thumb_vm["overlays"]
        .as_array()
        .or_else(|| fallback_vm["overlays"].as_array())
        .and_then(|arr| {
            arr.iter().find_map(|o| {
                o["thumbnailOverlayBadgeViewModel"]["thumbnailBadges"]
                    .as_array()?
                    .iter()
                    .find_map(|b| b["thumbnailBadgeViewModel"]["text"].as_str().map(str::to_owned))
            })
        })
        .unwrap_or_default();
    Some(PlaylistCard { id, title, subtitle: parts.join(" · "), count_text, thumbnail })
}

fn parse_playlist_renderer(v: &Value) -> Option<PlaylistCard> {
    let id = v["playlistId"].as_str()?.to_owned();
    let title = text(&v["title"]);
    if id.is_empty() || title.is_empty() {
        return None;
    }
    let count_text = text(&v["videoCountShortText"])
        .if_empty_then(|| v["videoCount"].as_str().map(|n| format!("{n} videos")).unwrap_or_default());
    let subtitle = text(&v["shortBylineText"]).if_empty_then(|| text(&v["publishedTimeText"]));
    let thumbnail = best_thumb(&v["thumbnail"])
        .or_else(|| v["thumbnails"].as_array().and_then(|a| a.first()).and_then(best_thumb))
        .unwrap_or_default();
    Some(PlaylistCard { id, title, subtitle, count_text, thumbnail })
}

/// Parse YouTube's playlist detail (`VLWL`, `VLLL`, `VLPL...`) into hero metadata + video rows.
pub fn parse_playlist_detail(root: &Value, id: &str) -> PlaylistDetail {
    let mut detail = PlaylistDetail { id: id.to_owned(), ..Default::default() };

    if let Some(hdr) = root["header"].get("playlistHeaderRenderer") {
        detail.title = text(&hdr["title"]);
        detail.owner = text(&hdr["ownerText"]);
        let mut stats = Vec::new();
        if let Some(arr) = hdr["stats"].as_array() {
            for s in arr {
                let t = text(s);
                if !t.is_empty() {
                    stats.push(t);
                }
            }
        }
        let num = text(&hdr["numVideosText"]);
        if stats.is_empty() && !num.is_empty() {
            stats.push(num);
        }
        detail.stats = stats.join("  •  ");
        detail.cover = best_thumb(&hdr["playlistHeaderBanner"]["heroPlaylistThumbnailRenderer"]["thumbnail"]);
    } else if let Some(ph) = root["header"].get("pageHeaderRenderer") {
        detail.title = ph["pageTitle"].as_str().unwrap_or_default().to_owned();
        let vm = &ph["content"]["pageHeaderViewModel"];
        detail.cover = best_thumb(&vm["heroImage"]["contentPreviewImageViewModel"]["image"]);
        let mut stats = Vec::new();
        if let Some(rows) = vm["metadata"]["contentMetadataViewModel"]["metadataRows"].as_array() {
            for (idx, r) in rows.iter().enumerate() {
                if let Some(parts) = r["metadataParts"].as_array() {
                    for p in parts {
                        let s = text(&p["text"]);
                        if !s.is_empty() {
                            if idx == 0 && detail.owner.is_empty() {
                                detail.owner = s;
                            } else {
                                stats.push(s);
                            }
                        }
                    }
                }
            }
        }
        detail.stats = stats.join("  •  ");
    }

    let feed = parse_feed(root);
    if detail.cover.is_none() {
        detail.cover = feed.videos.first().map(|v| v.thumbnail.clone());
    }
    detail.videos = feed.videos;
    detail.continuation = feed.continuation;
    detail
}

/// Parse YouTube's `FEhistory` response into date-grouped sections (`Today`, `Yesterday`, ...)
/// with separate horizontal `shorts` shelves and regular `videos` rows.
pub fn parse_history(root: &Value) -> HistoryPage {
    let mut out = HistoryPage::default();
    let mut seen = std::collections::HashSet::new();
    walk_history(root, &mut out, &mut seen);
    // Fallback if YouTube returned flat cards without itemSectionRenderer headers.
    if out.sections.is_empty() {
        let flat = parse_feed(root);
        if !flat.videos.is_empty() || !flat.shorts.is_empty() {
            let mut sec = HistorySection { title: "Recent".into(), shorts: flat.shorts, ..Default::default() };
            for v in flat.videos {
                if v.duration_text == "SHORTS" {
                    sec.shorts.push(v);
                } else {
                    sec.videos.push(v);
                }
            }
            out.sections.push(sec);
        }
        if out.continuation.is_none() {
            out.continuation = flat.continuation;
        }
    }
    out
}

fn walk_history(v: &Value, out: &mut HistoryPage, seen: &mut std::collections::HashSet<String>) {
    match v {
        Value::Array(arr) => {
            for item in arr {
                walk_history(item, out, seen);
            }
        }
        Value::Object(map) => {
            if let Some(cont) = map.get("continuationItemRenderer") {
                if let Some(tok) = continuation_token(cont) {
                    out.continuation = Some(tok);
                }
                return;
            }
            if let Some(cont) = map.get("nextContinuationData") {
                if let Some(tok) = cont["continuation"].as_str() {
                    out.continuation = Some(tok.to_owned());
                }
                return;
            }
            if let Some(isr) = map.get("itemSectionRenderer") {
                let header = text(&isr["header"]["itemSectionHeaderRenderer"]["title"]);
                let mut feed = FeedPage::default();
                walk_feed(&isr["contents"], &mut feed, seen, true);
                if feed.continuation.is_some() {
                    out.continuation = feed.continuation;
                }
                if !feed.videos.is_empty() || !feed.shorts.is_empty() {
                    let mut shorts = feed.shorts;
                    let mut videos = Vec::new();
                    for card in feed.videos {
                        if card.duration_text == "SHORTS" {
                            shorts.push(card);
                        } else {
                            videos.push(card);
                        }
                    }
                    if header.is_empty()
                        && let Some(last) = out.sections.last_mut()
                    {
                        last.shorts.extend(shorts);
                        last.videos.extend(videos);
                    } else {
                        out.sections.push(HistorySection {
                            title: if header.is_empty() { "Recent".into() } else { header },
                            shorts,
                            videos,
                        });
                    }
                }
                return;
            }
            for child in map.values() {
                walk_history(child, out, seen);
            }
        }
        _ => {}
    }
}

/// Recursively collects video cards, chips, and the last continuation token from any
/// YouTube `WEB` browse/search/continuation response.
pub fn parse_feed(root: &Value) -> FeedPage {
    let mut page = FeedPage::default();
    let mut seen = std::collections::HashSet::new();
    walk_feed(root, &mut page, &mut seen, true);
    page
}

fn walk_feed(v: &Value, out: &mut FeedPage, seen: &mut std::collections::HashSet<String>, allow_continuation: bool) {
    match v {
        Value::Array(arr) => {
            for item in arr {
                walk_feed(item, out, seen, allow_continuation);
            }
        }
        Value::Object(map) => {
            if let Some(chip) = map.get("chipCloudChipRenderer") {
                let title = text(&chip["text"]);
                if !title.is_empty() {
                    let selected = chip["isSelected"].as_bool().unwrap_or(false);
                    let continuation = chip["navigationEndpoint"]["continuationCommand"]["token"].as_str().map(str::to_owned);
                    out.chips.push(FeedChip { title, continuation, selected });
                }
                return;
            }
            if let Some(cont) = map.get("continuationItemRenderer") {
                if allow_continuation && let Some(tok) = continuation_token(cont) {
                    out.continuation = Some(tok);
                }
                return;
            }
            if let Some(cont) = map.get("nextContinuationData") {
                if allow_continuation && let Some(tok) = cont["continuation"].as_str() {
                    out.continuation = Some(tok.to_owned());
                }
                return;
            }
            for key in ["videoRenderer", "compactVideoRenderer", "gridVideoRenderer", "playlistVideoRenderer"] {
                if let Some(vr) = map.get(key) {
                    if let Some(card) = parse_video_renderer(vr)
                        && seen.insert(card.video_id.clone())
                    {
                        out.videos.push(card);
                    }
                    return;
                }
            }
            if let Some(lvm) = map.get("lockupViewModel") {
                if let Some(card) = parse_lockup_view_model(lvm)
                    && seen.insert(card.video_id.clone())
                {
                    out.videos.push(card);
                }
                return;
            }
            if let Some(svm) = map.get("shortsLockupViewModel") {
                if let Some(card) = parse_shorts_lockup(svm)
                    && seen.insert(card.video_id.clone())
                {
                    out.shorts.push(card);
                }
                return;
            }
            if let Some(rir) = map.get("reelItemRenderer") {
                if let Some(card) = parse_reel_item(rir)
                    && seen.insert(card.video_id.clone())
                {
                    out.shorts.push(card);
                }
                return;
            }
            for (k, child) in map {
                let child_allow = allow_continuation
                    && !matches!(
                        k.as_str(),
                        "reelShelfRenderer" | "horizontalCardListRenderer" | "horizontalListRenderer" | "richShelfRenderer"
                    );
                walk_feed(child, out, seen, child_allow);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------- Watch Page Parser

pub fn parse_watch(root: &Value, video_id: &str) -> WatchData {
    let mut data = WatchData { video_id: video_id.to_owned(), ..Default::default() };

    let two_col = &root["contents"]["twoColumnWatchNextResults"];
    let primary_items = two_col["results"]["results"]["contents"].as_array();
    if let Some(items) = primary_items {
        for item in items {
            if let Some(primary) = item.get("videoPrimaryInfoRenderer") {
                data.title = text(&primary["title"]);
                data.views_text = text(&primary["viewCount"]["videoViewCountRenderer"]["viewCount"])
                    .if_empty_then(|| text(&primary["viewCount"]["videoViewCountRenderer"]["shortViewCount"]));
                data.published_text = text(&primary["dateText"]);
                // Like count from topLevelButtons (segmentedLikeDislikeButtonViewModel or toggleButtonRenderer).
                if let Some(btns) = primary["videoActions"]["menuRenderer"]["topLevelButtons"].as_array() {
                    for b in btns {
                        if let Some(seg) = b.get("segmentedLikeDislikeButtonViewModel") {
                            let like_vm = &seg["likeButtonViewModel"]["likeButtonViewModel"];
                            data.like_count = like_vm["toggleButtonViewModel"]["toggleButtonViewModel"]["defaultButtonViewModel"]["buttonViewModel"]["title"]
                                .as_str()
                                .unwrap_or_default()
                                .to_owned();
                            let st = like_vm["likeStatusEntity"]["likeStatus"].as_str();
                            data.liked = st == Some("LIKE")
                                || like_vm["toggleButtonViewModel"]["toggleButtonViewModel"]["isToggled"].as_bool().unwrap_or(false);
                            data.disliked = st == Some("DISLIKE")
                                || seg["dislikeButtonViewModel"]["dislikeButtonViewModel"]["toggleButtonViewModel"]["toggleButtonViewModel"]["isToggled"]
                                    .as_bool()
                                    .unwrap_or(false);
                        } else if let Some(tb) = b.get("toggleButtonRenderer")
                            && tb["defaultIcon"]["iconType"].as_str() == Some("LIKE")
                        {
                            data.like_count = text(&tb["defaultText"]);
                            data.liked = tb["isToggled"].as_bool().unwrap_or(false);
                        }
                    }
                }
            }
            if let Some(sec) = item.get("videoSecondaryInfoRenderer") {
                let owner = &sec["owner"]["videoOwnerRenderer"];
                data.channel_name = text(&owner["title"]);
                data.channel_id = owner["navigationEndpoint"]["browseEndpoint"]["browseId"].as_str().map(str::to_owned);
                data.channel_avatar = best_thumb(&owner["thumbnail"]);
                data.subscriber_count = text(&owner["subscriberCountText"]);
                data.subscribed = sec["subscribeButton"]["subscribeButtonRenderer"]["subscribed"].as_bool().unwrap_or(false);
                data.description = text(&sec["attributedDescription"]).if_empty_then(|| text(&sec["description"]));
            }
            // Comments continuation token in itemSectionRenderer.
            if let Some(isr) = item.get("itemSectionRenderer")
                && let Some(contents) = isr["contents"].as_array()
            {
                for c in contents {
                    if let Some(tok) = c.get("continuationItemRenderer").and_then(continuation_token) {
                        data.comments_token = Some(tok);
                    }
                }
            }
        }
    }

    // Secondary results (Up Next).
    let mut up_next_feed = FeedPage::default();
    let mut seen = std::collections::HashSet::new();
    seen.insert(video_id.to_owned());
    walk_feed(&two_col["secondaryResults"], &mut up_next_feed, &mut seen, true);
    data.up_next = up_next_feed.videos;
    data.up_next_continuation = up_next_feed.continuation;

    // Chapters from engagementPanels (macroMarkersListItemRenderer / chapterRenderer).
    walk_chapters(&root["engagementPanels"], &mut data.chapters);

    // Detect whether this stream is currently live (even before playback_plan resolves).
    if data.views_text.to_ascii_lowercase().contains("watching")
        || data.published_text.to_ascii_lowercase().contains("started streaming")
    {
        data.is_live = true;
    }

    // Live chat initial continuation token (present on live streams & VOD replays).
    if let Some(lcr) = two_col["conversationBar"].get("liveChatRenderer") {
        if lcr["isReplay"].as_bool() == Some(false) {
            data.is_live = true;
        } else if lcr["isReplay"].as_bool() == Some(true) {
            data.is_live = false;
        }
        if let Some(conts) = lcr["continuations"].as_array() {
            for c in conts {
                if let Some(tok) = c["reloadContinuationData"]["continuation"]
                    .as_str()
                    .or_else(|| c["invalidationContinuationData"]["continuation"].as_str())
                    .or_else(|| c["timedContinuationData"]["continuation"].as_str())
                {
                    data.live_chat_token = Some(tok.to_owned());
                    break;
                }
            }
        }
    }

    data
}

pub fn parse_notifications(root: &Value) -> Vec<NotificationItem> {
    let mut out = Vec::new();
    walk_notifications(root, None, &mut out);
    out
}

fn find_notification_continuation(v: &Value) -> Option<String> {
    match v {
        Value::Array(arr) => arr.iter().find_map(find_notification_continuation),
        Value::Object(map) => {
            for key in ["nextContinuationData", "reloadContinuationData"] {
                if let Some(tok) = map.get(key).and_then(|d| d["continuation"].as_str()) {
                    return Some(tok.to_owned());
                }
            }
            if let Some(tok) = map.get("continuationCommand").and_then(|c| c["token"].as_str()) {
                return Some(tok.to_owned());
            }
            map.values().find_map(find_notification_continuation)
        }
        _ => None,
    }
}

fn walk_notifications(v: &Value, section: Option<&str>, out: &mut Vec<NotificationItem>) {
    match v {
        Value::Array(arr) => {
            for x in arr {
                walk_notifications(x, section, out);
            }
        }
        Value::Object(map) => {
            if let Some(sec) = map.get("multiPageMenuNotificationSectionRenderer") {
                let sec_title = text(&sec["notificationSectionTitle"]);
                let next_sec = if sec_title.is_empty() { section } else { Some(sec_title.as_str()) };
                if let Some(items) = sec.get("items") {
                    walk_notifications(items, next_sec, out);
                }
                return;
            }
            if let Some(nr) = map.get("notificationRenderer") {
                let title = text(&nr["shortMessage"]);
                let time_text = text(&nr["sentTimeText"]);
                let video_id = nr["navigationEndpoint"]["watchEndpoint"]["videoId"]
                    .as_str()
                    .or_else(|| nr["navigationEndpoint"]["reelWatchEndpoint"]["videoId"].as_str())
                    .map(str::to_owned);
                let avatar = best_thumb(&nr["thumbnail"]);
                let thumbnail = best_thumb(&nr["videoThumbnail"]);
                let read = nr["read"].as_bool().unwrap_or(false);
                if !title.is_empty() {
                    out.push(NotificationItem {
                        title,
                        time_text,
                        video_id,
                        avatar,
                        thumbnail,
                        read,
                        section: section.map(str::to_owned),
                    });
                }
                return;
            }
            if let Some(vm) = map.get("notificationViewModel") {
                let title = text(&vm["shortMessage"]).trim().to_owned();
                let time_text = text(&vm["sentTimeText"]).trim().to_owned();
                let video_id = vm["onTap"]["innertubeCommand"]["watchEndpoint"]["videoId"]
                    .as_str()
                    .or_else(|| vm["onTap"]["innertubeCommand"]["reelWatchEndpoint"]["videoId"].as_str())
                    .map(str::to_owned);
                let avatar = best_thumb(&vm["channelThumbnail"]["image"]).or_else(|| best_thumb(&vm["thumbnail"]));
                let thumbnail = best_thumb(&vm["videoThumbnail"]["image"]).or_else(|| best_thumb(&vm["videoThumbnail"]));
                let read = vm["read"].as_bool().unwrap_or(false);
                if !title.is_empty() {
                    out.push(NotificationItem {
                        title,
                        time_text,
                        video_id,
                        avatar,
                        thumbnail,
                        read,
                        section: section.map(str::to_owned),
                    });
                }
                return;
            }
            for child in map.values() {
                walk_notifications(child, section, out);
            }
        }
        _ => {}
    }
}

pub fn parse_live_chat(root: &Value) -> LiveChatPage {
    let mut out = LiveChatPage::default();
    let cont_obj = &root["continuationContents"]["liveChatContinuation"];
    let push_msg = |item: &Value, out: &mut LiveChatPage| {
        if let Some(msg) = item.get("liveChatTextMessageRenderer") {
            let author = text(&msg["authorName"]);
            let body = text(&msg["message"]);
            let avatar = best_thumb(&msg["authorPhoto"]);
            let is_owner = msg["authorBadges"]
                .as_array()
                .is_some_and(|bs| bs.iter().any(|b| b["liveChatAuthorBadgeRenderer"]["icon"]["iconType"] == "OWNER"));
            if !body.is_empty() {
                out.messages.push(LiveChatMessage { author, avatar, text: body, is_owner, superchat_amount: None });
            }
        } else if let Some(msg) = item.get("liveChatPaidMessageRenderer") {
            let author = text(&msg["authorName"]);
            let body = text(&msg["message"]);
            let amount = text(&msg["purchaseAmountText"]);
            let avatar = best_thumb(&msg["authorPhoto"]);
            out.messages.push(LiveChatMessage {
                author,
                avatar,
                text: body,
                is_owner: false,
                superchat_amount: (!amount.is_empty()).then_some(amount),
            });
        }
    };
    if let Some(actions) = cont_obj["actions"].as_array() {
        for a in actions {
            push_msg(&a["addChatItemAction"]["item"], &mut out);
            if let Some(replay_actions) = a["replayChatItemAction"]["actions"].as_array() {
                for ra in replay_actions {
                    push_msg(&ra["addChatItemAction"]["item"], &mut out);
                }
            }
        }
    }
    if let Some(conts) = cont_obj["continuations"].as_array() {
        for c in conts {
            if let Some(tok) = c["invalidationContinuationData"]["continuation"]
                .as_str()
                .or_else(|| c["timedContinuationData"]["continuation"].as_str())
                .or_else(|| c["reloadContinuationData"]["continuation"].as_str())
                .or_else(|| c["liveChatReplayContinuationData"]["continuation"].as_str())
            {
                out.continuation = Some(tok.to_owned());
                break;
            }
        }
    }
    out
}

fn comment_token_of(cir: &Value) -> Option<String> {
    cir["continuationEndpoint"]["continuationCommand"]["token"]
        .as_str()
        .or_else(|| cir["button"]["buttonRenderer"]["command"]["continuationCommand"]["token"].as_str())
        .map(str::to_owned)
}

/// Recursively collect candidate `(width, url)` media attachment URLs,
/// strictly excluding author avatars and tiny custom emojis (<= 48px), then pick the highest-res URL.
fn collect_media_urls(v: &Value, out: &mut Vec<(u64, String)>) {
    match v {
        Value::Array(arr) => {
            for item in arr {
                collect_media_urls(item, out);
            }
        }
        Value::Object(map) => {
            if let Some(url) = map.get("url").and_then(Value::as_str)
                && (url.starts_with("http://") || url.starts_with("https://") || url.starts_with("//"))
            {
                let w = map.get("width").and_then(Value::as_u64).unwrap_or(240);
                let lower = url.to_ascii_lowercase();
                let is_emoji = lower.contains("/emoji/")
                    || lower.contains("youtube.com/s/gaming/emoji")
                    || lower.contains("fonts.gstatic.com")
                    || w <= 48;
                let is_avatar = lower.contains("=s48-")
                    || lower.contains("=s64-")
                    || lower.contains("=s88-")
                    || lower.contains("=s176-c-k-c0x00ffffff-no-rj");
                if !is_emoji && !is_avatar {
                    let abs = if url.starts_with("//") { format!("https:{url}") } else { url.to_owned() };
                    out.push((w, abs));
                }
            }
            for (k, child) in map {
                let kl = k.to_ascii_lowercase();
                // Never descend into author/avatar/channel metadata!
                if kl.contains("avatar") || kl.contains("author") || kl.contains("channel") || kl.contains("badge") || kl.contains("emoji") {
                    continue;
                }
                collect_media_urls(child, out);
            }
        }
        _ => {}
    }
}

fn scan_media_url(v: &Value) -> Option<String> {
    if v.is_null() {
        return None;
    }
    let mut urls = Vec::new();
    collect_media_urls(v, &mut urls);
    urls.into_iter()
        .max_by_key(|(w, _)| *w)
        .map(|(_, u)| u)
}

fn extract_comment_attachment(vm: &Value, e: &Value, muts: &[Value]) -> Option<String> {
    for candidate in [
        &e["properties"]["content"]["attachmentRuns"],
        &e["attachment"],
        &e["imageAttachment"],
        &e["gifAttachment"],
        &e["properties"]["attachment"],
        &vm["attachment"],
    ] {
        if let Some(url) = scan_media_url(candidate) {
            return Some(url);
        }
    }
    // Only inspect dedicated attachment entity keys (never `commentSurfaceKey` which holds author avatars).
    for key_field in ["attachmentKey", "sharedKey"] {
        if let Some(k) = vm[key_field].as_str()
            && let Some(m) = muts.iter().find(|m| m["entityKey"] == k)
            && let Some(url) = scan_media_url(&m["payload"])
        {
            return Some(url);
        }
    }
    None
}

fn parse_comment_vm(vm: &Value, muts: &[Value], replies_token: Option<String>) -> Option<YtComment> {
    let vm = if vm["commentKey"].is_null() && !vm["commentViewModel"].is_null() {
        &vm["commentViewModel"]
    } else {
        vm
    };
    let by_key = |k: &Value| k.as_str().and_then(|key| muts.iter().find(|m| m["entityKey"] == key)).map(|m| &m["payload"]);
    let e = &by_key(&vm["commentKey"])?["commentEntityPayload"];
    let body = e["properties"]["content"]["content"].as_str().unwrap_or_default().to_owned();
    let attachment_url = extract_comment_attachment(vm, e, muts);
    if body.is_empty() && attachment_url.is_none() {
        return None;
    }
    let state = by_key(&vm["toolbarStateKey"]).map(|t| &t["engagementToolbarStateEntityPayload"]);
    let surface = by_key(&vm["toolbarSurfaceKey"]).map(|p| &p["engagementToolbarSurfaceEntityPayload"]);
    let act = |k: &str| surface.and_then(|p| p[k]["innertubeCommand"]["performCommentActionEndpoint"]["action"].as_str()).map(str::to_owned);
    let id = vm["commentId"].as_str().unwrap_or_default().to_owned();
    let author = e["author"]["displayName"].as_str().unwrap_or("User").to_owned();
    let avatar = e["author"]["avatarThumbnailUrl"].as_str().map(str::to_owned);
    let published = e["properties"]["publishedTime"].as_str().unwrap_or_default().to_owned();
    let likes = e["toolbar"]["likeCountNotliked"]
        .as_str()
        .or_else(|| e["toolbar"]["likeCountA11y"].as_str())
        .unwrap_or_default()
        .to_owned();
    let likes_liked = e["toolbar"]["likeCountLiked"].as_str().unwrap_or_default().to_owned();
    let replies = e["toolbar"]["replyCount"].as_str().unwrap_or_default().to_owned();
    let like_state = state.and_then(|t| t["likeState"].as_str()).unwrap_or_default();
    Some(YtComment {
        id: if id.is_empty() { format!("{author}:{published}") } else { id },
        author,
        avatar,
        published,
        text: body,
        attachment_url,
        likes,
        likes_liked,
        replies,
        liked: like_state == "TOOLBAR_LIKE_STATE_LIKED",
        disliked: like_state == "TOOLBAR_LIKE_STATE_DISLIKED",
        like_action: act("likeCommand"),
        unlike_action: act("unlikeCommand"),
        dislike_action: act("dislikeCommand"),
        undislike_action: act("undislikeCommand"),
        replies_token,
    })
}

/// Parse YouTube `www.youtube.com/youtubei/v1/next` comments and replies responses.
pub fn parse_comments(root: &Value) -> YtCommentsPage {
    let mut out = YtCommentsPage::default();
    let muts = root["frameworkUpdates"]["entityBatchUpdate"]["mutations"].as_array().map(Vec::as_slice).unwrap_or(&[]);

    // 1. Walk ordered `onResponseReceivedEndpoints` items (preserves order, links reply tokens, keeps page continuation separate)
    for ep in root["onResponseReceivedEndpoints"].as_array().into_iter().flatten() {
        for key in ["reloadContinuationItemsCommand", "appendContinuationItemsAction"] {
            for item in ep[key]["continuationItems"].as_array().into_iter().flatten() {
                if out.total_text.is_empty()
                    && let Some(hdr) = item.get("commentsHeaderRenderer")
                {
                    let t = text(&hdr["countText"]);
                    if !t.is_empty() {
                        out.total_text = t;
                    }
                }
                if let Some(thr) = item.get("commentThreadRenderer") {
                    let rep_r = &thr["replies"]["commentRepliesRenderer"];
                    let replies_token = rep_r["contents"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .chain(rep_r["subThreads"].as_array().into_iter().flatten())
                        .find_map(|x| comment_token_of(&x["continuationItemRenderer"]));
                    if let Some(c) = parse_comment_vm(&thr["commentViewModel"], muts, replies_token.clone()) {
                        out.comments.push(c);
                    } else if let Some(cr) = thr["comment"].get("commentRenderer") {
                        let body = text(&cr["contentText"]);
                        let attachment_url = scan_media_url(&cr["attachment"]);
                        if !body.is_empty() || attachment_url.is_some() {
                            out.comments.push(YtComment {
                                id: cr["commentId"].as_str().unwrap_or_default().to_owned(),
                                author: text(&cr["authorText"]),
                                avatar: best_thumb(&cr["authorThumbnail"]),
                                published: text(&cr["publishedTimeText"]),
                                text: body,
                                attachment_url,
                                likes: text(&cr["voteCount"]),
                                replies: text(&rep_r["viewReplies"]["buttonRenderer"]["text"]),
                                replies_token,
                                ..Default::default()
                            });
                        }
                    }
                } else if !item["commentViewModel"].is_null() {
                    if let Some(c) = parse_comment_vm(&item["commentViewModel"], muts, None) {
                        out.comments.push(c);
                    }
                } else if let Some(cr) = item.get("commentRenderer") {
                    let body = text(&cr["contentText"]);
                    if !body.is_empty() {
                        out.comments.push(YtComment {
                            id: cr["commentId"].as_str().unwrap_or_default().to_owned(),
                            author: text(&cr["authorText"]),
                            avatar: best_thumb(&cr["authorThumbnail"]),
                            published: text(&cr["publishedTimeText"]),
                            text: body,
                            likes: text(&cr["voteCount"]),
                            ..Default::default()
                        });
                    }
                } else if out.continuation.is_none()
                    && let Some(tok) = comment_token_of(&item["continuationItemRenderer"])
                {
                    out.continuation = Some(tok);
                }
            }
        }
    }

    // 2. Fallback: direct `commentEntityPayload` scan if `onResponseReceivedEndpoints` yielded none
    if out.comments.is_empty() {
        for m in muts {
            if let Some(p) = m["payload"].get("commentEntityPayload") {
                let props = &p["properties"];
                let author_obj = &p["author"];
                let toolbar = &p["toolbar"];
                let body = props["content"]["content"].as_str().unwrap_or_default().to_owned();
                if body.is_empty() {
                    continue;
                }
                let author = author_obj["displayName"].as_str().unwrap_or("User").to_owned();
                let published = props["publishedTime"].as_str().unwrap_or_default().to_owned();
                out.comments.push(YtComment {
                    id: props["commentId"].as_str().map(str::to_owned).unwrap_or_else(|| format!("{author}:{published}")),
                    author,
                    avatar: author_obj["avatarThumbnailUrl"].as_str().map(str::to_owned),
                    published,
                    text: body,
                    likes: toolbar["likeCountNotliked"].as_str().or_else(|| toolbar["likeCountA11y"].as_str()).unwrap_or_default().to_owned(),
                    likes_liked: toolbar["likeCountLiked"].as_str().unwrap_or_default().to_owned(),
                    replies: toolbar["replyCount"].as_str().unwrap_or_default().to_owned(),
                    ..Default::default()
                });
            }
        }
        walk_comments_meta(root, &mut out);
    }
    out
}

fn walk_comments_meta(v: &Value, out: &mut YtCommentsPage) {
    match v {
        Value::Array(arr) => {
            for x in arr {
                walk_comments_meta(x, out);
            }
        }
        Value::Object(map) => {
            if out.total_text.is_empty()
                && let Some(hdr) = map.get("commentsHeaderRenderer")
            {
                let t = text(&hdr["countText"]);
                if !t.is_empty() {
                    out.total_text = t;
                }
            }
            if out.comments.is_empty()
                && let Some(cr) = map.get("commentRenderer")
            {
                let body = text(&cr["contentText"]);
                if !body.is_empty() {
                    out.comments.push(YtComment {
                        id: cr["commentId"].as_str().unwrap_or_default().to_owned(),
                        author: text(&cr["authorText"]),
                        avatar: best_thumb(&cr["authorThumbnail"]),
                        published: text(&cr["publishedTimeText"]),
                        text: body,
                        likes: text(&cr["voteCount"]),
                        ..Default::default()
                    });
                }
                return;
            }
            if out.continuation.is_none()
                && let Some(ci) = map.get("continuationItemRenderer")
                && let Some(tok) = comment_token_of(ci)
            {
                out.continuation = Some(tok);
            }
            for child in map.values() {
                walk_comments_meta(child, out);
            }
        }
        _ => {}
    }
}

fn walk_chapters(v: &Value, out: &mut Vec<Chapter>) {
    match v {
        Value::Array(arr) => {
            for x in arr {
                walk_chapters(x, out);
            }
        }
        Value::Object(map) => {
            if let Some(ch) = map.get("chapterRenderer") {
                let title = text(&ch["title"]);
                let ms = ch["timeRangeStartMillis"].as_u64().unwrap_or(0);
                if !title.is_empty() {
                    out.push(Chapter { title, start_secs: ms as f64 / 1000.0 });
                }
                return;
            }
            if let Some(mm) = map.get("macroMarkersListItemRenderer") {
                let title = text(&mm["title"]);
                let start_secs = mm["onTap"]["watchEndpoint"]["startTimeSeconds"].as_f64().unwrap_or(0.0);
                if !title.is_empty() {
                    out.push(Chapter { title, start_secs });
                }
                return;
            }
            for child in map.values() {
                walk_chapters(child, out);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------- Channel Page Parser

pub fn parse_channel(root: &Value, channel_id: &str) -> ChannelData {
    let mut data = ChannelData { id: channel_id.to_owned(), ..Default::default() };

    let header = &root["header"];
    if let Some(c4) = header.get("c4TabbedHeaderRenderer") {
        data.name = text(&c4["title"]);
        data.handle = text(&c4["channelHandleText"]);
        data.subscribers = text(&c4["subscriberCountText"]);
        data.avatar = best_thumb(&c4["avatar"]);
        data.banner = best_thumb(&c4["banner"]);
        data.subscribed = c4["subscribeButton"]["subscribeButtonRenderer"]["subscribed"].as_bool().unwrap_or(false);
    } else if let Some(ph) = header.get("pageHeaderRenderer") {
        data.name = ph["pageTitle"].as_str().unwrap_or_default().to_owned();
        let vm = &ph["content"]["pageHeaderViewModel"];
        data.avatar = best_thumb(&vm["image"]["decoratedAvatarViewModel"]["avatar"]["avatarViewModel"]["image"]);
        data.banner = best_thumb(&vm["banner"]["imageBannerViewModel"]["image"]);
        if let Some(rows) = vm["metadata"]["contentMetadataViewModel"]["metadataRows"].as_array() {
            for r in rows {
                if let Some(parts) = r["metadataParts"].as_array() {
                    for p in parts {
                        let s = text(&p["text"]);
                        if s.starts_with('@') {
                            data.handle = s;
                        } else if s.to_ascii_lowercase().contains("subscriber") {
                            data.subscribers = s;
                        }
                    }
                }
            }
        }
        data.description = text(&vm["description"]["descriptionPreviewViewModel"]["description"]);
    }

    // Channel tabs (Home, Videos, Live, Playlists).
    if let Some(tabs) = root["contents"]["twoColumnBrowseResultsRenderer"]["tabs"].as_array() {
        for t in tabs {
            if let Some(tr) = t.get("tabRenderer") {
                let title = tr["title"].as_str().unwrap_or_default().to_owned();
                if title.is_empty() {
                    continue;
                }
                let params = tr["endpoint"]["browseEndpoint"]["params"].as_str().map(str::to_owned);
                let selected = tr["selected"].as_bool().unwrap_or(false);
                data.tabs.push(ChannelTab { title, params, selected });
            }
        }
    }

    let feed = parse_feed(root);
    data.videos = feed.videos;
    data.shorts = feed.shorts;
    data.continuation = feed.continuation;
    data
}

fn parse_shorts_lockup(v: &Value) -> Option<VideoCard> {
    let video_id = v["onTap"]["innertubeCommand"]["reelWatchEndpoint"]["videoId"]
        .as_str()?
        .to_owned();
    if video_id.is_empty() {
        return None;
    }
    let title = text(&v["overlayMetadata"]["primaryText"]);
    let views_text = text(&v["overlayMetadata"]["secondaryText"]);
    let thumbnail = best_thumb(&v["thumbnail"]).unwrap_or_else(|| fallback_thumb(&video_id));
    Some(VideoCard {
        video_id,
        title: if title.is_empty() { "Short".into() } else { title },
        channel_name: String::new(),
        channel_id: None,
        channel_avatar: None,
        thumbnail,
        duration_text: "SHORTS".into(),
        views_text,
        published_text: String::new(),
        is_live: false,
        ..Default::default()
    })
}

fn parse_reel_item(v: &Value) -> Option<VideoCard> {
    let video_id = v["videoId"]
        .as_str()
        .or_else(|| v["navigationEndpoint"]["reelWatchEndpoint"]["videoId"].as_str())?
        .to_owned();
    if video_id.is_empty() {
        return None;
    }
    let title = text(&v["headline"]);
    let views_text = text(&v["viewCountText"]);
    let thumbnail = best_thumb(&v["thumbnail"]).unwrap_or_else(|| fallback_thumb(&video_id));
    Some(VideoCard {
        video_id,
        title: if title.is_empty() { "Short".into() } else { title },
        channel_name: String::new(),
        channel_id: None,
        channel_avatar: None,
        thumbnail,
        duration_text: "SHORTS".into(),
        views_text,
        published_text: String::new(),
        is_live: false,
        ..Default::default()
    })
}

/// Extract subscribed channels from YouTube's `/youtubei/v1/guide` response.
pub fn parse_guide_subscriptions(root: &Value) -> Vec<SubscribedChannel> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let Some(items) = root["items"].as_array() else { return out };
    for section in items {
        let Some(sub_sec) = section.get("guideSubscriptionsSectionRenderer") else { continue };
        walk_guide_entries(&sub_sec["items"], &mut out, &mut seen);
    }
    out
}

fn walk_guide_entries(v: &Value, out: &mut Vec<SubscribedChannel>, seen: &mut std::collections::HashSet<String>) {
    match v {
        Value::Array(arr) => {
            for x in arr {
                walk_guide_entries(x, out, seen);
            }
        }
        Value::Object(map) => {
            if let Some(entry) = map.get("guideEntryRenderer") {
                let id = entry["navigationEndpoint"]["browseEndpoint"]["browseId"].as_str().unwrap_or("");
                if id.starts_with("UC") && seen.insert(id.to_owned()) {
                    let name = text(&entry["formattedTitle"]);
                    let avatar = best_thumb(&entry["thumbnail"]);
                    let has_new = entry["badges"]["liveBroadcasting"].as_bool().unwrap_or(false)
                        || entry["presentationStyle"].as_str() == Some("GUIDE_ENTRY_PRESENTATION_STYLE_NEW_CONTENT");
                    if !name.is_empty() {
                        out.push(SubscribedChannel { id: id.to_owned(), name, avatar, has_new });
                    }
                }
                return;
            }
            for child in map.values() {
                walk_guide_entries(child, out, seen);
            }
        }
        _ => {}
    }
}

trait EmptyFallback {
    fn if_empty_then(self, f: impl FnOnce() -> String) -> String;
}

impl EmptyFallback for String {
    fn if_empty_then(self, f: impl FnOnce() -> String) -> String {
        if self.is_empty() { f() } else { self }
    }
}

// ---------------------------------------------------------------------------- Tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_home_feed_video_and_lockup_renderers() {
        let resp = json!({
            "contents": {
                "twoColumnBrowseResultsRenderer": {
                    "tabs": [{
                        "tabRenderer": {
                            "content": {
                                "richGridRenderer": {
                                    "header": {
                                        "feedFilterChipBarRenderer": {
                                            "contents": [
                                                {"chipCloudChipRenderer": {"text": {"simpleText": "All"}, "isSelected": true}},
                                                {"chipCloudChipRenderer": {"text": {"simpleText": "Rust"}, "isSelected": false, "navigationEndpoint": {"continuationCommand": {"token": "tok-rust"}}}}
                                            ]
                                        }
                                    },
                                    "contents": [
                                        {"richItemRenderer": {"content": {"videoRenderer": {
                                            "videoId": "abc12345678",
                                            "title": {"runs": [{"text": "Building a Native YouTube App"}]},
                                            "ownerText": {"runs": [{"text": "RustDev", "navigationEndpoint": {"browseEndpoint": {"browseId": "UC_RUST"}}}]},
                                            "lengthText": {"simpleText": "14:22"},
                                            "shortViewCountText": {"simpleText": "42K views"},
                                            "publishedTimeText": {"simpleText": "2 days ago"},
                                            "thumbnail": {"thumbnails": [{"url": "https://i.ytimg.com/vi/abc12345678/hq720.jpg", "width": 720}]}
                                        }}}},
                                        {"richItemRenderer": {"content": {"lockupViewModel": {
                                            "contentId": "xyz98765432",
                                            "contentType": "LOCKUP_CONTENT_TYPE_VIDEO",
                                            "metadata": {"lockupMetadataViewModel": {
                                                "title": {"content": "Lockup Video"},
                                                "metadata": {"contentMetadataViewModel": {"metadataRows": [
                                                    {"metadataParts": [{"text": {"content": "ChannelTwo"}}]},
                                                    {"metadataParts": [{"text": {"content": "10K views"}}, {"text": {"content": "1 week ago"}}]}
                                                ]}}
                                            }},
                                            "contentImage": {"thumbnailViewModel": {
                                                "image": {"sources": [{"url": "https://i.ytimg.com/vi/xyz98765432/hq720.jpg", "width": 720}]},
                                                "overlays": [{"thumbnailOverlayBadgeViewModel": {"thumbnailBadges": [{"thumbnailBadgeViewModel": {"text": "08:05"}}]}}]
                                            }}
                                        }}}},
                                        {"continuationItemRenderer": {"continuationEndpoint": {"continuationCommand": {"token": "next-home-page"}}}}
                                    ]
                                }
                            }
                        }
                    }]
                }
            }
        });
        let feed = parse_feed(&resp);
        assert_eq!(feed.chips.len(), 2);
        assert_eq!(feed.chips[1].continuation.as_deref(), Some("tok-rust"));
        assert_eq!(feed.videos.len(), 2);
        assert_eq!(feed.videos[0].video_id, "abc12345678");
        assert_eq!(feed.videos[0].channel_id.as_deref(), Some("UC_RUST"));
        assert_eq!(feed.videos[1].video_id, "xyz98765432");
        assert_eq!(feed.videos[1].duration_text, "08:05");
        assert_eq!(feed.continuation.as_deref(), Some("next-home-page"));
    }

    #[test]
    fn parses_watch_page_metadata_chapters_up_next_and_comments_token() {
        let resp = json!({
            "contents": {
                "twoColumnWatchNextResults": {
                    "results": {"results": {"contents": [
                        {"videoPrimaryInfoRenderer": {
                            "title": {"runs": [{"text": "Deep Dive into libmpv"}]},
                            "viewCount": {"videoViewCountRenderer": {"viewCount": {"simpleText": "123,456 views"}}},
                            "dateText": {"simpleText": "Dec 1, 2026"},
                            "videoActions": {"menuRenderer": {"topLevelButtons": [
                                {"segmentedLikeDislikeButtonViewModel": {
                                    "likeButtonViewModel": {"likeButtonViewModel": {
                                        "toggleButtonViewModel": {"toggleButtonViewModel": {"defaultButtonViewModel": {"buttonViewModel": {"title": "5.2K"}}}},
                                        "likeStatusEntity": {"likeStatus": "LIKE"}
                                    }}
                                }}
                            ]}}
                        }},
                        {"videoSecondaryInfoRenderer": {
                            "owner": {"videoOwnerRenderer": {
                                "title": {"runs": [{"text": "Systems Channel"}]},
                                "navigationEndpoint": {"browseEndpoint": {"browseId": "UC_SYS"}},
                                "subscriberCountText": {"simpleText": "250K subscribers"}
                            }},
                            "subscribeButton": {"subscribeButtonRenderer": {"subscribed": true}},
                            "attributedDescription": {"content": "Full walkthrough of libmpv + OpenGL."}
                        }},
                        {"itemSectionRenderer": {"contents": [
                            {"continuationItemRenderer": {"continuationEndpoint": {"continuationCommand": {"token": "comments-tok-1"}}}}
                        ]}}
                    ]}},
                    "secondaryResults": {"secondaryResults": {"results": [
                        {"compactVideoRenderer": {
                            "videoId": "nextvid1234",
                            "title": {"simpleText": "Next Up Video"},
                            "shortBylineText": {"runs": [{"text": "Another Creator"}]},
                            "lengthText": {"simpleText": "05:30"}
                        }}
                    ]}}
                }
            },
            "engagementPanels": [
                {"engagementPanelSectionListRenderer": {"content": {"macroMarkersListRenderer": {"contents": [
                    {"chapterRenderer": {"title": {"simpleText": "Intro"}, "timeRangeStartMillis": 0}},
                    {"chapterRenderer": {"title": {"simpleText": "OpenGL FBO"}, "timeRangeStartMillis": 125000}}
                ]}}}}
            ]
        });
        let w = parse_watch(&resp, "mainvid1234");
        assert_eq!(w.title, "Deep Dive into libmpv");
        assert_eq!(w.like_count, "5.2K");
        assert!(w.liked);
        assert!(w.subscribed);
        assert_eq!(w.channel_id.as_deref(), Some("UC_SYS"));
        assert_eq!(w.comments_token.as_deref(), Some("comments-tok-1"));
        assert_eq!(w.chapters.len(), 2);
        assert_eq!(w.chapters[1].start_secs, 125.0);
        assert_eq!(w.up_next.len(), 1);
        assert_eq!(w.up_next[0].video_id, "nextvid1234");
    }

    #[test]
    fn parses_guide_subscriptions_list() {
        let resp = json!({
            "items": [
                {"guideSubscriptionsSectionRenderer": {
                    "items": [
                        {"guideEntryRenderer": {
                            "formattedTitle": {"simpleText": "BeastBoyShub"},
                            "navigationEndpoint": {"browseEndpoint": {"browseId": "UC_BBS"}},
                            "thumbnail": {"thumbnails": [{"url": "https://yt3.ggpht.com/bbs", "width": 88}]},
                            "presentationStyle": "GUIDE_ENTRY_PRESENTATION_STYLE_NEW_CONTENT"
                        }},
                        {"guideCollapsibleEntryRenderer": {
                            "expandableItems": [
                                {"guideEntryRenderer": {
                                    "formattedTitle": {"simpleText": "Theo - t3.gg"},
                                    "navigationEndpoint": {"browseEndpoint": {"browseId": "UC_THEO"}},
                                    "thumbnail": {"thumbnails": [{"url": "https://yt3.ggpht.com/theo", "width": 88}]}
                                }}
                            ]
                        }}
                    ]
                }}
            ]
        });
        let subs = parse_guide_subscriptions(&resp);
        assert_eq!(subs.len(), 2);
        assert_eq!(subs[0].name, "BeastBoyShub");
        assert!(subs[0].has_new);
        assert_eq!(subs[1].id, "UC_THEO");
    }

    #[test]
    fn parses_date_grouped_history_with_shorts_and_videos() {
        let resp = json!({
            "contents": {
                "twoColumnBrowseResultsRenderer": {
                    "tabs": [{
                        "tabRenderer": {
                            "content": {
                                "sectionListRenderer": {
                                    "contents": [
                                        {"itemSectionRenderer": {
                                            "header": {"itemSectionHeaderRenderer": {"title": {"simpleText": "Yesterday"}}},
                                            "contents": [
                                                {"reelShelfRenderer": {"items": [
                                                    {"shortsLockupViewModel": {
                                                        "onTap": {"innertubeCommand": {"reelWatchEndpoint": {"videoId": "short123456"}}},
                                                        "overlayMetadata": {"primaryText": {"content": "Cool Short"}, "secondaryText": {"content": "3.1M views"}}
                                                    }}
                                                ]}},
                                                {"videoRenderer": {
                                                    "videoId": "longvid1234",
                                                    "title": {"runs": [{"text": "Full Episode"}]},
                                                    "ownerText": {"runs": [{"text": "Drama Channel"}]},
                                                    "lengthText": {"simpleText": "19:41"},
                                                    "shortViewCountText": {"simpleText": "835K views"}
                                                }}
                                            ]
                                        }},
                                        {"continuationItemRenderer": {"continuationEndpoint": {"continuationCommand": {"token": "hist-next"}}}}
                                    ]
                                }
                            }
                        }
                    }]
                }
            }
        });
        let hist = parse_history(&resp);
        assert_eq!(hist.sections.len(), 1);
        assert_eq!(hist.sections[0].title, "Yesterday");
        assert_eq!(hist.sections[0].shorts.len(), 1);
        assert_eq!(hist.sections[0].shorts[0].video_id, "short123456");
        assert_eq!(hist.sections[0].videos.len(), 1);
        assert_eq!(hist.sections[0].videos[0].video_id, "longvid1234");
        assert_eq!(hist.continuation.as_deref(), Some("hist-next"));
    }

    #[test]
    fn parses_playlists_grid_and_playlist_detail() {
        let grid_resp = json!({
            "contents": {"twoColumnBrowseResultsRenderer": {"tabs": [{"tabRenderer": {"content": {"richGridRenderer": {"contents": [
                {"richItemRenderer": {"content": {"lockupViewModel": {
                    "contentId": "PL_RUST_123",
                    "contentType": "LOCKUP_CONTENT_TYPE_PLAYLIST",
                    "metadata": {"lockupMetadataViewModel": {
                        "title": {"content": "Software Engineering"},
                        "metadata": {"contentMetadataViewModel": {"metadataRows": [
                            {"metadataParts": [{"text": {"content": "Learn Coding"}}, {"text": {"content": "Playlist"}}]}
                        ]}}
                    }},
                    "contentImage": {"collectionThumbnailViewModel": {"primaryThumbnail": {"thumbnailViewModel": {
                        "image": {"sources": [{"url": "https://i.ytimg.com/vi/abc/hq720.jpg", "width": 720}]},
                        "overlays": [{"thumbnailOverlayBadgeViewModel": {"thumbnailBadges": [{"thumbnailBadgeViewModel": {"text": "23 videos"}}]}}]
                    }}}}
                }}}}
            ]}}}}]}}
        });
        let p = parse_playlists(&grid_resp);
        assert_eq!(p.playlists.len(), 1);
        assert_eq!(p.playlists[0].id, "PL_RUST_123");
        assert_eq!(p.playlists[0].count_text, "23 videos");

        let detail_resp = json!({
            "header": {"playlistHeaderRenderer": {
                "title": {"simpleText": "Watch later"},
                "ownerText": {"runs": [{"text": "MANISH RAJAK"}]},
                "stats": [{"runs": [{"text": "278 videos"}]}]
            }},
            "contents": {"twoColumnBrowseResultsRenderer": {"tabs": [{"tabRenderer": {"content": {"sectionListRenderer": {"contents": [
                {"playlistVideoRenderer": {
                    "videoId": "wlvid123456",
                    "title": {"runs": [{"text": "Saved Video"}]},
                    "shortBylineText": {"runs": [{"text": "Athletics"}]},
                    "lengthText": {"simpleText": "57:31"}
                }}
            ]}}}}]}}
        });
        let d = parse_playlist_detail(&detail_resp, "WL");
        assert_eq!(d.title, "Watch later");
        assert_eq!(d.owner, "MANISH RAJAK");
        assert_eq!(d.videos.len(), 1);
        assert_eq!(d.videos[0].video_id, "wlvid123456");
    }
}
