//! Direct InnerTube `/player` call using the visionOS client.
//!
//! As of Oct 2026 this client returns plain (unciphered) stream URLs that need neither
//! signature deobfuscation nor a PO token, and googlevideo serves every byte range for
//! them; the web clients' streams need a PO token or get cut off after 1 MiB, so this
//! is the path for everyone except signed-in Premium accounts (see `webmusic.rs`).
//! Some networks get a YouTube experiment that cuts this client's file URLs off at
//! 1 MiB too (Nov 2026); its HLS segments still play there (`hls_audio`, `hls.rs`).
//! Mirrors yt-dlp's `visionos` client definition; update together if YouTube changes it.

use serde_json::{Value, json};

use crate::locale::ENGLISH;

pub const UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 15_7_3) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15";
pub const IOS_PRODUCER_UA: &str = "com.google.ios.youtubeproducer/0.147.945 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X;)";

/// The audio format a stream is picked in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Want {
    /// To play: whichever sounds best, Opus or AAC.
    Play,
    /// A download saved as .m4a: AAC only.
    Aac,
    /// A download saved as .opus: Opus first, AAC where the song has none.
    Opus,
}

pub struct Stream {
    pub url: String,
    pub size: u64,
    pub duration_ms: u64,
    /// dB above YouTube's -14 LUFS loudness target (positive = louder).
    pub loudness_db: Option<f32>,
    /// Opus in WebM; otherwise AAC in MP4.
    pub opus: bool,
}

/// A format's loudness relative to YouTube's target, falling back to the track-level
/// figure in `playerConfig.audioConfig`.
pub fn loudness(resp: &Value, format: &Value) -> Option<f32> {
    format["loudnessDb"].as_f64().map(|v| v as f32).or_else(|| {
        let a = &resp["playerConfig"]["audioConfig"];
        let track = a["trackAbsoluteLoudnessLkfs"].as_f64().or_else(|| a["perceptualLoudnessDb"].as_f64())?;
        Some((track - a["loudnessTargetLkfs"].as_f64().unwrap_or(-14.0)) as f32)
    })
}

/// The audio format with `itag`, in the video's own language. A video with dubbed audio
/// lists each itag once for every language, the dubs first (Arabic leads, alphabetically).
/// The original track says so in its `xtags`; failing that, the default one.
pub fn audio_format(formats: &[Value], itag: u64) -> Option<&Value> {
    let same = || formats.iter().filter(move |f| f["itag"] == itag);
    same().find(|f| f["xtags"].as_str().is_some_and(is_original)).or_else(|| same().find(|f| f["audioTrack"]["audioIsDefault"] == true)).or_else(|| same().next())
}

/// `xtags` (URL-safe base64 of a protobuf of key/value pairs) holds `acont=original` for a
/// video's original audio track, where a dub has `acont=dubbed` or `acont=dubbed-auto`.
fn is_original(xtags: &str) -> bool {
    use base64::Engine;
    // The pair's key and value, each after its field tag and length.
    const PAIR: &[u8] = b"\x05acont\x12\x08original";
    base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(xtags.trim_end_matches('=')).is_ok_and(|b| b.windows(PAIR.len()).any(|w| w == PAIR))
}

/// The Android VR client's queue for an album's playlist (`OLAK5uy_…`). Unlike the web
/// clients, which list a track's music video when it has one, it lists the album's songs.
/// Needs no sign-in or PO token. Mirrors Morphe's "Play albums songs" patch
/// (github.com/MorpheApp/morphe-patches, `PlaylistRequest.java`); update together.
pub async fn album_queue(http: &reqwest::Client, playlist_id: &str) -> anyhow::Result<Value> {
    const VERSION: &str = "1.73.21";
    let body = json!({
        "context": {"client": {
            "clientName": "ANDROID_VR",
            "clientVersion": VERSION,
            "deviceMake": "Pico",
            "deviceModel": "A8110",
            "osName": "Android",
            "osVersion": "10",
            "androidSdkVersion": 29,
            // English whatever Settings › Song info says, so the playlist's title says
            // "Album - …" (`album_songs` reads it).
            "hl": ENGLISH.hl,
            "gl": ENGLISH.gl,
        }},
        "playlistId": playlist_id,
        "contentCheckOk": true,
        "racyCheckOk": true,
    });
    Ok(http
        .post("https://youtubei.googleapis.com/youtubei/v1/next?prettyPrint=false")
        .header("User-Agent", format!("com.google.android.apps.youtube.vr.pico/{VERSION} (Linux; U; Android 10; A8110 Build/QKQ1) gzip"))
        .header("X-YouTube-Client-Name", "28")
        .header("X-YouTube-Client-Version", VERSION)
        .timeout(std::time::Duration::from_secs(8))
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?)
}

