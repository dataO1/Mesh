//! Fills stretch heads in the background
//!
//! Filling a head takes too long for the audio callback. The callback hands a
//! spare head to this thread and gets it back when it is ready to play. For a
//! running deck the head is also moved on to a moment in the near future, so
//! that the swap is exact to the sample and the deck stays in time.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::{self, Thread};
use std::time::Duration;

use super::stretch_head::StretchHead;
use super::timeline::Timeline;
use crate::effect::MultibandHost;

/// Buffers of time kept for handing the head back
const SPARE_BUFFERS: u64 = 1;
const QUEUE: usize = 64;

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
}

/// Fills heads, either on its own thread or directly (tests)
pub struct HeadFiller {
    clock: Arc<AtomicU64>,
    worker: Option<Worker>,
}

struct Worker {
    tasks: rtrb::Producer<Task>,
    results: rtrb::Consumer<FilledHead>,
    thread: Thread,
}

impl HeadFiller {
    /// Filler with a background thread
    pub fn spawn() -> Self {
        let clock = Arc::new(AtomicU64::new(0));
        let (tasks, task_rx) = rtrb::RingBuffer::new(QUEUE);
        let (result_tx, results) = rtrb::RingBuffer::new(QUEUE);
        let worker_clock = Arc::clone(&clock);
        let worker = thread::Builder::new()
            .name("mesh-stretch-fill".into())
            .spawn(move || {
                crate::rt::setup_fill_thread();
                run(task_rx, result_tx, &worker_clock);
            })
            .map(|handle| Worker { tasks, results, thread: handle.thread().clone() })
            .map_err(|e| log::error!("Could not start the stretch fill thread: {e}"))
            .ok();
        Self { clock, worker }
    }

    /// Filler that does everything on the calling thread
    pub fn direct() -> Self {
        Self { clock: Arc::new(AtomicU64::new(0)), worker: None }
    }

    /// Tell the filler the clock at the start of the current buffer
    pub fn set_clock(&self, clock: u64) {
        self.clock.store(clock, Ordering::Release);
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

fn run(mut tasks: rtrb::Consumer<Task>, mut results: rtrb::Producer<FilledHead>, clock: &AtomicU64) {
    while !results.is_abandoned() {
        match tasks.pop() {
            Ok(Task::Fill(request)) => {
                let filled = fill(request, |head, (moment, ratio, transpose)| {
                    let buffer = moment.buffer.max(1) as u64;
                    let mut at = 0;
                    // The time runs on while we catch up
                    loop {
                        let passed = clock.load(Ordering::Acquire).saturating_sub(moment.clock);
                        let target = (passed / buffer + 1 + SPARE_BUFFERS) * buffer;
                        if target <= at {
                            break Some(moment.clock + at);
                        }
                        head.skip((target - at) as usize, ratio, transpose);
                        at = target;
                    }
                });
                let _ = results.push(filled);
            }
            Ok(Task::Discard(chain)) => drop(chain),
            Err(_) => thread::park_timeout(Duration::from_millis(100)),
        }
    }
}
