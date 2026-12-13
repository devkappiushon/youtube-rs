//! Managed `ffmpeg` resolver for muxing adaptive YouTube video + audio streams into
//! playable `.mp4`/`.mkv` downloads without requiring users to install `ffmpeg` manually.
//!
//! Lookup order:
//! 1. `ffmpeg` already on `PATH` (zero download, uses system install).
//! 2. Cached binary inside `<data_dir>/ffmpeg` (`ffmpeg.exe` on Windows).
//! 3. One-time automatic download from `eugeneware/ffmpeg-static` GitHub releases
//!    (gzipped single static binary per OS/arch).

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(windows)]
const BIN: &str = "ffmpeg.exe";
#[cfg(not(windows))]
const BIN: &str = "ffmpeg";

const STATIC_TAG: &str = "b6.1.1";

fn static_asset() -> Option<&'static str> {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        Some("ffmpeg-linux-x64.gz")
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    {
        Some("ffmpeg-linux-arm64.gz")
    }
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        Some("ffmpeg-win32-x64.gz")
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        Some("ffmpeg-darwin-arm64.gz")
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        Some("ffmpeg-darwin-x64.gz")
    }
    #[cfg(not(any(
        all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")),
        all(target_os = "windows", target_arch = "x86_64"),
        all(target_os = "macos", any(target_arch = "aarch64", target_arch = "x86_64")),
    )))]
    {
        None
    }
}

/// Returns `true` if `ffmpeg` is available on the system `PATH`.
fn has_system_ffmpeg() -> bool {
    let mut cmd = Command::new("ffmpeg");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd.arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Resolve a runnable `ffmpeg` executable: system `PATH` -> `<data_dir>/ffmpeg` -> one-time static download.
pub async fn ensure(http: &reqwest::Client, data_dir: &Path) -> anyhow::Result<PathBuf> {
    let cached = data_dir.join(BIN);
    if cached.is_file() {
        return Ok(cached);
    }
    let has_sys = tokio::task::spawn_blocking(has_system_ffmpeg).await.unwrap_or(false);
    if has_sys {
        return Ok(PathBuf::from("ffmpeg"));
    }

    let asset = static_asset().ok_or_else(|| anyhow::anyhow!("no static ffmpeg build available for this platform"))?;
    let url = format!("https://github.com/eugeneware/ffmpeg-static/releases/download/{STATIC_TAG}/{asset}");
    log::info!("ffmpeg not found on PATH; fetching managed static binary from {url}");

    let bytes = http
        .get(&url)
        .header("User-Agent", "youtube-rs")
        .timeout(std::time::Duration::from_secs(180))
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await?;

    let dest = cached.clone();
    let dir = data_dir.to_owned();
    tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
        std::fs::create_dir_all(&dir)?;
        let tmp = dir.join(format!("{BIN}.part"));
        let mut decoder = flate2::read::GzDecoder::new(&bytes[..]);
        let mut raw = Vec::new();
        decoder.read_to_end(&mut raw)?;
        anyhow::ensure!(raw.len() > 1_000_000, "downloaded ffmpeg binary looks truncated");
        std::fs::write(&tmp, &raw)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = std::fs::metadata(&tmp)?.permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&tmp, perms)?;
        }
        std::fs::rename(&tmp, &dest)?;
        Ok(())
    })
    .await??;

    Ok(cached)
}