/// Opus (itag 251, about 130-160 kbps) when the song has it and `want` takes it, else AAC.
pub async fn audio_stream(http: &reqwest::Client, video_id: &str, visitor_data: &str, want: Want) -> anyhow::Result<Stream> {
    let resp = player_with(http, video_id, visitor_data, &VISIONOS).await?;
    pick_audio(&resp, video_id, want, "visionOS")
}

/// [`audio_stream`] as iOS Producer, for a Made for Kids song (see [`IOS_PRODUCER`]).
pub async fn ios_producer_audio_stream(http: &reqwest::Client, video_id: &str, visitor_data: &str) -> anyhow::Result<Stream> {
    let resp = player_with(http, video_id, visitor_data, &IOS_PRODUCER).await?;
    pick_audio(&resp, video_id, Want::Aac, "iOS Producer")
}

fn pick_audio(resp: &Value, video_id: &str, want: Want, client_label: &str) -> anyhow::Result<Stream> {
    // Opus in WebM (251) when it's wanted; AAC-LC in MP4 (140), HE-AAC (139) as fallbacks.
    let formats = resp["streamingData"]["adaptiveFormats"].as_array().map(Vec::as_slice).unwrap_or_default();
    let itags: &[u64] = if want == Want::Aac { &[140, 139] } else { &[251, 140, 139] };
    itags
        .iter()
        .find_map(|itag| {
            let f = audio_format(formats, *itag)?;
            log::info!("{client_label}: {video_id} itag {itag} ({} kbps)", f["averageBitrate"].as_u64().or(f["bitrate"].as_u64()).unwrap_or(0) / 1000);
            Some(Stream {
                url: f["url"].as_str()?.to_owned(),
                size: f["contentLength"].as_str()?.parse().ok()?,
                duration_ms: f["approxDurationMs"].as_str().and_then(|d| d.parse().ok()).unwrap_or(0),
                loudness_db: loudness(resp, f),
                opus: *itag == 251,
            })
        })
        .ok_or_else(|| anyhow::anyhow!("no audio stream in {client_label} player response"))
}

/// The AAC stream as HLS segments: what plays where YouTube cuts the visionOS player's
/// progressive URLs off at 1 MiB without a PO token (see `hls.rs`).
pub struct HlsStream {
    /// Each segment's start (s) and URL.
    pub segments: Vec<(f64, String)>,
    pub duration_ms: u64,
    pub loudness_db: Option<f32>,
}

/// HLS audio: itag 234, the AAC-LC of itag 140. (233, HE-AAC, needs SBR, which
/// Symphonia's decoder doesn't do.)
pub async fn hls_audio(http: &reqwest::Client, video_id: &str, visitor_data: &str) -> anyhow::Result<HlsStream> {
    let resp = player(http, video_id, visitor_data).await?;
    let master_url = resp["streamingData"]["hlsManifestUrl"].as_str().ok_or_else(|| anyhow::anyhow!("no HLS manifest in visionOS player response"))?;
    let get = |url: String| async move {
        let r = http.get(url).header("User-Agent", UA).timeout(std::time::Duration::from_secs(8)).send().await?.error_for_status()?;
        anyhow::Ok(r.text().await?)
    };
    let formats = resp["streamingData"]["adaptiveFormats"].as_array().map(Vec::as_slice).unwrap_or_default();
    let aac = audio_format(formats, 140);
    let track = aac.and_then(|f| f["audioTrack"]["id"].as_str());
    let master = get(master_url.to_owned()).await?;
    let media_url = hls_audio_playlist(&master, "234", track).ok_or_else(|| anyhow::anyhow!("no AAC audio (234) in the HLS manifest"))?;
    let (segments, listed) = hls_segments(&get(media_url).await?);
    anyhow::ensure!(!segments.is_empty(), "empty HLS audio playlist");
    let duration_ms = aac.and_then(|f| f["approxDurationMs"].as_str()?.parse().ok()).unwrap_or((listed * 1000.0) as u64);
    log::info!("visionOS: {video_id} HLS itag 234 ({} segments)", segments.len());
    Ok(HlsStream { segments, duration_ms, loudness_db: loudness(&resp, aac.unwrap_or(&Value::Null)) })
}

/// The URI of an HLS master playlist's audio rendition in `group`: the one of `track`
/// (an `audioTrack` id, see [`audio_format`]) when the video has dubs, which the group
/// lists too, and none of them marked default.
fn hls_audio_playlist(master: &str, group: &str, track: Option<&str>) -> Option<String> {
    let group = format!("GROUP-ID=\"{group}\"");
    // A rendition without a URI plays from the video variants: of no use here.
    let renditions = || master.lines().filter(|l| l.starts_with("#EXT-X-MEDIA:") && l.contains("TYPE=AUDIO") && l.contains(&group) && l.contains("URI=\""));
    let wanted = track.map(|t| format!("YT-EXT-AUDIO-CONTENT-ID=\"{t}\""));
    let l = wanted.and_then(|w| renditions().find(|l| l.contains(&w))).or_else(|| renditions().next())?;
    let uri = &l[l.find("URI=\"")? + 5..];
    Some(uri[..uri.find('"')?].to_owned())
}

