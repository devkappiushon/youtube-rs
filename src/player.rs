//! Native video/audio playback engine backed by `libmpv` (2.x C ABI).
//!
//! Renders hardware-decoded frames directly into an OpenGL FBO (zero CPU readback)
//! when `eframe` runs on OpenGL (`glow`), and falls back to `MPV_RENDER_API_TYPE_SW`
//! (`egui::ColorImage`) when running on `wgpu`.

#![allow(dead_code)]

use std::ffi::{CStr, CString, c_char, c_double, c_int, c_void};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use eframe::glow::{self, HasContext};

// ---------------------------------------------------------------------------- libmpv C FFI

#[repr(C)]
struct MpvHandle {
    _private: [u8; 0],
}

#[repr(C)]
struct MpvRenderContext {
    _private: [u8; 0],
}

#[repr(C)]
struct MpvRenderParam {
    param_type: c_int,
    data: *mut c_void,
}

#[repr(C)]
struct MpvOpenGlInitParams {
    get_proc_address: Option<unsafe extern "C" fn(ctx: *mut c_void, name: *const c_char) -> *mut c_void>,
    get_proc_address_ctx: *mut c_void,
}

#[repr(C)]
struct MpvOpenGlFbo {
    fbo: c_int,
    w: c_int,
    h: c_int,
    internal_format: c_int,
}

#[repr(C)]
union MpvNodeUnion {
    string: *mut c_char,
    list: *mut MpvNodeList,
    int64: i64,
    double: f64,
}

#[repr(C)]
struct MpvNode {
    u: MpvNodeUnion,
    format: c_int,
}

impl MpvNode {
    // Caller owns a valid libmpv node for the duration of the borrow.
    unsafe fn field(&self, key: &CStr) -> Option<&Self> {
        if self.format != MPV_FORMAT_NODE_MAP { return None; }
        // SAFETY: a map has one NUL-terminated key and one node per entry.
        unsafe {
            let list = self.u.list.as_ref()?;
            (0..list.num as usize).find(|&i| CStr::from_ptr(*list.keys.add(i)) == key)
                .map(|i| &*list.values.add(i))
        }
    }
}

#[repr(C)]
struct MpvNodeList {
    num: c_int,
    values: *mut MpvNode,
    keys: *mut *mut c_char,
}

const MPV_FORMAT_STRING: c_int = 1;
const MPV_FORMAT_FLAG: c_int = 3;
const MPV_FORMAT_INT64: c_int = 4;
const MPV_FORMAT_DOUBLE: c_int = 5;
const MPV_FORMAT_NODE: c_int = 6;
const MPV_FORMAT_NODE_ARRAY: c_int = 7;
const MPV_FORMAT_NODE_MAP: c_int = 8;

const MPV_RENDER_PARAM_INVALID: c_int = 0;
const MPV_RENDER_PARAM_API_TYPE: c_int = 1;
const MPV_RENDER_PARAM_OPENGL_INIT_PARAMS: c_int = 2;
const MPV_RENDER_PARAM_OPENGL_FBO: c_int = 3;
const MPV_RENDER_PARAM_FLIP_Y: c_int = 4;
const MPV_RENDER_PARAM_SW_SIZE: c_int = 17;
const MPV_RENDER_PARAM_SW_FORMAT: c_int = 18;
const MPV_RENDER_PARAM_SW_STRIDE: c_int = 19;
const MPV_RENDER_PARAM_SW_POINTER: c_int = 20;

const MPV_RENDER_UPDATE_FRAME: u64 = 1;

#[link(name = "mpv")]
unsafe extern "C" {
    fn mpv_create() -> *mut MpvHandle;
    fn mpv_initialize(ctx: *mut MpvHandle) -> c_int;
    fn mpv_terminate_destroy(ctx: *mut MpvHandle);
    fn mpv_set_option_string(ctx: *mut MpvHandle, name: *const c_char, data: *const c_char) -> c_int;
    fn mpv_command(ctx: *mut MpvHandle, args: *const *const c_char) -> c_int;
    fn mpv_command_async(ctx: *mut MpvHandle, reply_userdata: u64, args: *const *const c_char) -> c_int;
    fn mpv_set_property(ctx: *mut MpvHandle, name: *const c_char, format: c_int, data: *mut c_void) -> c_int;
    fn mpv_set_property_string(ctx: *mut MpvHandle, name: *const c_char, data: *const c_char) -> c_int;
    fn mpv_get_property(ctx: *mut MpvHandle, name: *const c_char, format: c_int, data: *mut c_void) -> c_int;
    fn mpv_free_node_contents(node: *mut MpvNode);
    fn mpv_error_string(error: c_int) -> *const c_char;

    fn mpv_render_context_create(res: *mut *mut MpvRenderContext, mpv: *mut MpvHandle, params: *mut MpvRenderParam) -> c_int;
    fn mpv_render_context_set_update_callback(
        ctx: *mut MpvRenderContext,
        callback: Option<unsafe extern "C" fn(cb_ctx: *mut c_void)>,
        callback_ctx: *mut c_void,
    );
    fn mpv_render_context_update(ctx: *mut MpvRenderContext) -> u64;
    fn mpv_render_context_render(ctx: *mut MpvRenderContext, params: *mut MpvRenderParam) -> c_int;
    fn mpv_render_context_report_swap(ctx: *mut MpvRenderContext);
    fn mpv_render_context_free(ctx: *mut MpvRenderContext);
}

fn mpv_err(code: c_int) -> anyhow::Error {
    // SAFETY: mpv_error_string always returns a valid static C string.
    let msg = unsafe { CStr::from_ptr(mpv_error_string(code)) }.to_string_lossy();
    anyhow::anyhow!("libmpv error ({code}): {msg}")
}

fn check(code: c_int) -> anyhow::Result<()> {
    if code >= 0 { Ok(()) } else { Err(mpv_err(code)) }
}

