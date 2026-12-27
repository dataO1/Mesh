//! Worker threads for the audio callback
//!
//! A fixed set of threads that only the audio callback uses. The callback
//! works along and then waits for the rest, so nothing else can get in between
//! and no thread sleeps while there is work left. No allocation after start.

use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::{self, Thread};

/// Rounds a worker waits actively before it sleeps. Covers the short gap
/// between two steps of the same callback.
const SPINS: u32 = 2_000;

#[derive(Clone, Copy)]
struct Job {
    data: *const (),
    call: unsafe fn(*const (), usize),
}

struct Shared {
    job: UnsafeCell<Job>,
    /// Number of tasks (upper 32 bits) and the next free one (lower 32 bits).
    /// In one value, so that a late worker can never mix up two runs.
    tasks: AtomicU64,
    finished: AtomicUsize,
    quit: AtomicBool,
}

// Safety: `job` is only written while no task is open, and only read by
// threads that hold a task (see `AudioPool::run`).
unsafe impl Sync for Shared {}
unsafe impl Send for Shared {}

impl Shared {
    /// Take one task and run it. False when none is left.
    fn work(&self) -> bool {
        let state = self.tasks.load(Ordering::Relaxed);
        if state as u32 >= (state >> 32) as u32 {
            return false;
        }
        let state = self.tasks.fetch_add(1, Ordering::Acquire);
        let (index, count) = (state as u32, (state >> 32) as u32);
        if index >= count {
            return false;
        }
        /// Counts the task as finished even if it panics, so nobody waits forever
        struct Finish<'a>(&'a AtomicUsize);
        impl Drop for Finish<'_> {
            fn drop(&mut self) {
                self.0.fetch_add(1, Ordering::Release);
            }
        }
        let _finish = Finish(&self.finished);
        // Safety: we hold an unfinished task, so `run` has not returned and
        // `job` and everything it points to are alive.
        unsafe {
            let job = *self.job.get();
            (job.call)(job.data, index as usize);
        }
        true
    }
}

/// Fixed worker threads for the audio callback
pub struct AudioPool {
    shared: Arc<Shared>,
    workers: Vec<Thread>,
}

impl AudioPool {
    /// Pool for `parallelism` tasks at once, the calling thread included
    pub fn new(parallelism: usize) -> Self {
        unsafe fn nothing(_: *const (), _: usize) {}
        let shared = Arc::new(Shared {
            job: UnsafeCell::new(Job { data: std::ptr::null(), call: nothing }),
            tasks: AtomicU64::new(0),
            finished: AtomicUsize::new(0),
            quit: AtomicBool::new(false),
        });
        let workers = (0..parallelism.saturating_sub(1))
            .filter_map(|index| {
                let shared = Arc::clone(&shared);
                thread::Builder::new()
                    .name(format!("mesh-audio-{index}"))
                    .spawn(move || {
                        crate::rt::setup_audio_worker(index);
                        worker(&shared);
                    })
                    .map(|handle| handle.thread().clone())
                    .map_err(|e| log::warn!("Could not start audio worker {index}: {e}"))
                    .ok()
            })
            .collect();
        Self { shared, workers }
    }

    /// Run `f` for every item, on all threads. Returns when all are done.
    pub fn for_each<T: Send>(&mut self, items: &mut [T], f: impl Fn(&mut T) + Sync) {
        struct Context<T, F> {
            items: *mut T,
            f: F,
        }
        unsafe fn call<T, F: Fn(&mut T) + Sync>(data: *const (), index: usize) {
            // Safety: every index is handed out once, so the references never overlap
            unsafe {
                let context = &*(data as *const Context<T, F>);
                (context.f)(&mut *context.items.add(index));
            }
        }
        fn job<T, F: Fn(&mut T) + Sync>(context: &Context<T, F>) -> Job {
            Job { data: context as *const Context<T, F> as *const (), call: call::<T, F> }
        }
        let context = Context { items: items.as_mut_ptr(), f };
        self.run(job(&context), items.len());
    }

    fn run(&mut self, job: Job, count: usize) {
        if count == 0 {
            return;
        }
        // Safety: the last run is complete (`finished == count` below), so no
        // thread holds a task and none reads `job`.
        unsafe { *self.shared.job.get() = job };
        self.shared.finished.store(0, Ordering::Relaxed);
        self.shared.tasks.store((count as u64) << 32, Ordering::Release);
        for worker in self.workers.iter().take(count - 1) {
            worker.unpark();
        }
        while self.shared.work() {}
        let mut spins = 0_u32;
        while self.shared.finished.load(Ordering::Acquire) < count {
            spins += 1;
            if spins < 50_000 {
                std::hint::spin_loop();
            } else {
                thread::yield_now();
            }
        }
    }
}

impl Drop for AudioPool {
    fn drop(&mut self) {
        self.shared.quit.store(true, Ordering::Relaxed);
        for worker in &self.workers {
            worker.unpark();
        }
    }
}

fn worker(shared: &Shared) {
    let mut idle = 0;
    while !shared.quit.load(Ordering::Relaxed) {
        if shared.work() {
            idle = 0;
        } else if idle < SPINS {
            idle += 1;
            std::hint::spin_loop();
        } else {
            thread::park();
            idle = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_every_item_exactly_once() {
        let mut pool = AudioPool::new(4);
        let mut items = [0_u32; 16];
        for round in 1..=20_000 {
            // Different sizes back to back
            pool.for_each(&mut items[..4], |x| *x += 1);
            pool.for_each(&mut items, |x| *x += 1);
            assert!(items[..4].iter().all(|&x| x == round * 2), "round {round}: {items:?}");
            assert!(items[4..].iter().all(|&x| x == round), "round {round}: {items:?}");
        }
    }

    #[test]
    fn works_without_worker_threads() {
        let mut items = [1, 2, 3];
        AudioPool::new(1).for_each(&mut items, |x| *x *= 2);
        assert_eq!(items, [2, 4, 6]);
    }
}