/// A media playlist's segments, each one's start (s, the `#EXTINF` durations before it)
/// and URL, and their length in all.
fn hls_segments(media: &str) -> (Vec<(f64, String)>, f64) {
    let (mut out, mut at, mut dur) = (Vec::new(), 0.0, 0.0);
    for line in media.lines().map(str::trim) {
        if let Some(d) = line.strip_prefix("#EXTINF:") {
            dur = d.split(',').next().and_then(|d| d.trim().parse().ok()).unwrap_or(0.0);
        } else if !line.is_empty() && !line.starts_with('#') {
            out.push((at, line.to_owned()));
            at += dur;
            dur = 0.0;
        }
    }
    (out, at)
}

/// A video's H.264 in fragmented MP4, the only video this app decodes.
#[derive(Clone, Debug, PartialEq)]
pub struct VideoStream {
    pub url: String,
    pub width: u32,
    pub height: u32,
    /// Last byte of the header.
    pub init_end: u64,
    /// First and last byte of the fragment index.
    pub index: (u64, u64),
}

/// The best of `formats` at most `max_height` tall. Of two as tall, the lower frame rate:
/// a 60 fps video takes twice the decoding, which 720p already can't keep up with.
fn pick_video(formats: &[Value], max_height: u64) -> Option<VideoStream> {
    let range = |v: &Value| Some((v["start"].as_str()?.parse().ok()?, v["end"].as_str()?.parse().ok()?));
    formats
        .iter()
        .filter(|f| f["mimeType"].as_str().is_some_and(|m| m.starts_with("video/mp4") && m.contains("avc1")))
        .filter(|f| f["height"].as_u64().is_some_and(|h| h <= max_height))
        .max_by_key(|f| (f["height"].as_u64(), std::cmp::Reverse(f["fps"].as_u64())))
        .and_then(|f| {
            let (_, init_end) = range(&f["initRange"])?;
            Some(VideoStream { url: f["url"].as_str()?.to_owned(), width: f["width"].as_u64()? as u32, height: f["height"].as_u64()? as u32, init_end, index: range(&f["indexRange"])? })
        })
}

pub async fn video_stream(http: &reqwest::Client, video_id: &str, visitor_data: &str, max_height: u64) -> anyhow::Result<VideoStream> {
    let resp = player(http, video_id, visitor_data).await?;
    let formats = resp["streamingData"]["adaptiveFormats"].as_array().map(Vec::as_slice).unwrap_or_default();
    pick_video(formats, max_height).ok_or_else(|| anyhow::anyhow!("no H.264 video in visionOS player response"))
}

// ---------------------------------------------------------------------------- Full YouTube PlaybackPlan (for libmpv)

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum VideoCodec {
    Avc1,
    Vp9,
    Av01,
}

