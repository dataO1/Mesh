//! Real-time thread utilities for embedded builds (OrangePi 5 / RK3588S).
//!
//! Provides CPU affinity helpers for the big.LITTLE architecture:
//! - A55 core 0 (LITTLE): the audio callback
//! - A55 cores 1-3 (LITTLE): the workers of the audio callback
//! - A76 core 4 (big): UI
//! - A76 cores 5-7 (big): preparing jumps, together with the background work
//!   (loaders, DB, HID, GC), which may use 4-7
//!
//! Threads are only pinned when the `embedded-rt` feature is enabled.

/// Pin the current thread to A76 big cores 4-7.
///
/// Used for background/IO threads (track loading, preset building, GC,
/// DB writes, HID I/O) to keep them off the latency-sensitive A55 cores
/// where the audio callback and its workers run.
///
/// On non-embedded builds this is a no-op.
#[cfg(feature = "embedded-rt")]
pub fn pin_to_big_cores() {
    unsafe {
        let mut cpuset: libc::cpu_set_t = std::mem::zeroed();
        libc::CPU_ZERO(&mut cpuset);
        libc::CPU_SET(4, &mut cpuset);
        libc::CPU_SET(5, &mut cpuset);
        libc::CPU_SET(6, &mut cpuset);
        libc::CPU_SET(7, &mut cpuset);
        let ret = libc::sched_setaffinity(
            0,
            std::mem::size_of::<libc::cpu_set_t>(),
            &cpuset,
        );
        if ret != 0 {
            log::warn!(
                "[RT] pin_to_big_cores failed: {}",
                std::io::Error::last_os_error()
            );
        }
    }
}

/// No-op on non-embedded builds.
#[cfg(not(feature = "embedded-rt"))]
#[inline]
pub fn pin_to_big_cores() {}

/// Set the scheduling of the current thread. Returns false when not allowed.
#[cfg(target_os = "linux")]
fn set_fifo(priority: i32) -> bool {
    let param = libc::sched_param { sched_priority: priority };
    unsafe { libc::sched_setscheduler(0, libc::SCHED_FIFO, &param) == 0 }
}

/// Pin the current thread to a set of cores
#[cfg(feature = "embedded-rt")]
fn pin_to(cores: std::ops::RangeInclusive<usize>) {
    unsafe {
        let mut cpuset: libc::cpu_set_t = std::mem::zeroed();
        libc::CPU_ZERO(&mut cpuset);
        for core in cores.clone() {
            libc::CPU_SET(core, &mut cpuset);
        }
        if libc::sched_setaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &cpuset) != 0 {
            log::warn!("[RT] pinning to cores {cores:?} failed: {}", std::io::Error::last_os_error());
        }
    }
}

/// Number of threads for the audio callback, itself included.
///
/// Embedded: one per A55 core. `available_parallelism` would count only the
/// cores of the calling thread there, which is pinned to the UI core.
pub fn audio_threads() -> usize {
    if cfg!(feature = "embedded-rt") {
        4
    } else {
        std::thread::available_parallelism().map_or(1, |n| n.get())
    }
}

/// Set up a worker of the audio callback: real-time priority where the system
/// allows it. Embedded: cores 1-3 (A55), one worker per core.
pub fn setup_audio_worker(_index: usize) {
    #[cfg(feature = "embedded-rt")]
    pin_to(1 + _index % 3..=1 + _index % 3);

    // Below PipeWire (88), above everything else
    #[cfg(target_os = "linux")]
    if !set_fifo(70) {
        log::info!("[RT] no real-time priority for the audio workers");
    }

    // Touch the stack once, so that it causes no page faults later
    let stack = [0_u8; 256 * 1024];
    std::hint::black_box(&stack);
}

/// Set up the thread that prepares jumps. It has to be quick, but must never
/// hold up the audio. Embedded: real-time priority on the fast cores without
/// the UI's (5-7). Elsewhere it keeps the normal priority, because there the
/// audio callback itself may run without real-time priority.
pub fn setup_fill_thread() {
    #[cfg(feature = "embedded-rt")]
    {
        pin_to(5..=7);
        set_fifo(60);
    }
}

/// Set up a thread for a query that nobody waits for with the sound or a
/// finger on a control. Embedded: the fast cores without the UI's (5-7), where
/// the preparation of jumps goes first. Everywhere on Linux: low priority.
pub fn setup_query_thread() {
    #[cfg(feature = "embedded-rt")]
    pin_to(5..=7);
    #[cfg(target_os = "linux")]
    unsafe {
        libc::nice(10);
    }
}

/// Pin the audio callback to its own core (embedded: core 0, A55).
/// Call it from the callback itself. Only the first call does something.
///
/// The thread inherits the cores of the thread that starts the audio system,
/// which on the embedded build is pinned to the UI core.
pub fn pin_audio_callback() {
    #[cfg(feature = "embedded-rt")]
    {
        thread_local!(static DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
        DONE.with(|done| {
            if !done.replace(true) {
                pin_to(0..=0);
            }
        });
    }
}
