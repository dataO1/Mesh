//! Playback of one deck: which head sounds, and how changes are swapped in
//!
//! While a deck plays, one [`StretchHead`] sounds. When something changes that
//! it could not read ahead (jump, loop switched, slicer pattern, linked stem),
//! a spare head is filled in the background. Until it is ready, the old one
//! keeps sounding. Then the deck crossfades: 1 ms in, so that a kick keeps its
//! attack, and 5 ms out.
//!
//! The deck's position runs on during the wait, so it stays in time. Only a
//! start from standstill without a deck to follow waits for its head, so that
//! no sample of a cue is lost.

use super::head_filler::{FillRequest, FilledHead, HeadFiller, Moment};
use super::stretch_head::StretchHead;
use super::timeline::{advance_in_loop, Timeline};
use crate::types::{StereoBuffer, NUM_STEMS};

const FADE_IN: usize = 48;
const FADE_OUT: usize = 240;
/// A start from standstill begins this much before the position (1 ms of the
/// track). The fade-in is over when the cue's attack comes.
const LEAD_IN: usize = FADE_IN;
/// One sounding, one fading, two being filled
const HEADS: usize = 4;
/// Allowed difference between deck and head after a swap (1 ms). It is off by
/// a little when the tempo moved during the filling.
const MAX_DRIFT: usize = 48;
/// A head that is later than this is filled again instead of moved on
const MAX_LATE: u64 = 2048;

/// Tempo and pitch of a deck
#[derive(Debug, Clone, Copy)]
pub struct Speed {
    pub ratio: f64,
    pub transpose: f32,
}

/// Result of rendering a buffer
#[derive(Debug, Clone, Copy)]
pub struct Progress {
    /// Position at the start of the next buffer
    pub position: usize,
    /// Track samples played, not counting jumps of a loop
    pub advanced: usize,
}

/// See the module documentation
pub struct Playback {
    deck: usize,
    active: Option<Box<StretchHead>>,
    /// Content version the active head was filled with
    active_version: u64,
    /// The active head does not play what the deck wants. It only sounds until
    /// its replacement is ready.
    stale: bool,
    sounding: bool,
    faded_in: usize,
    fading: Option<Box<StretchHead>>,
    faded_out: usize,
    incoming: Option<FilledHead>,
    /// Epoch of the last request that is still being filled
    pending: Option<u64>,
    spares: Vec<Box<StretchHead>>,
    /// Counts every change that a head may not know about
    epoch: u64,
    /// Counts the changes that the position does not show (slicer, stems)
    version: u64,
    /// Start from standstill: wait for the head instead of running on
    wait_for_head: bool,
    fraction: f64,
}

impl Playback {
    pub fn new(deck: usize) -> Self {
        Self {
            deck,
            active: None,
            active_version: 0,
            stale: false,
            sounding: false,
            faded_in: 0,
            fading: None,
            faded_out: 0,
            incoming: None,
            pending: None,
            spares: (0..HEADS).map(|_| Box::new(StretchHead::new())).collect(),
            epoch: 0,
            version: 0,
            wait_for_head: true,
            fraction: 0.0,
        }
    }

    /// The position or the loop changed
    pub fn moved(&mut self) {
        self.epoch += 1;
    }

    /// The audio at the same position changed
    pub fn content_changed(&mut self) {
        self.epoch += 1;
        self.version += 1;
    }

    /// The deck starts from standstill. It waits for its head by default.
    pub fn starting(&mut self) {
        self.wait_for_head = true;
    }

    /// The deck starts in time with another deck: run on while the head is filled
    pub fn keep_time(&mut self) {
        self.wait_for_head = false;
    }

    /// Whether audio of the track is playing
    pub fn is_sounding(&self) -> bool {
        self.sounding
    }

    fn recycle(&mut self, mut head: Box<StretchHead>) {
        head.release();
        self.spares.push(head);
    }

    /// Fade out what sounds now
    pub fn stop(&mut self) {
        if !self.sounding {
            return;
        }
        self.sounding = false;
        if let Some(head) = self.active.take() {
            self.start_fade_out(head);
        }
    }

    fn start_fade_out(&mut self, head: Box<StretchHead>) {
        self.faded_out = 0;
        if let Some(previous) = self.fading.replace(head) {
            self.recycle(previous);
        }
    }

    /// Forget the track. What sounds now fades out.
    pub fn clear(&mut self) {
        self.stop();
        self.epoch += 1;
        if let Some(head) = self.active.take() {
            self.recycle(head);
        }
    }

    /// Take a head back from the filler
    pub fn receive(&mut self, filled: FilledHead) {
        if self.pending == Some(filled.epoch) {
            self.pending = None;
        }
        if filled.epoch != self.epoch {
            self.recycle(filled.head);
        } else if let Some(previous) = self.incoming.replace(filled) {
            self.recycle(previous.head);
        }
    }

