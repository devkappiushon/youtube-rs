//! A random ID lives only for this enabled session. No account or media data.
use std::time::{Duration, Instant};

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

#[cfg(test)]
mod tests {
    use super::*;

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
