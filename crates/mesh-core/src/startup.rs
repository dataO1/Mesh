//! What both programs do first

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
#[cfg(windows)]
pub fn show_error(program: &str, message: &str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(window: *mut std::ffi::c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
    }
    const MB_ICONERROR: u32 = 0x10;
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let text = wide(&format!("{program} has to close:\n\n{message}\n\nCtrl+C copies this text."));
    let caption = wide(program);
    // SAFETY: both texts end with a zero and live until the call returns
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), MB_ICONERROR) };
}

#[cfg(not(windows))]
pub fn show_error(_program: &str, _message: &str) {}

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