impl VideoCodec {
    fn from_mime(mime: &str) -> Option<Self> {
        if mime.contains("av01") {
            Some(Self::Av01)
        } else if mime.contains("vp9") || mime.contains("vp09") {
            Some(Self::Vp9)
        } else if mime.contains("avc1") {
            Some(Self::Avc1)
        } else {
            None
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Av01 => "AV1",
            Self::Vp9 => "VP9",
            Self::Avc1 => "H.264",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct VideoFormat {
    pub itag: u64,
    pub url: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub bitrate: u64,
    pub codec: VideoCodec,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AudioFormat {
    pub itag: u64,
    pub url: String,
    pub bitrate: u64,
    pub opus: bool,
    pub lang: Option<String>,
    pub is_original: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CaptionTrack {
    pub lang_code: String,
    pub name: String,
    pub url: String,
    pub is_auto: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlaybackPlan {
    pub user_agent: &'static str,
    /// Keep alternate decoder choices out of the quality menu.
    pub alternate_videos: Vec<VideoFormat>,
    pub video_id: String,
    pub title: String,
    pub author: String,
    pub channel_id: String,
    pub duration_secs: u64,
    pub is_live: bool,
    pub live_dvr: Option<bool>,
    pub live_margin_secs: u32,
    pub hls_manifest_url: Option<String>,
    /// Single-file H.264 with audio, retained even if another codec wins its tier.
    pub combined: Option<VideoFormat>,
    /// Deduplicated best format per `(height, fps)` sorted highest quality first.
    pub videos: Vec<VideoFormat>,
    pub best_audio: Option<AudioFormat>,
    /// Distinct audio language tracks (Original first, then dubs) for the audio track switcher.
    pub audios: Vec<AudioFormat>,
    pub captions: Vec<CaptionTrack>,
    pub loudness_db: Option<f32>,
    /// Playback tracking URL (`playbackTracking.videostatsPlaybackUrl.baseUrl`) for YouTube Watch History sync.
    pub playback_url: Option<String>,
    /// Storyboard spec (`storyboards.playerStoryboardSpecRenderer.spec`) for seek-bar frame previews.
    pub storyboard_spec: Option<String>,
}

impl VideoFormat {
    /// Canonical YouTube resolution tier (e.g. `1080`, `720`, `480`, `2160`) parsed from
    /// `qualityLabel` (falling back to the short dimension for portrait or height for landscape).
    /// This keeps quality selection consistent across 16:9, 21:9 ultrawide, and 9:16 vertical videos.
    pub fn quality_tier(&self) -> u32 {
        let digits: String = self.label.chars().take_while(char::is_ascii_digit).collect();
        if let Ok(tier) = digits.parse::<u32>()
            && tier >= 144
        {
            return tier;
        }
        if self.height > self.width && self.width > 0 { self.width } else { self.height }
    }
}

impl PlaybackPlan {
    /// Index of the best video format at or below `preferred_height` (falling back to the lowest available).
    pub fn pick_quality_index(&self, preferred_height: u32) -> usize {
        self.videos
            .iter()
            .position(|v| v.quality_tier() <= preferred_height)
            .unwrap_or_else(|| self.videos.len().saturating_sub(1))
    }

    /// Pick the best video format at or below `preferred_height` (falling back to the lowest available).
    #[cfg(test)]
    pub fn pick_quality(&self, preferred_height: u32) -> Option<&VideoFormat> {
        self.videos.get(self.pick_quality_index(preferred_height))
    }
}

/// Resolve all playable video qualities (AV1/VP9/H.264 up to 4K60), best audio track,
/// captions, and live HLS manifest for any YouTube video ID. Falls back to iOS Producer
/// if visionOS refuses the video (e.g. Made for Kids).
pub async fn playback_plan(http: &reqwest::Client, video_id: &str, visitor_data: &str) -> anyhow::Result<PlaybackPlan> {
    resolve_playback(http, video_id, visitor_data, false).await
}

/// On a Watch stall, try the other native source first. A successful metadata
/// response does not imply that the media itself was playable.
pub async fn resolve_playback(http: &reqwest::Client, video_id: &str, visitor_data: &str, alternate: bool) -> anyhow::Result<PlaybackPlan> {
    let (first, second) = if alternate { (&IOS_PRODUCER, &VISIONOS) } else { (&VISIONOS, &IOS_PRODUCER) };
    let resolve = async |client: &Client| {
        let response = player_with(http, video_id, visitor_data, client).await?;
        let mut plan = extract_playback_plan(&response, video_id)?;
        plan.user_agent = client.ua;
        Ok::<_, anyhow::Error>(plan)
    };
    match resolve(first).await {
        Ok(plan) => Ok(plan),
        Err(err) => {
            log::warn!("{} playback lookup failed for {video_id}, trying {}", first.name, second.name);
            resolve(second).await.map_err(|_| err)
        }
    }
}

pub fn extract_playback_plan(resp: &Value, video_id: &str) -> anyhow::Result<PlaybackPlan> {
    let details = &resp["videoDetails"];
    let title = details["title"].as_str().unwrap_or_default().to_owned();
    let author = details["author"].as_str().unwrap_or_default().to_owned();
    let channel_id = details["channelId"].as_str().unwrap_or_default().to_owned();
    let duration_secs = details["lengthSeconds"].as_str().and_then(|s| s.parse().ok()).unwrap_or(0);
    let is_live = details["isLive"].as_bool().unwrap_or(false)
        || (details["isLiveContent"].as_bool().unwrap_or(false) && duration_secs == 0);

    let streaming = &resp["streamingData"];
    let hls_manifest_url = streaming["hlsManifestUrl"].as_str().map(str::to_owned);
    let adaptive = streaming["adaptiveFormats"].as_array().map(Vec::as_slice).unwrap_or_default();
    let progressive = streaming["formats"].as_array().map(Vec::as_slice).unwrap_or_default();

    // Collect video formats across AV1, VP9, and H.264 (adaptive + progressive fallback).
    let mut raw_videos: Vec<VideoFormat> = adaptive
        .iter()
        .chain(progressive.iter())
        .filter_map(|f| {
            let mime = f["mimeType"].as_str()?;
            if !mime.starts_with("video/") {
                return None;
            }
            let codec = VideoCodec::from_mime(mime)?;
            let url = f["url"].as_str()?.to_owned();
            let width = f["width"].as_u64()? as u32;
            let height = f["height"].as_u64()? as u32;
            let fps = f["fps"].as_u64().unwrap_or(30) as u32;
            let bitrate = f["averageBitrate"].as_u64().or_else(|| f["bitrate"].as_u64()).unwrap_or(0);
            let itag = f["itag"].as_u64().unwrap_or(0);
            let label = f["qualityLabel"]
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| if fps > 30 { format!("{height}p{fps}") } else { format!("{height}p") });
            Some(VideoFormat { itag, url, width, height, fps, bitrate, codec, label })
        })
        .collect();

    // Sort highest height -> highest fps -> preferred codec (AV1 > VP9 > H.264) -> highest bitrate.
    raw_videos.sort_by(|a, b| {
        b.height
            .cmp(&a.height)
            .then_with(|| b.fps.cmp(&a.fps))
            .then_with(|| b.codec.cmp(&a.codec))
            .then_with(|| b.bitrate.cmp(&a.bitrate))
    });

    let combined = raw_videos.iter().find(|v| {
        v.codec == VideoCodec::Avc1 && progressive.iter().any(|f| f["url"].as_str() == Some(&v.url))
    }).cloned();

    let alternate_videos = raw_videos.iter().filter(|v| {
        v.codec != VideoCodec::Av01 && adaptive.iter().any(|f| f["url"].as_str() == Some(&v.url))
    }).cloned().collect();

    // Keep one best codec per (height, fps) tier for a clean quality selector.
    let mut videos: Vec<VideoFormat> = Vec::new();
    for v in raw_videos {
        if !videos.iter().any(|existing| existing.height == v.height && existing.fps == v.fps) {
            videos.push(v);
        }
    }

    // Best audio track: Opus 251 -> AAC 140 -> HE-AAC 139, preferring original language.
    let best_audio = [251u64, 140, 139].iter().find_map(|&itag| {
        let f = audio_format(adaptive, itag)?;
        let url = f["url"].as_str()?.to_owned();
        let bitrate = f["averageBitrate"].as_u64().or_else(|| f["bitrate"].as_u64()).unwrap_or(0);
        let lang = f["audioTrack"]["displayName"].as_str().map(str::to_owned);
        let is_original = f["xtags"].as_str().is_some_and(is_original) || f["audioTrack"]["audioIsDefault"] == true;
        Some(AudioFormat { itag, url, bitrate, opus: itag == 251, lang, is_original })
    });

    // Collect distinct audio language tracks (preferring Opus 251 then AAC 140 per language).
    let mut audios: Vec<AudioFormat> = Vec::new();
    for f in adaptive.iter().filter(|f| matches!(f["itag"].as_u64(), Some(251 | 140))) {
        let Some(url) = f["url"].as_str() else { continue };
        let itag = f["itag"].as_u64().unwrap_or(140);
        let lang_name = f["audioTrack"]["displayName"].as_str().map(str::to_owned);
        let key = lang_name.clone().unwrap_or_else(|| "Original".into());
        let is_orig = f["xtags"].as_str().is_some_and(is_original) || f["audioTrack"]["audioIsDefault"] == true;
        let bitrate = f["averageBitrate"].as_u64().or_else(|| f["bitrate"].as_u64()).unwrap_or(0);
        let candidate = AudioFormat { itag, url: url.to_owned(), bitrate, opus: itag == 251, lang: Some(key.clone()), is_original: is_orig };
        if let Some(pos) = audios.iter().position(|a| a.lang.as_deref() == Some(key.as_str())) {
            if candidate.opus && !audios[pos].opus {
                audios[pos] = candidate;
            }
        } else {
            audios.push(candidate);
        }
    }
    audios.sort_by_key(|a| std::cmp::Reverse(a.is_original));
    if audios.is_empty()
        && let Some(a) = &best_audio
    {
        audios.push(a.clone());
    }

    let loudness_db = best_audio
        .as_ref()
        .and_then(|a| audio_format(adaptive, a.itag))
        .and_then(|f| loudness(resp, f))
        .or_else(|| loudness(resp, &Value::Null));

    // Extract caption tracks (request WebVTT format via &fmt=vtt for libmpv).
    let captions: Vec<CaptionTrack> = resp["captions"]["playerCaptionsTracklistRenderer"]["captionTracks"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter_map(|c| {
            let base = c["baseUrl"].as_str()?;
            let url = if base.contains("fmt=") { base.to_owned() } else { format!("{base}&fmt=vtt") };
            let lang_code = c["languageCode"].as_str().unwrap_or("und").to_owned();
            let name = c["name"]["simpleText"]
                .as_str()
                .or_else(|| c["name"]["runs"][0]["text"].as_str())
                .unwrap_or(&lang_code)
                .to_owned();
            let is_auto = c["kind"].as_str() == Some("asr");
            Some(CaptionTrack { lang_code, name, url, is_auto })
        })
        .collect();

    if videos.is_empty() && hls_manifest_url.is_none() {
        anyhow::bail!("no playable video stream in InnerTube response for {video_id}");
    }

    let playback_url = resp["playbackTracking"]["videostatsPlaybackUrl"]["baseUrl"].as_str().map(str::to_owned);
    let storyboard_spec = resp["storyboards"]["playerStoryboardSpecRenderer"]["spec"].as_str().map(str::to_owned);

    Ok(PlaybackPlan {
        user_agent: UA,
        alternate_videos,
        video_id: video_id.to_owned(),
        title,
        author,
        channel_id,
        duration_secs,
        is_live,
        live_dvr: details["isLiveDvrEnabled"].as_bool(),
        live_margin_secs: match details["latencyClass"].as_str() {
            Some(s) if s.ends_with("ULTRA_LOW") => 4,
            Some(s) if s.ends_with("_LOW") => 8,
            _ => 20,
        },
        hls_manifest_url,
        combined,
        videos,
        best_audio,
        audios,
        captions,
        loudness_db,
        playback_url,
        storyboard_spec,
    })
}

/// A client the player is asked as, with the profile yt-dlp uses for it
/// (`yt_dlp/extractor/youtube/_base.py`).
struct Client {
    name: &'static str,
    /// `X-YouTube-Client-Name`.
    id: &'static str,
    version: &'static str,
    ua: &'static str,
    model: &'static str,
    os: &'static str,
    os_version: &'static str,
}

const VISIONOS: Client = Client { name: "VISIONOS", id: "101", version: "1.02", ua: UA, model: "RealityDevice17,1", os: "visionOS", os_version: "26.5.23O471" };

/// What plays Made for Kids songs, which visionOS says aren't available (#497): direct
/// AAC files, with no PO token or cipher.
const IOS_PRODUCER: Client = Client { name: "IOS_PRODUCER", id: "92", version: "0.147.945", ua: IOS_PRODUCER_UA, model: "iPhone16,2", os: "iPhone", os_version: "18.3.2.22D82" };

async fn player(http: &reqwest::Client, video_id: &str, visitor_data: &str) -> anyhow::Result<Value> {
    player_with(http, video_id, visitor_data, &VISIONOS).await
}

async fn player_with(http: &reqwest::Client, video_id: &str, visitor_data: &str, client: &Client) -> anyhow::Result<Value> {
    let body = json!({
        "context": {"client": {
            "clientName": client.name,
            "clientVersion": client.version,
            "deviceMake": "Apple",
            "deviceModel": client.model,
            "userAgent": client.ua,
            "osName": client.os,
            "osVersion": client.os_version,
            // English: why a song can't play is matched as English text (`ui::responses`).
            "hl": ENGLISH.hl,
            "gl": ENGLISH.gl,
            "visitorData": visitor_data,
        }},
        "videoId": video_id,
        "contentCheckOk": true,
        "racyCheckOk": true,
    });
    let resp: Value = http
        .post("https://www.youtube.com/youtubei/v1/player?prettyPrint=false")
        .header("User-Agent", client.ua)
        .header("X-YouTube-Client-Name", client.id)
        .header("X-YouTube-Client-Version", client.version)
        .header("X-Goog-Visitor-Id", visitor_data)
        .header("Origin", "https://www.youtube.com")
        .timeout(std::time::Duration::from_secs(15))
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let status = &resp["playabilityStatus"];
    if status["status"] != "OK" {
        return Err(Refused {
            status: status["status"].as_str().unwrap_or("UNPLAYABLE").to_owned(),
            reason: status["reason"].as_str().unwrap_or("no reason given").to_owned(),
        }
        .into());
    }
    Ok(resp)
}

/// The player's `playabilityStatus` when it won't play the video: `status` is
/// LOGIN_REQUIRED, UNPLAYABLE, ERROR and so on, `reason` the words it gives.
#[derive(Debug)]
pub struct Refused {
    pub status: String,
    pub reason: String,
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.status, self.reason)
    }
}

impl std::error::Error for Refused {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hls_audio_rendition_and_segments() {
        let master = "#EXTM3U\n\
            #EXT-X-MEDIA:URI=\"https://m/itag/233/index.m3u8\",TYPE=AUDIO,GROUP-ID=\"233\",NAME=\"Default\"\n\
            #EXT-X-MEDIA:URI=\"https://m/itag/234/index.m3u8\",TYPE=AUDIO,GROUP-ID=\"234\",NAME=\"Default\",DEFAULT=YES\n\
            #EXT-X-STREAM-INF:BANDWIDTH=149344,CODECS=\"avc1.4D400C,mp4a.40.2\",AUDIO=\"234\"\n\
            https://m/video.m3u8\n";
        assert_eq!(hls_audio_playlist(master, "234", None).as_deref(), Some("https://m/itag/234/index.m3u8"));
        // A track the manifest doesn't name: the group's first.
        assert_eq!(hls_audio_playlist(master, "234", Some("en.4")).as_deref(), Some("https://m/itag/234/index.m3u8"));
        assert_eq!(hls_audio_playlist(master, "140", None), None);
        let media = "#EXTM3U\n#EXT-X-TARGETDURATION:7\n#EXTINF:7.0,\nhttps://s/0\n#EXTINF:7.0,\nhttps://s/1\n#EXTINF:5.04,\nhttps://s/2\n#EXT-X-ENDLIST\n";
        assert_eq!(hls_segments(media), (vec![(0.0, "https://s/0".to_owned()), (7.0, "https://s/1".to_owned()), (14.0, "https://s/2".to_owned())], 19.04));
        // A duration that doesn't read counts as 0 s: the song still plays.
        let odd = "#EXTM3U\n#EXTINF:7.0,\nhttps://s/0\n#EXTINF:abc,\nhttps://s/1\n#EXTINF:5.0,\nhttps://s/2\n#EXT-X-ENDLIST\n";
        assert_eq!(hls_segments(odd), (vec![(0.0, "https://s/0".to_owned()), (7.0, "https://s/1".to_owned()), (7.0, "https://s/2".to_owned())], 12.0));
    }

    #[test]
    fn video_is_the_tallest_h264_within_the_limit() {
        let format = |itag: u64, mime: &str, height: u64| json!({"itag": itag, "mimeType": mime, "height": height, "width": height * 16 / 9, "url": format!("u{itag}"), "initRange": {"start": "0", "end": "740"}, "indexRange": {"start": "741", "end": "2000"}});
        let formats = [format(137, "video/mp4; codecs=\"avc1.640028\"", 1080), format(136, "video/mp4; codecs=\"avc1.4D401F\"", 720), format(135, "video/mp4; codecs=\"avc1.4D401E\"", 480), format(247, "video/webm; codecs=\"vp9\"", 720), format(398, "video/mp4; codecs=\"av01.0.05M.08\"", 720)];
        let v = pick_video(&formats, 720).unwrap();
        assert_eq!((v.url.as_str(), v.height, v.init_end, v.index), ("u136", 720, 740, (741, 2000)));
        assert_eq!(pick_video(&formats, 480).unwrap().url, "u135");
        assert_eq!(pick_video(&formats, 100), None);
        assert_eq!(pick_video(&formats[3..], 1080), None);
        // The 30 fps one of the same height, whichever comes first.
        let at = |itag: u64, fps: u64| {
            let mut f = format(itag, "video/mp4; codecs=\"avc1.4D401F\"", 720);
            f["fps"] = json!(fps);
            f
        };
        assert_eq!(pick_video(&[at(298, 60), at(136, 30)], 720).unwrap().url, "u136");
        assert_eq!(pick_video(&[at(136, 30), at(298, 60)], 720).unwrap().url, "u136");
    }

    #[test]
    fn a_dubbed_videos_hls_plays_its_own_track() {
        // Shaped as a dubbed video's manifest has it (0e3GPea1Tyg): the dubs first, none default.
        let master = "#EXTM3U\n\
            #EXT-X-MEDIA:URI=\"https://m/234/ar\",TYPE=AUDIO,GROUP-ID=\"234\",LANGUAGE=\"ar\",NAME=\"Arabic - dubbed\",YT-EXT-AUDIO-CONTENT-ID=\"ar.3\",DEFAULT=NO\n\
            #EXT-X-MEDIA:URI=\"https://m/234/en\",TYPE=AUDIO,GROUP-ID=\"234\",LANGUAGE=\"en-US\",NAME=\"American English - original\",YT-EXT-AUDIO-CONTENT-ID=\"en-US.4\",DEFAULT=NO\n";
        assert_eq!(hls_audio_playlist(master, "234", Some("en-US.4")).as_deref(), Some("https://m/234/en"));
        assert_eq!(hls_audio_playlist(master, "234", None).as_deref(), Some("https://m/234/ar"));
        // One without a URI, first: skipped.
        let uriless = format!("#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"234\",NAME=\"Muxed\"\n{master}");
        assert_eq!(hls_audio_playlist(&uriless, "234", None).as_deref(), Some("https://m/234/ar"));
    }

    #[test]
    fn a_dubbed_video_plays_its_original_track() {
        // xtags as YouTube sends them for 0e3GPea1Tyg: acont=dubbed:lang=ar, acont=original:lang=en-US.
        let (dub, original) = ("Cg8KBWFjb250EgZkdWJiZWQKCgoEbGFuZxICYXI", "ChEKBWFjb250EghvcmlnaW5hbAoNCgRsYW5nEgVlbi1VUw");
        assert!(is_original(original) && !is_original(dub) && !is_original("not base64!"));
        let f = |itag: u64, xtags: Option<&str>, id: &str, default: bool| {
            let mut f = json!({"itag": itag, "url": format!("https://a/{itag}/{id}"), "audioTrack": {"id": id, "audioIsDefault": default}});
            if let Some(x) = xtags {
                f["xtags"] = json!(x);
            }
            f
        };
        let dubbed = [f(140, Some(dub), "ar.3", false), f(140, Some(original), "en-US.4", true), f(251, Some(dub), "ar.3", true), f(251, Some(original), "en-US.4", false)];
        assert_eq!(audio_format(&dubbed, 140).unwrap()["url"], "https://a/140/en-US.4");
        // The original even where a dub is marked default.
        assert_eq!(audio_format(&dubbed, 251).unwrap()["url"], "https://a/251/en-US.4");
        // Without xtags, the default track.
        let untagged = [f(140, None, "ar.3", false), f(140, None, "en.4", true)];
        assert_eq!(audio_format(&untagged, 140).unwrap()["url"], "https://a/140/en.4");
        // A song with one track: its only format, as before.
        let song = [json!({"itag": 140, "url": "https://a/140"})];
        assert_eq!(audio_format(&song, 140).unwrap()["url"], "https://a/140");
        assert_eq!(audio_format(&song, 251), None);
    }

    #[test]
    fn pick_audio_prefers_opus_then_aac() {
        let resp = json!({
            "streamingData": {
                "adaptiveFormats": [
                    {"itag": 139, "url": "https://a/139", "contentLength": "1126625", "approxDurationMs": "182000"},
                    {"itag": 251, "url": "https://a/251", "contentLength": "2200000", "approxDurationMs": "182000"}
                ]
            }
        });
        let opus = pick_audio(&resp, "seTbuUPzwFw", Want::Play, "visionOS").unwrap();
        assert_eq!((opus.url.as_str(), opus.size, opus.opus), ("https://a/251", 2_200_000, true));
        let aac = pick_audio(&resp, "seTbuUPzwFw", Want::Aac, "iOS Producer").unwrap();
        assert_eq!((aac.url.as_str(), aac.size, aac.opus), ("https://a/139", 1_126_625, false));
    }

    #[test]
    fn playback_plan_extracts_4k60_codecs_audio_and_captions() {
        let resp = json!({
            "videoDetails": {
                "title": "Test 4K Video",
                "author": "Test Channel",
                "channelId": "UC123",
                "lengthSeconds": "612",
                "isLiveContent": false
            },
            "streamingData": {
                "adaptiveFormats": [
                    {"itag": 137, "mimeType": "video/mp4; codecs=\"avc1.640028\"", "width": 1920, "height": 1080, "fps": 30, "bitrate": 4000000, "url": "https://v/1080-h264"},
                    {"itag": 248, "mimeType": "video/webm; codecs=\"vp9\"", "width": 1920, "height": 1080, "fps": 30, "bitrate": 3500000, "url": "https://v/1080-vp9"},
                    {"itag": 315, "mimeType": "video/webm; codecs=\"vp9\"", "width": 3840, "height": 2160, "fps": 60, "bitrate": 18000000, "url": "https://v/4k60-vp9", "qualityLabel": "2160p60"},
                    {"itag": 401, "mimeType": "video/mp4; codecs=\"av01.0.12M.08\"", "width": 3840, "height": 2160, "fps": 60, "bitrate": 14000000, "url": "https://v/4k60-av1", "qualityLabel": "2160p60"},
                    {"itag": 251, "mimeType": "audio/webm; codecs=\"opus\"", "bitrate": 140000, "url": "https://a/251"}
                ]
            },
            "captions": {
                "playerCaptionsTracklistRenderer": {
                    "captionTracks": [
                        {"baseUrl": "https://yt/cap?lang=en", "languageCode": "en", "name": {"simpleText": "English"}},
                        {"baseUrl": "https://yt/cap?lang=es&fmt=vtt", "languageCode": "es", "name": {"runs": [{"text": "Spanish (auto)"}]}, "kind": "asr"}
                    ]
                }
            }
        });
        let plan = extract_playback_plan(&resp, "dQw4w9WgXcQ").unwrap();
        assert_eq!(plan.title, "Test 4K Video");
        assert_eq!(plan.duration_secs, 612);
        assert!(!plan.is_live);
        // Deduplicated by (height, fps), preferring AV1 over VP9 over H.264.
        assert_eq!(plan.videos.len(), 2);
        assert_eq!((plan.videos[0].height, plan.videos[0].fps, plan.videos[0].codec), (2160, 60, VideoCodec::Av01));
        assert_eq!((plan.videos[1].height, plan.videos[1].fps, plan.videos[1].codec), (1080, 30, VideoCodec::Vp9));
        assert_eq!(plan.pick_quality(1080).unwrap().url, "https://v/1080-vp9");
        assert_eq!(plan.best_audio.as_ref().unwrap().url, "https://a/251");
        assert_eq!(plan.captions.len(), 2);
        assert_eq!(plan.captions[0].url, "https://yt/cap?lang=en&fmt=vtt");
        assert!(plan.captions[1].is_auto);
    }
}