// ---------------------------------------------------------------------------- OpenGL proc lookup

#[cfg(target_os = "linux")]
unsafe extern "C" fn get_gl_proc_address(_ctx: *mut c_void, name: *const c_char) -> *mut c_void {
    use std::sync::OnceLock;
    type GetProc = unsafe extern "C" fn(*const c_char) -> *mut c_void;

    static EGL_GET_PROC: OnceLock<Option<GetProc>> = OnceLock::new();
    static GLX_GET_PROC: OnceLock<Option<GetProc>> = OnceLock::new();

    unsafe {
        let egl = *EGL_GET_PROC.get_or_init(|| {
            let sym = libc::dlsym(libc::RTLD_DEFAULT, c"eglGetProcAddress".as_ptr());
            if !sym.is_null() {
                return Some(std::mem::transmute::<*mut c_void, GetProc>(sym));
            }
            let lib = libc::dlopen(c"libEGL.so.1".as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL);
            if !lib.is_null() {
                let s = libc::dlsym(lib, c"eglGetProcAddress".as_ptr());
                if !s.is_null() {
                    return Some(std::mem::transmute::<*mut c_void, GetProc>(s));
                }
            }
            None
        });
        if let Some(f) = egl {
            let p = f(name);
            if !p.is_null() {
                return p;
            }
        }
        let glx = *GLX_GET_PROC.get_or_init(|| {
            let sym = libc::dlsym(libc::RTLD_DEFAULT, c"glXGetProcAddressARB".as_ptr());
            if !sym.is_null() {
                return Some(std::mem::transmute::<*mut c_void, GetProc>(sym));
            }
            let lib = libc::dlopen(c"libGL.so.1".as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL);
            if !lib.is_null() {
                let s = libc::dlsym(lib, c"glXGetProcAddressARB".as_ptr());
                if !s.is_null() {
                    return Some(std::mem::transmute::<*mut c_void, GetProc>(s));
                }
            }
            None
        });
        if let Some(f) = glx {
            let p = f(name);
            if !p.is_null() {
                return p;
            }
        }
        libc::dlsym(libc::RTLD_DEFAULT, name)
    }
}

#[cfg(target_os = "windows")]
unsafe extern "C" fn get_gl_proc_address(_ctx: *mut c_void, name: *const c_char) -> *mut c_void {
    use std::sync::OnceLock;
    type WglGetProc = unsafe extern "system" fn(*const c_char) -> *mut c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryA(lpLibFileName: *const c_char) -> *mut c_void;
        fn GetProcAddress(hModule: *mut c_void, lpProcName: *const c_char) -> *mut c_void;
    }

    static OPENGL32: OnceLock<(usize, Option<WglGetProc>)> = OnceLock::new();
    let &(module_addr, wgl_get_proc) = OPENGL32.get_or_init(|| unsafe {
        let h = LoadLibraryA(c"opengl32.dll".as_ptr());
        if h.is_null() {
            return (0, None);
        }
        let sym = GetProcAddress(h, c"wglGetProcAddress".as_ptr());
        let f = if sym.is_null() {
            None
        } else {
            Some(std::mem::transmute::<*mut c_void, WglGetProc>(sym))
        };
        (h as usize, f)
    });

    unsafe {
        if let Some(f) = wgl_get_proc {
            let p = f(name);
            let addr = p as usize;
            // Per MSDN, wglGetProcAddress returns 0, 1, 2, 3, or -1 (usize::MAX) when not found.
            if addr > 3 && addr != usize::MAX {
                return p;
            }
        }
        if module_addr != 0 {
            return GetProcAddress(module_addr as *mut c_void, name);
        }
        ptr::null_mut()
    }
}

