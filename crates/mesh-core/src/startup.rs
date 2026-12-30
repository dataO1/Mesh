//! What both programs do first, and what they do when something goes wrong

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Show a window with the reason when the program's main thread panics.
///
/// The Windows programs have no console, so they would just disappear. On other
/// systems the reason is in the terminal or the journal, and this does nothing.
/// Call it after `procspawn::init()`: worker processes report their panics.
pub fn show_fatal_errors(program: &'static str) {
    #[cfg(not(windows))]
    let _ = program;
    #[cfg(windows)]
    {
        let default_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            default_hook(info);
            if std::thread::current().name() == Some("main") {
                show_error(program, &info.to_string());
            }
        }));
    }
}

/// Show an error in a window and wait until it is closed. Only on Windows.
pub fn show_error(program: &str, message: &str) {
    const MB_ICONERROR: u32 = 0x10;
    message_box(program, &format!("{program} has to close:\n\n{message}\n\nCtrl+C copies this text."), MB_ICONERROR);
}

/// Ask a question in a window. Only on Windows, otherwise the answer is no.
fn ask(program: &str, question: &str) -> bool {
    const MB_YESNO: u32 = 0x4;
    const MB_ICONWARNING: u32 = 0x30;
    const MB_TOPMOST: u32 = 0x4_0000;
    const IDYES: i32 = 6;
    message_box(program, question, MB_YESNO | MB_ICONWARNING | MB_TOPMOST) == IDYES
}

#[cfg(windows)]
fn message_box(title: &str, text: &str, kind: u32) -> i32 {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(window: *mut std::ffi::c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
    }
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (text, title) = (wide(text), wide(title));
    // SAFETY: both texts end with a zero and live until the call returns
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), kind) }
}

#[cfg(not(windows))]
fn message_box(_title: &str, _text: &str, _kind: u32) -> i32 {
    0
}

/// Choose what draws the window on Windows, unless WGPU_BACKEND and
/// WGPU_POWER_PREF ask for something else.
///
/// Drawing on an AMD RX 6700 XT (driver 26.12.1) stopped for good two seconds
/// after the start, with Vulkan and with DirectX 12, and the window froze. The
/// graphics chip in the processor next to it works. It is fast enough for the
/// window and leaves the card to the stem separation, which chooses its device
/// itself. Without such a chip the card draws as before. DirectX 12 comes with
/// Windows, also on computers without a graphics card.
///
/// Call it before anything else starts threads.
pub fn choose_graphics() {
    #[cfg(windows)]
    for (name, value) in [("WGPU_BACKEND", "dx12"), ("WGPU_POWER_PREF", "low")] {
        if std::env::var_os(name).is_none() {
            std::env::set_var(name, value);
        }
    }
}

/// How often the window could not be drawn since it last worked for a while
#[derive(Default)]
struct DrawErrors {
    since: Option<Instant>,
    last: Option<Instant>,
    count: u32,
}

impl DrawErrors {
    /// Note an error. Returns true when drawing has failed all the time for
    /// `GIVE_UP`: single errors are normal, such as when the size changes.
    fn add(&mut self, now: Instant) -> bool {
        const GIVE_UP: Duration = Duration::from_secs(3);
        if self.last.is_none_or(|last| now - last > Duration::from_millis(500)) {
            *self = Self { since: Some(now), last: None, count: 0 };
        }
        self.last = Some(now);
        self.count += 1;
        self.count > 30 && self.since.is_some_and(|since| now - since >= GIVE_UP)
    }
}

/// Passes everything on to env_logger, but watches for the only sign that iced
/// gives when the graphics driver is gone: the same message for every frame,
/// thousands of times per second, while the window stands still.
struct Logger {
    inner: env_logger::Logger,
    program: &'static str,
    errors: Mutex<DrawErrors>,
}

impl log::Log for Logger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        self.inner.enabled(metadata)
    }

    fn log(&self, record: &log::Record) {
        if record.target().starts_with("iced_winit")
            && record.level() == log::Level::Error
            && record.args().to_string().contains("presenting surface")
        {
            let mut errors = self.errors.lock().unwrap_or_else(|e| e.into_inner());
            let failed = errors.add(Instant::now());
            let count = errors.count;
            drop(errors);
            if failed {
                offer_other_graphics(self.program);
            }
            if count > 5 {
                return;
            }
        }
        self.inner.log(record);
    }

    fn flush(&self) {
        self.inner.flush();
    }
}

/// Start logging to the terminal. RUST_LOG chooses what, otherwise `default`.
pub fn start_logging(program: &'static str, default: &str) {
    let inner = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(default))
        .format_timestamp_millis()
        .build();
    log::set_max_level(inner.filter());
    let _ = log::set_boxed_logger(Box::new(Logger { inner, program, errors: Mutex::default() }));
}

static LAST_FRAME: AtomicU64 = AtomicU64::new(0);

/// The window's program is alive. Call it on every update.
///
/// With DirectX 12, a graphics driver that stops working gives no error: the
/// first frame after it waits forever. So on Windows somebody looks after it in
/// the first half minute, when this happens.
pub fn window_is_alive() {
    if !cfg!(windows) {
        return;
    }
    static START: OnceLock<Instant> = OnceLock::new();
    let start = *START.get_or_init(|| {
        std::thread::spawn(|| {
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(30) {
                std::thread::sleep(Duration::from_secs(1));
                let last = Duration::from_millis(LAST_FRAME.load(Ordering::Relaxed));
                if start.elapsed().saturating_sub(last) > Duration::from_secs(8) {
                    offer_other_graphics("Mesh");
                    return;
                }
            }
        });
        Instant::now()
    });
    LAST_FRAME.store(start.elapsed().as_millis() as u64, Ordering::Relaxed);
}

/// Ask whether to start again and draw with the processor. Only on Windows,
/// where drivers do this, and only once.
fn offer_other_graphics(program: &'static str) {
    static ASKED: AtomicBool = AtomicBool::new(false);
    if !cfg!(windows) || ASKED.swap(true, Ordering::Relaxed) {
        return;
    }
    // In a thread of its own: the window may still come back
    std::thread::spawn(move || {
        let already = std::env::var_os("ICED_BACKEND").is_some();
        let text = "The graphics driver does not respond, so this window can't be drawn.\n\n\
                    A different version of the driver may help.";
        if already {
            message_box(program, text, 0x10);
        } else if ask(program, &format!(
            "{text}\n\nStart {program} again without the graphics card? Then waveforms are not shown."
        )) {
            if let Ok(exe) = std::env::current_exe() {
                let _ = std::process::Command::new(exe).env("ICED_BACKEND", "tiny-skia").spawn();
                std::process::exit(1);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_lasting_draw_errors_count() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        // One for every frame, for good
        let mut errors = DrawErrors::default();
        assert!((0..2900).all(|ms| !errors.add(at(ms))));
        assert!((2900..3100).any(|ms| errors.add(at(ms))));
        // A burst now and then, such as while the window gets another size
        let mut errors = DrawErrors::default();
        for burst in 0..20 {
            assert!((0..400).all(|ms| !errors.add(at(burst * 1000 + ms))));
        }
        // Rare but regular: the window is still drawn in between
        let mut errors = DrawErrors::default();
        assert!((0..100).all(|n| !errors.add(at(n * 600))));
    }
}
