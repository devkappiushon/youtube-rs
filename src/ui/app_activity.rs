//! Independent opt-ins for session presence and installation statistics.
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const INTERVAL: Duration = Duration::from_secs(45);
const ENDPOINT: &str = "https://youtube-rs.gettarane.workers.dev/api/activity";

#[derive(Default)]
pub(super) struct Activity(Option<(uuid::Uuid, Instant)>);

impl Activity {
    fn due(&mut self, enabled: bool, now: Instant) -> Option<uuid::Uuid> {
        if !enabled {
            self.0 = None;
            return None;
        }
        let (id, next) = self.0.get_or_insert_with(|| (uuid::Uuid::new_v4(), now));
        if now < *next {
            return None;
        }
        *next = now + INTERVAL;
        Some(*id)
    }

    pub(super) fn update(&mut self, enabled: bool, ctx: &egui::Context, backend: &crate::backend::Backend) {
        if let Some(id) = self.due(enabled, Instant::now()) {
            let client = backend.http();
            backend.spawn(async move {
                let _ = client.post(ENDPOINT)
                    .header("X-App-Activity", "1")
                    .timeout(Duration::from_secs(8))
                    .body(id.to_string())
                    .send().await;
            });
        }
        if let Some((_, next)) = self.0 {
            ctx.request_repaint_after(next.saturating_duration_since(Instant::now()));
        }
    }
}

// A restart can report again. D1 deduplicates by installation and UTC day.
#[derive(Default)]
pub(super) struct Usage {
    last: Option<(uuid::Uuid, u64, Instant, Arc<AtomicBool>)>,
}

impl Usage {
    const RETRY: Duration = Duration::from_secs(300);

    fn due(&mut self, id: uuid::Uuid, day: u64, now: Instant) -> Option<Arc<AtomicBool>> {
        if let Some((prev, when, next, sent)) = &self.last
            && *prev == id && *when == day && (now < *next || sent.load(Ordering::Relaxed))
        {
            return None;
        }
        let sent = Arc::new(AtomicBool::new(false));
        self.last = Some((id, day, now + Self::RETRY, sent.clone()));
        Some(sent)
    }

    pub(super) fn update(&mut self, id: Option<&str>, ctx: &egui::Context, backend: &crate::backend::Backend) {
        let Some(id) = id.and_then(|s| uuid::Uuid::parse_str(s).ok()) else {
            self.last = None;
            return;
        };
        let seconds = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let now = Instant::now();
        if let Some(sent) = self.due(id, seconds / 86400, now) {
            let client = backend.http();
            backend.spawn(async move {
                let body = serde_json::json!({
                    "id": id.to_string(), "os": std::env::consts::OS, "version": env!("CARGO_PKG_VERSION")
                });
                let response = client.post("https://youtube-rs.gettarane.workers.dev/api/usage")
                    .header("X-App-Activity", "1")
                    .header("Content-Type", "application/json")
                    .timeout(Duration::from_secs(8))
                    .body(body.to_string()).send().await;
                sent.store(response.is_ok_and(|r| r.status().as_u16() == 204), Ordering::Relaxed);
            });
        }
        let mut wake = Duration::from_secs(86400 - seconds % 86400);
        if let Some((_, _, next, sent)) = &self.last
            && !sent.load(Ordering::Relaxed)
        {
            wake = wake.min(next.saturating_duration_since(now));
        }
        ctx.request_repaint_after(wake);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_retries_failures_and_stops_after_success_until_the_next_day() {
        let mut usage = Usage::default();
        let now = Instant::now();
        let id = uuid::Uuid::new_v4();
        assert!(usage.due(id, 1, now).is_some());
        assert!(usage.due(id, 1, now + INTERVAL).is_none());
        usage.due(id, 1, now + Usage::RETRY).unwrap().store(true, Ordering::Relaxed);
        assert!(usage.due(id, 1, now + Usage::RETRY * 2).is_none());
        assert!(usage.due(id, 2, now + Usage::RETRY * 2).is_some());
        assert!(usage.due(uuid::Uuid::new_v4(), 2, now + Usage::RETRY * 2).is_some());
    }

    #[test]
    fn activity_is_opt_in_and_session_scoped() {
        let mut activity = Activity::default();
        let now = Instant::now();
        assert_eq!(activity.due(false, now), None);
        let id = activity.due(true, now).unwrap();
        assert_eq!(activity.due(true, now), None);
        assert_eq!(activity.due(true, now + INTERVAL), Some(id));
        assert_eq!(activity.due(false, now + INTERVAL), None);
        assert_ne!(activity.due(true, now + INTERVAL).unwrap(), id);
    }
}
