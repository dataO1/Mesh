//! Fills stretch heads in the background
//!
//! Filling a head takes too long for the audio callback. The callback hands a
//! spare head to this thread and gets it back when it is ready to play. For a
//! running deck the head is also moved on to a moment in the near future, so
//! that the swap is exact to the sample and the deck stays in time.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

use super::callback_report::SlowCallback;
use super::stretch_head::StretchHead;
use super::timeline::Timeline;
use crate::effect::MultibandHost;
use crate::types::PlayState;

/// Buffers of time kept for handing the head back
const SPARE_BUFFERS: u64 = 1;
const QUEUE: usize = 64;
/// How often new longest times are logged
const REPORT_EVERY: Duration = Duration::from_secs(10);
/// Shortest time between two log lines about slow callbacks
const SLOW_REPORT_EVERY: Duration = Duration::from_millis(200);

/// A deck started, stopped or went to preview, whatever the reason
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayStateChange {
    pub deck: usize,
    pub state: PlayState,
}

pub type PlayStateSender = tokio::sync::mpsc::UnboundedSender<PlayStateChange>;
pub type PlayStateReceiver = tokio::sync::mpsc::UnboundedReceiver<PlayStateChange>;

/// When a running deck is at the requested position
#[derive(Clone, Copy)]
pub struct Moment {
    /// Engine clock (output frames since start)
    pub clock: u64,
    /// Current buffer size
    pub buffer: usize,
}

/// A head to be filled
pub struct FillRequest {
    pub deck: usize,
    /// Identifies the state of the deck this belongs to
    pub epoch: u64,
    pub head: Box<StretchHead>,
    pub timeline: Timeline,
    pub position: usize,
    pub ratio: f64,
    pub transpose: f32,
    /// Set when the deck keeps running meanwhile. None: start exactly at
    /// `position`, whenever that is.
    pub moment: Option<Moment>,
}

/// A head that is ready to play
pub struct FilledHead {
    pub deck: usize,
    pub epoch: u64,
    pub head: Box<StretchHead>,
    /// Engine clock at which it has to start. None: any time.
    pub start: Option<u64>,
}

enum Task {
    Fill(FillRequest),
    /// Free an effect chain outside of the audio thread
    Discard(#[allow(dead_code)] Box<MultibandHost>),
    /// Tell the UI. Waking it is not for the audio thread.
    PlayState(PlayStateChange),
    /// Log it
    Slow(SlowCallback),
}

/// State shared with the thread
#[derive(Default)]
struct Shared {
    clock: AtomicU64,
    /// Longest audio callback so far in ns
    longest_callback: AtomicU64,
}

/// Fills heads, either on its own thread or directly (tests)
pub struct HeadFiller {
    shared: Arc<Shared>,
    worker: Option<Worker>,
    play_states: PlayStateSender,
}

struct Worker {
    tasks: rtrb::Producer<Task>,
    results: rtrb::Consumer<FilledHead>,
    thread: Thread,
}

impl HeadFiller {
    /// Filler with a background thread
    pub fn spawn(play_states: PlayStateSender) -> Self {
        let shared = Arc::<Shared>::default();
        let (tasks, task_rx) = rtrb::RingBuffer::new(QUEUE);
        let (result_tx, results) = rtrb::RingBuffer::new(QUEUE);
        let worker_shared = Arc::clone(&shared);
        let worker_play_states = play_states.clone();
        let worker = thread::Builder::new()
            .name("mesh-stretch-fill".into())
            .spawn(move || {
                crate::rt::setup_fill_thread();
                run(task_rx, result_tx, &worker_shared, &worker_play_states);
            })
            .map(|handle| Worker { tasks, results, thread: handle.thread().clone() })
            .map_err(|e| log::error!("Could not start the stretch fill thread: {e}"))
            .ok();
        Self { shared, worker, play_states }
    }

    /// Filler that does everything on the calling thread
    pub fn direct(play_states: PlayStateSender) -> Self {
        Self { shared: Arc::default(), worker: None, play_states }
    }

    /// Tell the filler the clock at the start of the current buffer
    pub fn set_clock(&self, clock: u64) {
        self.shared.clock.store(clock, Ordering::Release);
    }

    /// Note how long the audio callback took. The thread logs new maxima.
    pub fn note_callback(&self, took: Duration) {
        self.shared.longest_callback.fetch_max(took.as_nanos() as u64, Ordering::Relaxed);
    }