#[cfg(target_os = "macos")]
unsafe extern "C" fn get_gl_proc_address(_ctx: *mut c_void, name: *const c_char) -> *mut c_void {
    use std::sync::OnceLock;
    static GL_FRAMEWORK: OnceLock<usize> = OnceLock::new();
    let handle = *GL_FRAMEWORK.get_or_init(|| unsafe {
        libc::dlopen(c"/System/Library/Frameworks/OpenGL.framework/OpenGL".as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL) as usize
    });
    unsafe {
        if handle != 0 {
            let p = libc::dlsym(handle as *mut c_void, name);
            if !p.is_null() {
                return p;
            }
        }
        libc::dlsym(libc::RTLD_DEFAULT, name)
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
unsafe extern "C" fn get_gl_proc_address(_ctx: *mut c_void, _name: *const c_char) -> *mut c_void {
    ptr::null_mut()
}

// ---------------------------------------------------------------------------- Wakeup callback

struct WakeState {
    needs_redraw: AtomicBool,
    gl_failed: AtomicBool,
    repaint: Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
}

unsafe extern "C" fn on_mpv_render_update(cb_ctx: *mut c_void) {
    if cb_ctx.is_null() {
        return;
    }
    // SAFETY: cb_ctx is a leaked Arc<WakeState> owned by RenderInner until Drop.
    let wake = unsafe { &*(cb_ctx as *const WakeState) };
    wake.needs_redraw.store(true, Ordering::Release);
    if let Ok(guard) = wake.repaint.lock()
        && let Some(cb) = guard.as_ref()
    {
        cb();
    }
}

// ---------------------------------------------------------------------------- Player state & API

#[derive(Clone, Debug)]
pub struct PlayerStatus {
    pub active: bool,
    pub paused: bool,
    pub buffering: bool,
    pub idle: bool,
    pub eof: bool,
    pub position: f64,
    pub duration: f64,
    pub volume: f64,
    pub muted: bool,
    pub speed: f64,
    pub video_w: i64,
    pub video_h: i64,
    pub cache_speed_bps: u64,
}

impl Default for PlayerStatus {
    fn default() -> Self {
        Self {
            active: false,
            paused: true,
            buffering: false,
            idle: false,
            eof: false,
            position: 0.0,
            duration: 0.0,
            volume: 100.0,
            muted: false,
            speed: 1.0,
            video_w: 0,
            video_h: 0,
            cache_speed_bps: 0,
        }
    }
}

struct GlTarget {
    fbo: glow::Framebuffer,
    tex: glow::Texture,
    w: i32,
    h: i32,
}

enum RenderBackend {
    None,
    OpenGl {
        ctx: *mut MpvRenderContext,
        target: Option<GlTarget>,
    },
    Software {
        ctx: *mut MpvRenderContext,
        buf: Vec<u8>,
        w: usize,
        h: usize,
        tex: Option<egui::TextureHandle>,
    },
}

// SAFETY: RenderBackend is only accessed under the Player mutex on the UI/GL thread.
unsafe impl Send for RenderBackend {}

struct Inner {
    handle: *mut MpvHandle,
    render: RenderBackend,
    pending_video: Option<String>,
    wake: *const WakeState,
    active: bool,
}

// SAFETY: libmpv handle is thread-safe per mpv docs; all mutations are serialized by Mutex.
unsafe impl Send for Inner {}

impl Drop for Inner {
    fn drop(&mut self) {
        unsafe {
            match &mut self.render {
                RenderBackend::OpenGl { ctx, .. } | RenderBackend::Software { ctx, .. } if !ctx.is_null() => {
                    mpv_render_context_set_update_callback(*ctx, None, ptr::null_mut());
                    mpv_render_context_free(*ctx);
                    *ctx = ptr::null_mut();
                }
                _ => {}
            }
            if !self.handle.is_null() {
                mpv_terminate_destroy(self.handle);
                self.handle = ptr::null_mut();
            }
            if !self.wake.is_null() {
                drop(Arc::from_raw(self.wake));
                self.wake = ptr::null();
            }
        }
    }
}

/// Platform-safe default hardware decoding mode for embedded `libmpv`.
/// Overridable via `YOUTUBE_RS_HWDEC` (e.g. `no`, `auto-copy`, `vaapi-copy`, `d3d11va-copy`, `videotoolbox-copy`).
fn default_hwdec() -> String {
    if let Ok(v) = std::env::var("YOUTUBE_RS_HWDEC") {
        let trimmed = v.trim();
        if !trimmed.is_empty() {
            return trimmed.to_owned();
        }
    }
    #[cfg(target_os = "macos")]
    {
        "videotoolbox-copy".to_owned()
    }
    #[cfg(target_os = "windows")]
    {
        "d3d11va-copy".to_owned()
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        "no".to_owned()
    }
}

/// Thread-safe handle to the embedded `libmpv` video/audio player.
#[derive(Clone)]
pub struct VideoPlayer {
    inner: Arc<Mutex<Inner>>,
    wake: Arc<WakeState>,
}

impl VideoPlayer {
    /// Create and initialize a `libmpv` instance configured for embedded rendering.
    pub fn new() -> anyhow::Result<Self> {
        Self::new_with_opts(false)
    }

    /// Lightweight `libmpv` instance for inline hover previews (4 MiB cache, 2 decoder threads).
    pub fn new_preview() -> anyhow::Result<Self> {
        Self::new_with_opts(true)
    }

    fn new_with_opts(preview: bool) -> anyhow::Result<Self> {
        let handle = unsafe { mpv_create() };
        if handle.is_null() {
            anyhow::bail!("mpv_create returned null");
        }
        let set_opt = |k: &str, v: &str| -> anyhow::Result<()> {
            let ck = CString::new(k)?;
            let cv = CString::new(v)?;
            check(unsafe { mpv_set_option_string(handle, ck.as_ptr(), cv.as_ptr()) })
        };

        let hwdec = if preview { "no".to_owned() } else { default_hwdec() };
        let init = (|| -> anyhow::Result<()> {
            set_opt("vo", "libmpv")?;
            // Platform-safe hardware decode (macOS VideoToolbox / Windows D3D11VA copy-back;
            // Linux defaults to multi-threaded software decode to avoid Intel VA-API AV1/VP9
            // corruption, overridable via `YOUTUBE_RS_HWDEC=auto-copy`).
            set_opt("hwdec", &hwdec)?;
            if hwdec != "no" {
                set_opt("hwdec-codecs", "all")?;
            }
            set_opt("vd-lavc-threads", if preview { "2" } else { "0" })?;
            set_opt("opengl-pbo", "no")?;
            set_opt("keep-open", "yes")?;
            set_opt("ytdl", "no")?;
            set_opt("idle", "yes")?;
            set_opt("osc", "no")?;
            set_opt("osd-level", "0")?;
            set_opt("input-default-bindings", "no")?;
            set_opt("input-vo-keyboard", "no")?;
            set_opt("cache", "yes")?;
            set_opt("demuxer-max-bytes", if preview { "4MiB" } else { "64MiB" })?;
            set_opt("demuxer-max-back-bytes", if preview { "1MiB" } else { "32MiB" })?;
            set_opt("cache-secs", if preview { "10" } else { "120" })?;
            set_opt("demuxer-seekable-cache", "yes")?;
            set_opt("hr-seek", "yes")?;
            set_opt("hr-seek-framedrop", "no")?;
            set_opt("cache-pause", "yes")?;
            set_opt("cache-pause-initial", "yes")?;
            set_opt("cache-pause-wait", if preview { "0.2" } else { "1.0" })?;
            set_opt("initial-audio-sync", "yes")?;
            set_opt("audio-wait-open", if preview { "0" } else { "0.5" })?;
            set_opt("audio-exclusive", "no")?;
            set_opt("stream-lavf-o", "reconnect=1,reconnect_streamed=1,reconnect_delay_max=2")?;
            set_opt("network-timeout", "15")?;
            check(unsafe { mpv_initialize(handle) })
        })();

        if let Err(e) = init {
            unsafe { mpv_terminate_destroy(handle) };
            return Err(e);
        }

        let wake = Arc::new(WakeState {
            needs_redraw: AtomicBool::new(false),
            gl_failed: AtomicBool::new(false),
            repaint: Mutex::new(None),
        });
        let wake_ptr = Arc::into_raw(wake.clone());

        Ok(Self {
            inner: Arc::new(Mutex::new(Inner {
                handle,
                render: RenderBackend::None,
                pending_video: None,
                wake: wake_ptr,
                active: false,
            })),
            wake,
        })
    }

    /// Register a callback invoked whenever libmpv has a new frame ready to draw.
    pub fn set_repaint_callback(&self, cb: impl Fn() + Send + Sync + 'static) {
        *self.wake.repaint.lock().unwrap() = Some(Box::new(cb));
    }

    /// Load a YouTube stream: primary `video_url` (or HLS manifest), optional separate
    /// adaptive `audio_url`, optional caption URLs, and User-Agent.
    pub fn load(
        &self,
        video_url: &str,
        audio_url: Option<&str>,
        user_agent: Option<&str>,
        start_secs: f64,
    ) -> anyhow::Result<()> {
        self.load_stream(video_url, audio_url, user_agent, start_secs, false)
    }

    pub fn preload(&self, video: &str, audio: Option<&str>, agent: Option<&str>) -> anyhow::Result<()> {
        self.set_muted(true)?;
        self.load_stream(video, audio, agent, 0.0, true)
    }

    fn load_stream(&self, video_url: &str, audio_url: Option<&str>, user_agent: Option<&str>, start_secs: f64, paused: bool) -> anyhow::Result<()> {
        let mut inner = self.inner.lock().unwrap();
        inner.pending_video = None;
        // Flush any active stream before loading a new URL/quality so libmpv immediately
        // switches resolution instead of keeping buffered frames from the previous stream.
        if inner.active {
            let _ = Self::command(inner.handle, &["stop"]);
        }
        if let Some(ua) = user_agent {
            Self::set_str(inner.handle, "user-agent", ua)?;
        }
        // Set `audio-files` via MPV_FORMAT_NODE_ARRAY so `https://...` URLs are never
        // split on `:` (the Unix path-list separator for string properties).
        Self::set_string_list(inner.handle, "audio-files", audio_url.map(|s| vec![s]).unwrap_or_default().as_slice())?;
        if start_secs > 0.5 {
            Self::set_str(inner.handle, "start", &format!("{start_secs:.2}"))?;
        } else {
            Self::set_str(inner.handle, "start", "none")?;
        }
        log::info!("mpv: loading video (separate audio: {})", audio_url.is_some());
        Self::set_flag(inner.handle, "pause", paused)?;
        // With vo=libmpv, opening a fast local/cached file before the first
        // paint can leave mpv without a video output. Keep only the latest load.
        if matches!(inner.render, RenderBackend::None) {
            inner.pending_video = Some(video_url.to_owned());
        } else {
            Self::command(inner.handle, &["loadfile", video_url, "replace"])?;
        }
        inner.active = true;
        Ok(())
    }

    /// Add an external subtitle/caption track URL (e.g. YouTube WebVTT/SRT) and select it.
    pub fn add_subtitle(&self, url: &str, title: &str, lang: &str) -> anyhow::Result<()> {
        let inner = self.inner.lock().unwrap();
        Self::command(inner.handle, &["sub-add", url, "select", title, lang])
    }

    /// Toggle or disable subtitles (`None` hides subtitles, `Some(id)` selects track `id`).
    pub fn set_subtitle(&self, track_id: Option<i64>) -> anyhow::Result<()> {
        let inner = self.inner.lock().unwrap();
        match track_id {
            Some(id) => Self::set_str(inner.handle, "sid", &id.to_string()),
            None => Self::set_str(inner.handle, "sid", "no"),
        }
    }

    pub fn set_paused(&self, paused: bool) -> anyhow::Result<()> {
        let inner = self.inner.lock().unwrap();
        Self::set_flag(inner.handle, "pause", paused)
    }

    pub fn toggle_pause(&self) -> anyhow::Result<()> {
        let inner = self.inner.lock().unwrap();
        let cur = Self::get_flag(inner.handle, "pause").unwrap_or(false);
        Self::set_flag(inner.handle, "pause", !cur)
    }

    pub fn seek_abs(&self, secs: f64) -> anyhow::Result<()> {
        let inner = self.inner.lock().unwrap();
        let s = format!("{:.3}", secs.max(0.0));
        Self::command_async(inner.handle, &["seek", &s, "absolute"])
    }

    pub fn seek_rel(&self, delta_secs: f64) -> anyhow::Result<()> {
        let inner = self.inner.lock().unwrap();
        let s = format!("{delta_secs:.3}");
        Self::command_async(inner.handle, &["seek", &s, "relative"])
    }

    pub fn set_volume(&self, volume_0_to_100: f64) -> anyhow::Result<()> {
        let inner = self.inner.lock().unwrap();
        Self::set_double(inner.handle, "volume", volume_0_to_100.clamp(0.0, 150.0))
    }

    pub fn set_muted(&self, muted: bool) -> anyhow::Result<()> {
        let inner = self.inner.lock().unwrap();
        Self::set_flag(inner.handle, "mute", muted)
    }

    pub fn set_speed(&self, speed: f64) -> anyhow::Result<()> {
        let inner = self.inner.lock().unwrap();
        Self::set_double(inner.handle, "speed", speed.clamp(0.25, 4.0))
    }

    pub fn set_stable_volume(&self, on: bool) -> anyhow::Result<()> {
        let inner = self.inner.lock().unwrap();
        Self::set_str(inner.handle, "af", if on { "lavfi=[dynaudnorm]" } else { "" })
    }

    /// Cap or auto-select HLS livestream bitrate (`"max"`, `"min"`, `"no"`, or bits/sec string).
    pub fn set_hls_bitrate(&self, val: &str) -> anyhow::Result<()> {
        let inner = self.inner.lock().unwrap();
        Self::set_str(inner.handle, "hls-bitrate", val)
    }

    /// Toggle video rendering (`true` = normal video, `false` = audio-only mode for podcasts/battery).
    pub fn set_video_enabled(&self, on: bool) -> anyhow::Result<()> {
        let inner = self.inner.lock().unwrap();
        Self::set_str(inner.handle, "vid", if on { "auto" } else { "no" })
    }

    /// Switch hardware video decoding mode live (`"auto-copy"` / `"no"` / platform default).
    pub fn set_hwdec(&self, on: bool) -> anyhow::Result<()> {
        let inner = self.inner.lock().unwrap();
        let mode = if on {
            #[cfg(target_os = "macos")]
            { "videotoolbox-copy" }
            #[cfg(target_os = "windows")]
            { "d3d11va-copy" }
            #[cfg(not(any(target_os = "macos", target_os = "windows")))]
            { "auto-copy" }
        } else {
            "no"
        };
        Self::set_str(inner.handle, "hwdec", mode)
    }

    /// Update live subtitle text scale (`0.75`..`1.5`) and background box opacity (`0.0`..`1.0`).
    pub fn set_caption_style(&self, scale: f64, bg_opacity: f32) -> anyhow::Result<()> {
        let inner = self.inner.lock().unwrap();
        Self::set_double(inner.handle, "sub-scale", scale.clamp(0.5, 2.0))?;
        let alpha = bg_opacity.clamp(0.0, 1.0);
        Self::set_str(inner.handle, "sub-back-color", &format!("0.0/0.0/0.0/{alpha:.2}"))
    }

    /// Step forward one frame (pauses if playing, just like YouTube's `.` key).
    pub fn frame_step(&self) -> anyhow::Result<()> {
        let inner = self.inner.lock().unwrap();
        Self::command_async(inner.handle, &["frame-step"])
    }

    /// Step backward one frame (pauses if playing, just like YouTube's `,` key).
    pub fn frame_back_step(&self) -> anyhow::Result<()> {
        let inner = self.inner.lock().unwrap();
        Self::command_async(inner.handle, &["frame-back-step"])
    }

    pub fn stop(&self) {
        let mut inner = self.inner.lock().unwrap();
        let _ = Self::command(inner.handle, &["stop"]);
        inner.pending_video = None;
        inner.active = false;
    }

    fn start_pending(inner: &mut Inner) {
        if let Some(url) = inner.pending_video.take()
            && let Err(err) = Self::command_async(inner.handle, &["loadfile", &url, "replace"])
        {
            log::warn!("Failed to queue playback after renderer initialization: {err}");
        }
    }

    /// Latest contiguous cached interval containing the current playhead.
    pub fn seekable_end(&self, position: f64) -> Option<f64> {
        let inner = self.inner.lock().unwrap();
        let mut root = MpvNode { format: 0, u: MpvNodeUnion { int64: 0 } };
        // SAFETY: mpv initializes the node on success. Its children remain valid
        // until the matching free below. Only copy numeric values out of the tree.
        unsafe {
            if mpv_get_property(inner.handle, c"demuxer-cache-state".as_ptr(), MPV_FORMAT_NODE, (&mut root as *mut MpvNode).cast()) < 0 {
                return None;
            }
            let result = root.field(c"seekable-ranges").and_then(|ranges| {
                if ranges.format != MPV_FORMAT_NODE_ARRAY { return None; }
                let list = ranges.u.list.as_ref()?;
                let mut end = position;
                // Ranges may overlap and arrive in any order.
                for _ in 0..list.num {
                    let before = end;
                    for i in 0..list.num {
                        let range = &*list.values.add(i as usize);
                        if let (Some(a), Some(b)) = (range.field(c"start"), range.field(c"end"))
                            && a.format == MPV_FORMAT_DOUBLE && b.format == MPV_FORMAT_DOUBLE
                            && a.u.double <= end && b.u.double.is_finite()
                        {
                            end = end.max(b.u.double);
                        }
                    }
                    if before == end { break; }
                }
                (end > position).then_some(end)
            });
            mpv_free_node_contents(&mut root);
            result
        }
    }

    pub fn status(&self) -> PlayerStatus {
        let inner = self.inner.lock().unwrap();
        if !inner.active {
            return PlayerStatus::default();
        }
        let h = inner.handle;
        PlayerStatus {
            active: true,
            paused: Self::get_flag(h, "pause").unwrap_or(false),
            idle: Self::get_flag(h, "idle-active").unwrap_or(false),
            buffering: Self::get_flag(h, "paused-for-cache").unwrap_or(false),
            eof: Self::get_flag(h, "eof-reached").unwrap_or(false),
            position: Self::get_double(h, "time-pos").unwrap_or(0.0).max(0.0),
            duration: Self::get_double(h, "duration").unwrap_or(0.0).max(0.0),
            volume: Self::get_double(h, "volume").unwrap_or(100.0),
            muted: Self::get_flag(h, "mute").unwrap_or(false),
            speed: Self::get_double(h, "speed").unwrap_or(1.0),
            video_w: Self::get_i64(h, "video-params/w").unwrap_or(0),
            video_h: Self::get_i64(h, "video-params/h").unwrap_or(0),
            cache_speed_bps: Self::get_i64(h, "cache-speed").unwrap_or(0).max(0) as u64,
        }
    }

    /// Initialize the hidden player's output on the same thread as normal rendering.
    /// No frame is drawn into the visible player's viewport.
    pub fn prime_renderer(&self, ui: &egui::Ui, rect: egui::Rect, use_opengl: bool) {
        if self.inner.lock().unwrap().pending_video.is_none() {
            return;
        }
        if use_opengl && !self.wake.gl_failed.load(Ordering::Acquire) {
            let player = self.clone();
            ui.painter().add(egui::PaintCallback {
                rect,
                callback: Arc::new(eframe::egui_glow::CallbackFn::new(move |_, _| player.init_gl())),
            });
        } else {
            self.init_sw();
        }
    }

    /// Paint the current video frame into `rect` inside `ui`.
    /// Uses zero-copy OpenGL FBO blitting on `glow` and automatically falls back to software
    /// rendering on `wgpu` or if OpenGL context init fails on a driver.
    pub fn paint(&self, ui: &mut egui::Ui, rect: egui::Rect, use_opengl: bool) {
        if use_opengl && !self.wake.gl_failed.load(Ordering::Acquire) {
            let player = self.clone();
            let cb = egui::PaintCallback {
                rect,
                callback: Arc::new(eframe::egui_glow::CallbackFn::new(move |info, painter| {
                    player.render_gl(painter.gl(), &info);
                })),
            };
            ui.painter().add(cb);
        } else {
            self.render_sw(ui, rect);
        }
    }

    fn init_gl(&self) {
        let mut inner = self.inner.lock().unwrap();
        if matches!(inner.render, RenderBackend::None) {
            let mut gl_init = MpvOpenGlInitParams {
                get_proc_address: Some(get_gl_proc_address),
                get_proc_address_ctx: ptr::null_mut(),
            };
            let mut params = [
                MpvRenderParam { param_type: MPV_RENDER_PARAM_API_TYPE, data: c"opengl".as_ptr() as *mut c_void },
                MpvRenderParam { param_type: MPV_RENDER_PARAM_OPENGL_INIT_PARAMS, data: (&mut gl_init as *mut MpvOpenGlInitParams).cast() },
                MpvRenderParam { param_type: MPV_RENDER_PARAM_INVALID, data: ptr::null_mut() },
            ];
            let mut ctx: *mut MpvRenderContext = ptr::null_mut();
            let rc = unsafe { mpv_render_context_create(&mut ctx, inner.handle, params.as_mut_ptr()) };
            if rc < 0 || ctx.is_null() {
                log::error!("libmpv OpenGL render context init failed ({}); falling back to software renderer", mpv_err(rc));
                self.wake.gl_failed.store(true, Ordering::Release);
                if let Ok(guard) = self.wake.repaint.lock()
                    && let Some(cb) = guard.as_ref()
                {
                    cb();
                }
                return;
            }
            unsafe {
                mpv_render_context_set_update_callback(ctx, Some(on_mpv_render_update), inner.wake as *mut c_void);
            }
            inner.render = RenderBackend::OpenGl { ctx, target: None };
            Self::start_pending(&mut inner);
        }
    }

    fn render_gl(&self, gl: &glow::Context, info: &egui::PaintCallbackInfo) {
        if !info.viewport.is_finite() {
            return;
        }
        // Use the full unclipped logical viewport so scrolling partially off-screen crops cleanly
        // via gl.scissor instead of squishing/shrinking the video frame, clamped safely to screen bounds.
        let ppp = info.pixels_per_point;
        let max_w = (info.screen_size_px[0] as i32).clamp(1, 4096);
        let max_h = (info.screen_size_px[1] as i32).clamp(1, 4096);
        let full_left = (info.viewport.left() * ppp).round() as i32;
        let full_right = (info.viewport.right() * ppp).round() as i32;
        let full_top = (info.viewport.top() * ppp).round() as i32;
        let full_bot = (info.viewport.bottom() * ppp).round() as i32;
        let w = (full_right - full_left).clamp(1, max_w);
        let h = (full_bot - full_top).clamp(1, max_h);
        let full_from_bottom = max_h - full_bot;

        self.init_gl();
        let mut inner = self.inner.lock().unwrap();
        let RenderBackend::OpenGl { ctx, target } = &mut inner.render else { return };

        // Ensure offscreen FBO matches viewport size.
        let need_resize = target.as_ref().is_none_or(|t| t.w != w || t.h != h);
        if need_resize {
            if let Some(old) = target.take() {
                unsafe {
                    gl.delete_framebuffer(old.fbo);
                    gl.delete_texture(old.tex);
                }
            }
            unsafe {
                let Ok(fbo) = gl.create_framebuffer() else { return };
                let Ok(tex) = gl.create_texture() else {
                    gl.delete_framebuffer(fbo);
                    return;
                };
                gl.bind_texture(glow::TEXTURE_2D, Some(tex));
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
                gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, w, h, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
                gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0);
                gl.bind_framebuffer(glow::FRAMEBUFFER, None);
                gl.bind_texture(glow::TEXTURE_2D, None);
                *target = Some(GlTarget { fbo, tex, w, h });
            }
        }

        let Some(t) = target.as_ref() else { return };
        let flags = unsafe { mpv_render_context_update(*ctx) };
        let redraw = self.wake.needs_redraw.swap(false, Ordering::AcqRel);
        if (flags & MPV_RENDER_UPDATE_FRAME) != 0 || redraw || need_resize {
            let mut fbo_param = MpvOpenGlFbo {
                fbo: t.fbo.0.get() as c_int,
                w: t.w,
                h: t.h,
                internal_format: glow::RGBA8 as c_int,
            };
            let mut flip_y: c_int = 1;
            let mut params = [
                MpvRenderParam { param_type: MPV_RENDER_PARAM_OPENGL_FBO, data: (&mut fbo_param as *mut MpvOpenGlFbo).cast() },
                MpvRenderParam { param_type: MPV_RENDER_PARAM_FLIP_Y, data: (&mut flip_y as *mut c_int).cast() },
                MpvRenderParam { param_type: MPV_RENDER_PARAM_INVALID, data: ptr::null_mut() },
            ];
            unsafe {
                // Disable scissor during mpv's offscreen FBO render pass so egui's scissor never clips it.
                gl.disable(glow::SCISSOR_TEST);
                let _ = mpv_render_context_render(*ctx, params.as_mut_ptr());
                mpv_render_context_report_swap(*ctx);
            }
        }

        // Restore egui's exact clip scissor (mpv modifies GL scissor internally!) before blitting to screen.
        let clip = info.clip_rect_in_pixels();
        unsafe {
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(clip.left_px, clip.from_bottom_px, clip.width_px, clip.height_px);
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(t.fbo));
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, None);
            gl.blit_framebuffer(
                0,
                0,
                t.w,
                t.h,
                full_left,
                full_from_bottom,
                full_left + w,
                full_from_bottom + h,
                glow::COLOR_BUFFER_BIT,
                glow::LINEAR,
            );
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        }
    }

    fn init_sw(&self) {
        let mut inner = self.inner.lock().unwrap();
        if matches!(inner.render, RenderBackend::None) {
            let mut params = [
                MpvRenderParam { param_type: MPV_RENDER_PARAM_API_TYPE, data: c"sw".as_ptr() as *mut c_void },
                MpvRenderParam { param_type: MPV_RENDER_PARAM_INVALID, data: ptr::null_mut() },
            ];
            let mut ctx: *mut MpvRenderContext = ptr::null_mut();
            let rc = unsafe { mpv_render_context_create(&mut ctx, inner.handle, params.as_mut_ptr()) };
            if rc < 0 || ctx.is_null() {
                log::error!("libmpv SW render context init failed: {}", mpv_err(rc));
                return;
            }
            unsafe {
                mpv_render_context_set_update_callback(ctx, Some(on_mpv_render_update), inner.wake as *mut c_void);
            }
            inner.render = RenderBackend::Software { ctx, buf: Vec::new(), w: 0, h: 0, tex: None };
            Self::start_pending(&mut inner);
        }
    }

    fn render_sw(&self, ui: &mut egui::Ui, rect: egui::Rect) {
        let ppp = ui.ctx().pixels_per_point();
        let w = ((rect.width() * ppp).round() as usize).clamp(16, 1920);
        let h = ((rect.height() * ppp).round() as usize).clamp(16, 1080);

        self.init_sw();
        let mut inner = self.inner.lock().unwrap();
        let RenderBackend::Software { ctx, buf, w: bw, h: bh, tex } = &mut inner.render else { return };
        let flags = unsafe { mpv_render_context_update(*ctx) };
        let redraw = self.wake.needs_redraw.swap(false, Ordering::AcqRel);
        if (flags & MPV_RENDER_UPDATE_FRAME) != 0 || redraw || *bw != w || *bh != h {
            *bw = w;
            *bh = h;
            buf.resize(w * h * 4, 0);
            let mut size: [c_int; 2] = [w as c_int, h as c_int];
            let mut stride: usize = w * 4;
            let mut params = [
                MpvRenderParam { param_type: MPV_RENDER_PARAM_SW_SIZE, data: size.as_mut_ptr().cast() },
                MpvRenderParam { param_type: MPV_RENDER_PARAM_SW_FORMAT, data: c"rgb0".as_ptr() as *mut c_void },
                MpvRenderParam { param_type: MPV_RENDER_PARAM_SW_STRIDE, data: (&mut stride as *mut usize).cast() },
                MpvRenderParam { param_type: MPV_RENDER_PARAM_SW_POINTER, data: buf.as_mut_ptr().cast() },
                MpvRenderParam { param_type: MPV_RENDER_PARAM_INVALID, data: ptr::null_mut() },
            ];
            let rc = unsafe { mpv_render_context_render(*ctx, params.as_mut_ptr()) };
            if rc < 0 {
                log::warn!("libmpv software render failed: {}", mpv_err(rc));
                return;
            }
            unsafe { mpv_render_context_report_swap(*ctx) };
            // libmpv guarantees rgb0. Its padding byte is not an alpha channel.
            for pixel in buf.as_chunks_mut::<4>().0 {
                pixel[3] = 255;
            }
            let img = egui::ColorImage::from_rgba_premultiplied([w, h], buf);
            match tex {
                Some(t) => t.set(img, egui::TextureOptions::LINEAR),
                None => *tex = Some(ui.ctx().load_texture("mpv-sw-frame", img, egui::TextureOptions::LINEAR)),
            }
        }
        if let Some(t) = tex {
            ui.painter().image(t.id(), rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
        }
    }

    // ---- Low-level helpers

    fn command(handle: *mut MpvHandle, args: &[&str]) -> anyhow::Result<()> {
        let cargs: Vec<CString> = args.iter().map(|s| CString::new(*s)).collect::<Result<_, _>>()?;
        let mut ptrs: Vec<*const c_char> = cargs.iter().map(|s| s.as_ptr()).collect();
        ptrs.push(ptr::null());
        check(unsafe { mpv_command(handle, ptrs.as_ptr()) })
    }

    fn command_async(handle: *mut MpvHandle, args: &[&str]) -> anyhow::Result<()> {
        let cargs: Vec<CString> = args.iter().map(|s| CString::new(*s)).collect::<Result<_, _>>()?;
        let mut ptrs: Vec<*const c_char> = cargs.iter().map(|s| s.as_ptr()).collect();
        ptrs.push(ptr::null());
        check(unsafe { mpv_command_async(handle, 0, ptrs.as_ptr()) })
    }

    fn set_str(handle: *mut MpvHandle, name: &str, val: &str) -> anyhow::Result<()> {
        let cn = CString::new(name)?;
        let cv = CString::new(val)?;
        check(unsafe { mpv_set_property_string(handle, cn.as_ptr(), cv.as_ptr()) })
    }

    fn set_string_list(handle: *mut MpvHandle, name: &str, items: &[&str]) -> anyhow::Result<()> {
        let cn = CString::new(name)?;
        let cstrings: Vec<CString> = items.iter().map(|s| CString::new(*s)).collect::<Result<_, _>>()?;
        let mut nodes: Vec<MpvNode> = cstrings
            .iter()
            .map(|cs| MpvNode {
                u: MpvNodeUnion { string: cs.as_ptr() as *mut c_char },
                format: MPV_FORMAT_STRING,
            })
            .collect();
        let mut list = MpvNodeList {
            num: nodes.len() as c_int,
            values: if nodes.is_empty() { ptr::null_mut() } else { nodes.as_mut_ptr() },
            keys: ptr::null_mut(),
        };
        let mut root = MpvNode {
            u: MpvNodeUnion { list: &mut list },
            format: MPV_FORMAT_NODE_ARRAY,
        };
        check(unsafe { mpv_set_property(handle, cn.as_ptr(), MPV_FORMAT_NODE, (&mut root as *mut MpvNode).cast()) })
    }

    fn set_flag(handle: *mut MpvHandle, name: &str, val: bool) -> anyhow::Result<()> {
        let cn = CString::new(name)?;
        let mut v: c_int = if val { 1 } else { 0 };
        check(unsafe { mpv_set_property(handle, cn.as_ptr(), MPV_FORMAT_FLAG, (&mut v as *mut c_int).cast()) })
    }

    fn set_double(handle: *mut MpvHandle, name: &str, mut val: f64) -> anyhow::Result<()> {
        let cn = CString::new(name)?;
        check(unsafe { mpv_set_property(handle, cn.as_ptr(), MPV_FORMAT_DOUBLE, (&mut val as *mut c_double).cast()) })
    }

    fn get_flag(handle: *mut MpvHandle, name: &str) -> Option<bool> {
        let cn = CString::new(name).ok()?;
        let mut v: c_int = 0;
        let rc = unsafe { mpv_get_property(handle, cn.as_ptr(), MPV_FORMAT_FLAG, (&mut v as *mut c_int).cast()) };
        (rc >= 0).then_some(v != 0)
    }

    fn get_double(handle: *mut MpvHandle, name: &str) -> Option<f64> {
        let cn = CString::new(name).ok()?;
        let mut v: c_double = 0.0;
        let rc = unsafe { mpv_get_property(handle, cn.as_ptr(), MPV_FORMAT_DOUBLE, (&mut v as *mut c_double).cast()) };
        (rc >= 0).then_some(v)
    }

    fn get_i64(handle: *mut MpvHandle, name: &str) -> Option<i64> {
        let cn = CString::new(name).ok()?;
        let mut v: i64 = 0;
        let rc = unsafe { mpv_get_property(handle, cn.as_ptr(), MPV_FORMAT_INT64, (&mut v as *mut i64).cast()) };
        (rc >= 0).then_some(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_paint_decodes_a_video_loaded_before_renderer_creation() {
        // A tiny white YUV clip exercises libmpv without a network, GPU or external encoder.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("white.y4m");
        let mut clip = b"YUV4MPEG2 W32 H18 F10:1 Ip A1:1 C420jpeg\n".to_vec();
        for _ in 0..20 {
            clip.extend_from_slice(b"FRAME\n");
            clip.extend_from_slice(&[235; 32 * 18]);
            clip.extend_from_slice(&[128; 32 * 9]);
        }
        std::fs::write(&path, clip).unwrap();
        let player = VideoPlayer::new().unwrap();
        player.set_hwdec(false).unwrap();
        player.load(path.to_str().unwrap(), None, None, 0.0).unwrap();
        let ctx = egui::Context::default();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            ctx.run_ui(Default::default(), |ui| {
                player.paint(ui, egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(64.0, 36.0)), false);
            }).textures_delta.clear();
            let white = matches!(&player.inner.lock().unwrap().render,
                RenderBackend::Software { buf, .. } if buf.as_chunks::<4>().0.iter().any(|p| p[3] == 255 && p[..3].iter().all(|&c| c > 200)));
            if white && player.status().video_w == 32 {
                break;
            }
            assert!(std::time::Instant::now() < deadline, "no decoded white video frame");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        player.stop();
    }

    #[test]
    fn first_paint_only_starts_the_latest_uncancelled_load() {
        let player = VideoPlayer::new().unwrap();
        player.load("first.mp4", None, None, 0.0).unwrap();
        player.load("second.mp4", None, None, 0.0).unwrap();
        assert_eq!(player.inner.lock().unwrap().pending_video.as_deref(), Some("second.mp4"));
        player.stop();
        assert!(player.inner.lock().unwrap().pending_video.is_none());
        assert!(!player.status().active);
    }

    #[test]
    fn mpv_initializes_and_updates_properties() {
        let player = VideoPlayer::new().expect("libmpv should initialize");
        player.set_volume(75.0).unwrap();
        player.set_speed(1.5).unwrap();
        player.set_muted(true).unwrap();
        // Verify every property set by `load()` exists in libmpv, including URL list with colons.
        {
            let inner = player.inner.lock().unwrap();
            VideoPlayer::set_str(inner.handle, "user-agent", "yt-rs-test").unwrap();
            VideoPlayer::set_string_list(inner.handle, "audio-files", &["https://rr1---sn.googlevideo.com/videoplayback?itag=251"]).unwrap();
            VideoPlayer::set_string_list(inner.handle, "audio-files", &[]).unwrap();
            VideoPlayer::set_str(inner.handle, "start", "none").unwrap();
        }
        // Inactive before load, so status returns sensible defaults (speed 1.0, volume 100).
        let st = player.status();
        assert!(!st.active);
        assert_eq!(st.speed, 1.0);
        assert_eq!(st.volume, 100.0);
        player.stop();
    }
}
