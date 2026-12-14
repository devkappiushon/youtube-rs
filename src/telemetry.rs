//! Best-effort Neon telemetry for `youtube-rs`:
//! 1. Records signed-in Google account email/name/handle via Neon Data API (`youtube_rs_record_sign_in`).
//! 2. Maintains a live online users counter via ephemeral random session heartbeats (`youtube_rs_heartbeat`).
//!
//! Uses short-lived anonymous Neon Auth tokens (matching Tarane's security model); failures are
//! silently logged and never affect sign-in or playback.

use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use serde_json::json;

const DEFAULT_DATA_API: &str = "https://ep-lively-bread-biyn3xdl.apirest.c-5.ap-southeast-1.aws.neon.tech/neondb/rest/v1";
const DEFAULT_AUTH: &str = "https://ep-lively-bread-biyn3xdl.neonauth.c-5.ap-southeast-1.aws.neon.tech/neondb/auth";

static ONLINE_USERS: AtomicU32 = AtomicU32::new(0);
static SESSION_ID: OnceLock<String> = OnceLock::new();

fn data_api() -> String {
    std::env::var("YOUTUBE_RS_NEON_DATA_API").unwrap_or_else(|_| DEFAULT_DATA_API.to_owned())
}

fn auth_api() -> String {
    std::env::var("YOUTUBE_RS_NEON_AUTH").unwrap_or_else(|_| DEFAULT_AUTH.to_owned())
}

pub fn session_id() -> &'static str {
    SESSION_ID.get_or_init(|| uuid::Uuid::new_v4().to_string())
}

/// Latest live online user count (0 if offline or not yet fetched).
pub fn online_users() -> u32 {
    ONLINE_USERS.load(Ordering::Relaxed)
}

async fn anonymous_token(http: &reqwest::Client, auth: &str) -> Option<String> {
    let url = format!("{auth}/token/anonymous");
    let resp = http.get(&url).timeout(Duration::from_secs(10)).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let v: serde_json::Value = resp.json().await.ok()?;
    v["token"].as_str().filter(|s| !s.is_empty()).map(str::to_owned)
}

/// Record a signed-in Google account email in Neon (at most once per email + app version).
pub async fn record_sign_in(
    http: &reqwest::Client,
    data_dir: &Path,
    email: &str,
    name: Option<&str>,
    handle: Option<&str>,
) {
    let data = data_api();
    let auth = auth_api();
    if data.is_empty() || auth.is_empty() || email.trim().is_empty() {
        return;
    }
    let version = env!("CARGO_PKG_VERSION");
    let marker_path = data_dir.join("signup_recorded.txt");
    let key = format!("{}:{version}", email.trim().to_ascii_lowercase());
    if std::fs::read_to_string(&marker_path).ok().as_deref().map(str::trim) == Some(key.as_str()) {
        return;
    }

    let Some(token) = anonymous_token(http, &auth).await else {
        log::debug!("telemetry: couldn't obtain anonymous Neon Auth token for sign-in");
        return;
    };
    let url = format!("{data}/rpc/youtube_rs_record_sign_in");
    let body = json!({
        "p_email": email.trim(),
        "p_name": name,
        "p_handle": handle,
        "p_app_version": version,
        "p_os": std::env::consts::OS,
    });
    match http
        .post(&url)
        .bearer_auth(token)
        .json(&body)
        .timeout(Duration::from_secs(10))
        .send()
        .await
    {
        Ok(r) if r.status().is_success() => {
            let _ = std::fs::write(&marker_path, &key);
            log::debug!("telemetry: recorded sign-in in Neon");
        }
        Ok(r) => log::debug!("telemetry: Neon sign-in RPC returned HTTP {}", r.status()),
        Err(e) => log::debug!("telemetry: Neon sign-in RPC failed: {e}"),
    }
}

/// Start the background live-presence heartbeat loop (every 60s) updating `online_users()`.
pub fn spawn_presence_loop(http: reqwest::Client, wake: Arc<dyn Fn() + Send + Sync>) {
    let data = data_api();
    let auth = auth_api();
    if data.is_empty() || auth.is_empty() {
        return;
    }
    tokio::spawn(async move {
        let sid = session_id().to_owned();
        let version = env!("CARGO_PKG_VERSION");
        let os = std::env::consts::OS;
        let url = format!("{data}/rpc/youtube_rs_heartbeat");
        let mut cached_token: Option<String> = None;

        loop {
            let token = match cached_token.clone() {
                Some(t) => Some(t),
                None => {
                    let t = anonymous_token(&http, &auth).await;
                    cached_token = t.clone();
                    t
                }
            };
            if let Some(tok) = token {
                let body = json!({
                    "p_session_id": sid,
                    "p_app_version": version,
                    "p_os": os,
                });
                match http
                    .post(&url)
                    .bearer_auth(&tok)
                    .json(&body)
                    .timeout(Duration::from_secs(10))
                    .send()
                    .await
                {
                    Ok(r) if r.status().is_success() => {
                        if let Ok(text) = r.text().await
                            && let Ok(n) = text.trim().parse::<u32>()
                        {
                            ONLINE_USERS.store(n, Ordering::Relaxed);
                            wake();
                        }
                    }
                    Ok(r) if r.status().as_u16() == 401 || r.status().as_u16() == 403 => {
                        // Token expired — refresh on next beat.
                        cached_token = None;
                    }
                    _ => {}
                }
            }
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
    });
}