    /// Tell the UI about a play state. Returns false when it has to be tried again.
    pub fn tell_play_state(&mut self, change: PlayStateChange) -> bool {
        match &mut self.worker {
            Some(worker) => {
                let told = worker.tasks.push(Task::PlayState(change)).is_ok();
                worker.thread.unpark();
                told
            }
            None => {
                let _ = self.play_states.send(change);
                true
            }
        }
    }

    /// Have a slow callback logged
    pub fn report_slow(&mut self, slow: SlowCallback) {
        if let Some(worker) = &mut self.worker {
            // The rest of the queue is for what matters more
            if worker.tasks.slots() > QUEUE / 2 {
                let _ = worker.tasks.push(Task::Slow(slow));
                worker.thread.unpark();
            }
        }
    }

    /// Have a head filled. Without a thread the result comes back directly.
    pub fn submit(&mut self, request: FillRequest) -> Option<FilledHead> {
        match &mut self.worker {
            // The queue is larger than the number of heads, so it is never full
            Some(worker) => {
                let _ = worker.tasks.push(Task::Fill(request));
                worker.thread.unpark();
                None
            }
            None => {
                let start = request.moment.map(|m| m.clock);
                Some(fill(request, |_, _| start))
            }
        }
    }

    /// Free an effect chain on the background thread
    pub fn discard(&mut self, chain: Box<MultibandHost>) {
        if let Some(worker) = &mut self.worker {
            let _ = worker.tasks.push(Task::Discard(chain));
            worker.thread.unpark();
        }
    }

    /// Next finished head
    pub fn poll(&mut self) -> Option<FilledHead> {
        self.worker.as_mut()?.results.pop().ok()
    }
}

/// Fill a head. `catch_up` moves it on and returns the clock it starts at.
fn fill(
    mut request: FillRequest,
    catch_up: impl FnOnce(&mut StretchHead, (Moment, f64, f32)) -> Option<u64>,
) -> FilledHead {
    let FillRequest { deck, epoch, ratio, transpose, .. } = request;
    request.head.prime(request.timeline, request.position, ratio, transpose);
    let start = request.moment.and_then(|m| catch_up(&mut request.head, (m, ratio, transpose)));
    FilledHead { deck, epoch, head: request.head, start }
}

fn run(
    mut tasks: rtrb::Consumer<Task>,
    mut results: rtrb::Producer<FilledHead>,
    shared: &Shared,
    play_states: &PlayStateSender,
) {
    let mut last_slow: Option<Instant> = None;
    let mut unreported = 0;
    let mut longest_fill = Duration::ZERO;
    let mut reported = (Duration::ZERO, Duration::ZERO);
    let mut last_report = Instant::now();
    while !results.is_abandoned() {
        match tasks.pop() {
            Ok(Task::Fill(request)) => {
                let begin = Instant::now();
                let filled = fill(request, |head, (moment, ratio, transpose)| {
                    let buffer = moment.buffer.max(1) as u64;
                    let mut at = 0;
                    // The time runs on while we catch up
                    loop {
                        let passed = shared.clock.load(Ordering::Acquire).saturating_sub(moment.clock);
                        let target = (passed / buffer + 1 + SPARE_BUFFERS) * buffer;
                        if target <= at {
                            break Some(moment.clock + at);
                        }
                        head.skip((target - at) as usize, ratio, transpose);
                        at = target;
                    }
                });
                let _ = results.push(filled);
                longest_fill = longest_fill.max(begin.elapsed());
            }
            Ok(Task::Discard(chain)) => drop(chain),
            Ok(Task::PlayState(change)) => {
                let _ = play_states.send(change);
            }
            Ok(Task::Slow(_)) if last_slow.is_some_and(|t| t.elapsed() < SLOW_REPORT_EVERY) => unreported += 1,
            Ok(Task::Slow(slow)) => {
                last_slow = Some(Instant::now());
                log::info!("[AUDIO] {slow} | not logged since the last one: {}", std::mem::take(&mut unreported));
            }
            Err(_) => {
                if last_report.elapsed() >= REPORT_EVERY {
                    last_report = Instant::now();
                    let callback = Duration::from_nanos(shared.longest_callback.load(Ordering::Relaxed));
                    if (callback, longest_fill) != reported {
                        reported = (callback, longest_fill);
                        log::info!("[AUDIO] longest callback so far {callback:.2?}, longest jump preparation {longest_fill:.2?}");
                    }
                }
                thread::park_timeout(Duration::from_millis(100));
            }
        }
    }
}
