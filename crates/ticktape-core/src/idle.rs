use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdleError {
    pub message: String,
}

impl IdleError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl std::fmt::Display for IdleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for IdleError {}

pub trait IdleSource: Send + Sync {
    fn idle_for(&self) -> std::result::Result<Duration, IdleError>;
    fn name(&self) -> &'static str;
}

#[derive(Debug, Default)]
pub struct NoIdleSource;

impl IdleSource for NoIdleSource {
    fn idle_for(&self) -> std::result::Result<Duration, IdleError> {
        Err(IdleError::new(
            "idle detection unavailable in this environment: use manual pause",
        ))
    }
    fn name(&self) -> &'static str {
        "none"
    }
}

#[derive(Debug)]
pub struct FakeIdleSource {
    pub idle: std::sync::Mutex<Duration>,
    pub fail: bool,
}

impl FakeIdleSource {
    pub fn new(idle: Duration) -> Self {
        Self {
            idle: std::sync::Mutex::new(idle),
            fail: false,
        }
    }
    pub fn set_idle(&self, idle: Duration) {
        *self.idle.lock().unwrap() = idle;
    }
}

impl IdleSource for FakeIdleSource {
    fn idle_for(&self) -> std::result::Result<Duration, IdleError> {
        if self.fail {
            return Err(IdleError::new("fake idle failure"));
        }
        Ok(*self.idle.lock().unwrap())
    }
    fn name(&self) -> &'static str {
        "fake"
    }
}

/// Tries available backends in order and returns the first that works now.
/// On Linux this tries Mutter (Wayland/GNOME) then X11 screensaver.
/// On Windows it tries GetLastInputInfo.
/// If none works, returns NoIdleSource.
pub fn detect_idle_source() -> Box<dyn IdleSource> {
    #[cfg(target_os = "windows")]
    {
        let src = WindowsIdleSource;
        if src.idle_for().is_ok() {
            return Box::new(src);
        }
    }
    #[cfg(target_os = "linux")]
    {
        let mutter = MutterIdleSource::new();
        if mutter.idle_for().is_ok() {
            return Box::new(mutter);
        }
        let x11 = X11IdleSource::new();
        if x11.idle_for().is_ok() {
            return Box::new(x11);
        }
    }
    Box::new(NoIdleSource)
}

pub fn unavailable_message() -> &'static str {
    "Idle detection unavailable in this environment: use manual pause."
}

pub fn unavailable_message_pt() -> &'static str {
    "Detecção de ociosidade indisponível neste ambiente: use pausa manual."
}

pub fn unavailable_message_es() -> &'static str {
    "Detección de inactividad no disponible en este entorno: use pausa manual."
}

#[cfg(target_os = "linux")]
pub struct X11IdleSource;

#[cfg(target_os = "linux")]
impl X11IdleSource {
    pub fn new() -> Self {
        Self
    }
}

#[cfg(target_os = "linux")]
impl Default for X11IdleSource {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(target_os = "linux")]
impl IdleSource for X11IdleSource {
    fn idle_for(&self) -> std::result::Result<Duration, IdleError> {
        use x11rb::connection::Connection;
        use x11rb::protocol::screensaver;
        let (conn, screen_num) =
            x11rb::connect(None).map_err(|e| IdleError::new(format!("X11 connect failed: {e}")))?;
        let screen = &conn.setup().roots[screen_num];
        let root = screen.root;
        let reply = screensaver::query_info(&conn, root)
            .map_err(|e| IdleError::new(format!("XScreenSaver query failed: {e}")))?
            .reply()
            .map_err(|e| IdleError::new(format!("XScreenSaver reply failed: {e}")))?;
        Ok(Duration::from_millis(u64::from(reply.ms_since_user_input)))
    }
    fn name(&self) -> &'static str {
        "x11-screensaver"
    }
}

#[cfg(target_os = "linux")]
pub struct MutterIdleSource {
    // We use a blocking zbus connection on demand to avoid holding state.
}

#[cfg(target_os = "linux")]
impl MutterIdleSource {
    pub fn new() -> Self {
        Self {}
    }
}

#[cfg(target_os = "linux")]
impl Default for MutterIdleSource {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(target_os = "linux")]
impl IdleSource for MutterIdleSource {
    fn idle_for(&self) -> std::result::Result<Duration, IdleError> {
        use zbus::blocking::{Connection, Proxy};
        let conn = Connection::session()
            .map_err(|e| IdleError::new(format!("D-Bus session connect failed: {e}")))?;
        let proxy = Proxy::new(
            &conn,
            "org.gnome.Mutter.IdleMonitor",
            "/org/gnome/Mutter/IdleMonitor/Core",
            "org.gnome.Mutter.IdleMonitor",
        )
        .map_err(|e| IdleError::new(format!("Mutter IdleMonitor proxy failed: {e}")))?;
        let ms: u64 = proxy
            .call("GetIdletime", &())
            .map_err(|e| IdleError::new(format!("Mutter IdleMonitor call failed: {e}")))?;
        Ok(Duration::from_millis(ms))
    }
    fn name(&self) -> &'static str {
        "gnome-mutter"
    }
}

#[cfg(target_os = "windows")]
pub struct WindowsIdleSource;

#[cfg(target_os = "windows")]
impl IdleSource for WindowsIdleSource {
    fn idle_for(&self) -> std::result::Result<Duration, IdleError> {
        use windows_sys::Win32::System::SystemInformation::GetTickCount;
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
        unsafe {
            let mut info = LASTINPUTINFO {
                cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
                dwTime: 0,
            };
            let ok = GetLastInputInfo(&mut info);
            if ok == 0 {
                return Err(IdleError::new("GetLastInputInfo failed"));
            }
            let tick = GetTickCount();
            let elapsed_ms = tick.wrapping_sub(info.dwTime) as u64;
            Ok(Duration::from_millis(elapsed_ms))
        }
    }
    fn name(&self) -> &'static str {
        "windows-getlastinputinfo"
    }
}