    /// Before each buffer: swap in a finished head and request one if needed.
    ///
    /// `position` is what the deck wants to be heard at the start of this
    /// buffer. Returns the position that applies.
    pub fn prepare(
        &mut self,
        timeline: &Timeline,
        mut position: usize,
        speed: Speed,
        running: bool,
        now: Moment,
        filler: &mut HeadFiller,
    ) -> usize {
        if !running {
            self.stop();
        }
        // Twice: a filler without a thread answers directly
        for _ in 0..2 {
            let waits = !running || (self.wait_for_head && !self.sounding);
            if self.swap_in(timeline, position, speed, waits, now) && !waits {
                // Exact to the head: rounding or a tempo change can move it a little
                position = self.active.as_ref().map_or(position, |head| head.position());
            }
            let start = if waits { position.saturating_sub(LEAD_IN) } else { position };

            let fits = self.active_version == self.version
                && self.active.as_ref().is_some_and(|head| head.matches(timeline, start));
            if fits {
                self.stale = false;
                if let Some(head) = &mut self.active {
                    head.set_timeline(timeline.clone());
                    if running {
                        position = head.position();
                    }
                }
                break;
            }
            self.stale = true;
            if self.incoming.is_some() || self.pending == Some(self.epoch) {
                break;
            }
            let Some(head) = self.spares.pop() else { break };
            self.pending = Some(self.epoch);
            let answer = filler.submit(FillRequest {
                deck: self.deck,
                epoch: self.epoch,
                head,
                timeline: timeline.clone(),
                position: start,
                ratio: speed.ratio,
                transpose: speed.transpose,
                moment: (!waits).then_some(now),
            });
            let Some(filled) = answer else { break };
            self.receive(filled);
        }
        position
    }

    /// Use a finished head if it fits. `position` is where the deck is now,
    /// `waits` is set when it stands still until the head is there.
    /// Returns whether a new head is in place.
    fn swap_in(&mut self, timeline: &Timeline, position: usize, speed: Speed, waits: bool, now: Moment) -> bool {
        let Some(mut filled) = self.incoming.take() else { return false };
        if filled.epoch != self.epoch {
            self.recycle(filled.head);
            return false;
        }
        if let Some(start) = filled.start {
            if now.clock < start && !waits {
                self.incoming = Some(filled);
                return false;
            }
            let late = now.clock.saturating_sub(start);
            if late > MAX_LATE {
                self.recycle(filled.head);
                return false;
            }
            filled.head.skip(late as usize, speed.ratio, speed.transpose);
        }
        if !waits {
            // The deck ran on during the filling, so both have to agree
            let mut drift = filled.head.position().abs_diff(timeline.advance(position, 0));
            if let Some((start, end)) = timeline.looping {
                drift = drift.min(end.saturating_sub(start).abs_diff(drift));
            }
            if drift > MAX_DRIFT {
                self.recycle(filled.head);
                return false;
            }
        }

        let previous = self.active.replace(filled.head);
        self.active_version = self.version;
        self.fraction = 0.0;
        if let Some(previous) = previous {
            if self.sounding {
                self.start_fade_out(previous);
                self.faded_in = 0;
            } else {
                self.recycle(previous);
            }
        }
        true
    }

    /// Render a buffer and add it to `out`
    pub fn render(
        &mut self,
        out: &mut [StereoBuffer; NUM_STEMS],
        frames: usize,
        looping: Option<(usize, usize)>,
        position: usize,
        speed: Speed,
        running: bool,
    ) -> Progress {
        let mut progress = Progress { position, advanced: 0 };
        let Speed { ratio, transpose } = speed;

        if running {
            match &mut self.active {
                Some(head) if !self.stale => {
                    if !self.sounding {
                        self.sounding = true;
                        self.faded_in = 0;
                    }
                    self.wait_for_head = false;
                    let before = head.heard();
                    let done = self.faded_in;
                    if done < FADE_IN {
                        head.render_into(out, frames, ratio, transpose, |n| rise(done + n, FADE_IN));
                        self.faded_in += frames;
                    } else {
                        head.render_into(out, frames, ratio, transpose, |_| 1.0);
                    }
                    progress.position = head.position();
                    progress.advanced = (head.heard() - before) as usize;
                }
                old => {
                    // The old audio goes on until the new head is ready
                    if let (Some(head), true) = (old, self.sounding) {
                        head.render_into(out, frames, ratio, transpose, |_| 1.0);
                    }
                    if self.sounding || !self.wait_for_head {
                        self.fraction += frames as f64 * ratio;
                        progress.advanced = self.fraction as usize;
                        self.fraction -= progress.advanced as f64;
                        progress.position = advance_in_loop(looping, position, progress.advanced);
                    }
                }
            }
        }

        if let Some(mut head) = self.fading.take() {
            let done = self.faded_out;
            let frames = frames.min(FADE_OUT - done);
            head.render_into(out, frames, ratio, transpose, |n| 1.0 - rise(done + n, FADE_OUT));
            self.faded_out += frames;
            if self.faded_out < FADE_OUT {
                self.fading = Some(head);
            } else {
                self.recycle(head);
            }
        }
        progress
    }

    /// Whether anything of the track can still be heard
    pub fn is_audible(&self) -> bool {
        self.sounding || self.fading.is_some()
    }
}

/// Raised-cosine fade from 0 to 1
#[inline]
pub fn rise(n: usize, len: usize) -> f32 {
    if n >= len {
        1.0
    } else {
        0.5 - 0.5 * (std::f32::consts::PI * (n as f32 + 0.5) / len as f32).cos()
    }
}
