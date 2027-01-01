//! Mixer - Combines deck outputs with volume/filter/cue controls
//!
//! Features:
//! - Per-channel trim, 3-band EQ, filter, volume, cue
//! - Master volume and cue/master blend

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;

use super::audio_pool::AudioPool;
use super::channel_strip::{ChannelStrip, Glide, GAIN_MS};
use super::master_clipper::MasterClipper;
use super::master_limiter::MasterLimiter;
use crate::fx::{Clock, RackHost};
use crate::types::{StereoBuffer, StereoSample, NUM_DECKS, NUM_STEMS};

/// Lock-free peak level atomics exposed to the UI thread for metering.
///
/// Audio thread writes on every buffer; UI thread reads at ~60 fps.
/// Values are linear amplitudes (not dBFS) — the UI converts to dB.
pub struct LevelAtomics {
    /// Per-channel post-fader peak (f32 bits, linear 0.0..~2.0)
    pub channel_peaks: [AtomicU32; NUM_DECKS],
    /// Master bus peak after clipper/limiter (f32 bits, linear 0.0..~2.0)
    pub master_peak: AtomicU32,
}

impl LevelAtomics {
    pub fn new() -> Self {
        Self {
            channel_peaks: std::array::from_fn(|_| AtomicU32::new(0.0f32.to_bits())),
            master_peak: AtomicU32::new(0.0f32.to_bits()),
        }
    }

    pub fn channel_peak(&self, deck: usize) -> f32 {
        f32::from_bits(self.channel_peaks[deck].load(Ordering::Relaxed))
    }

    pub fn master_peak(&self) -> f32 {
        f32::from_bits(self.master_peak.load(Ordering::Relaxed))
    }
}

impl Default for LevelAtomics {
    fn default() -> Self { Self::new() }
}

/// Auto-cue weight: how strongly a deck is routed to the cue bus based on volume.
///
/// Logarithmic (exponential) decay over the full [0, 1] range:
/// - volume = 0.0 → weight 1.0 (fully in headphones)
/// - volume = 1.0 → weight 0.0 (silent in headphones)
///
/// Formula: (exp(-k·v) - exp(-k)) / (1 - exp(-k)), k=4.
/// Normalized so endpoints are exact. At v=0.3, weight ≈ 0.29 (vs. 1.0 in the old linear).
#[inline]
fn auto_cue_weight(volume: f32) -> f32 {
    const K: f32 = 4.0;
    const EXP_NEG_K: f32 = 0.018_315_64; // exp(-4.0)
    const NORM: f32 = 1.0 - EXP_NEG_K;   // 0.981_684_36
    ((-K * volume).exp() - EXP_NEG_K) / NORM
}

/// Effects for the sum of all decks
pub(crate) struct GlobalFx<'a> {
    pub master: &'a mut RackHost,
    /// The same chains for the headphones
    pub cue: &'a mut RackHost,
    pub beat: Clock,
    pub pool: &'a mut AudioPool,
}

/// Stems of all decks after the faders
struct StemMix {
    strips: [[ChannelStrip; NUM_STEMS]; NUM_DECKS],
    master: [StereoBuffer; NUM_STEMS],
    cue: [StereoBuffer; NUM_STEMS],
}

/// Main mixer combining all deck outputs
pub struct Mixer {
    /// Per-deck channel strips
    channels: [ChannelStrip; NUM_DECKS],
    /// For effects on the whole mix, which need the stems apart
    stem_mix: StemMix,
    /// Fader and cue send of every deck
    faders: [Glide; NUM_DECKS],
    cue_sends: [Glide; NUM_DECKS],
    /// Master volume (0.0 to 1.0)
    master_volume: Glide,
    /// Cue/master blend for headphones (0.0 = cue only, 1.0 = master only)
    cue_mix: Glide,
    /// Cue/headphone output volume (0.0 to 1.0)
    cue_volume: Glide,
    /// Auto-cue: route low-volume decks to headphone output automatically
    auto_cue: bool,
    /// Lock-free peak levels for UI metering
    level_atomics: Arc<LevelAtomics>,
    /// Master bus lookahead limiter (transparent, before clipper)
    limiter: MasterLimiter,
    /// Master bus safety clipper (clamp at 0 dBFS, after limiter)
    clipper: MasterClipper,
    /// Delays the cue bus by the limiter's latency, so that cue and master
    /// stay aligned in the headphones
    cue_delay: Vec<StereoSample>,
    cue_delay_pos: usize,
}

impl Mixer {
    /// Create a new mixer
    pub fn new() -> Self {
        let limiter = MasterLimiter::new();
        Self {
            channels: std::array::from_fn(|_| ChannelStrip::new()),
            stem_mix: StemMix {
                strips: std::array::from_fn(|_| std::array::from_fn(|_| ChannelStrip::new())),
                master: std::array::from_fn(|_| StereoBuffer::silence(super::MAX_BUFFER_SIZE)),
                cue: std::array::from_fn(|_| StereoBuffer::silence(super::MAX_BUFFER_SIZE)),
            },
            faders: std::array::from_fn(|_| Glide::new(1.0, GAIN_MS)),
            cue_sends: std::array::from_fn(|_| Glide::new(0.0, GAIN_MS)),
            master_volume: Glide::new(1.0, GAIN_MS),
            cue_mix: Glide::new(0.0, GAIN_MS),
            cue_volume: Glide::new(0.8, GAIN_MS),
            auto_cue: true,
            level_atomics: Arc::new(LevelAtomics::new()),
            cue_delay: vec![StereoSample::silence(); limiter.latency_samples()],
            cue_delay_pos: 0,
            limiter,
            clipper: MasterClipper::new(),
        }
    }

    /// Enable or disable auto-cue routing
    pub fn set_auto_cue(&mut self, enabled: bool) {
        self.auto_cue = enabled;
    }

    /// Get a clone of the level atomics Arc for the UI thread
    pub fn level_atomics(&self) -> Arc<LevelAtomics> {
        Arc::clone(&self.level_atomics)
    }

    /// Get a reference to a channel strip
    pub fn channel(&self, deck: usize) -> Option<&ChannelStrip> {
        self.channels.get(deck)
    }

    /// Get a mutable reference to a channel strip
    pub fn channel_mut(&mut self, deck: usize) -> Option<&mut ChannelStrip> {
        self.channels.get_mut(deck)
    }

    /// Set master volume (0.0 to 1.0)
    pub fn set_master_volume(&mut self, volume: f32) {
        self.master_volume.set(volume.clamp(0.0, 1.0));
    }

    /// Get master volume
    pub fn master_volume(&self) -> f32 {
        self.master_volume.target()
    }

    /// Set cue/master mix (0.0 = cue only, 1.0 = master only)
    pub fn set_cue_mix(&mut self, mix: f32) {
        self.cue_mix.set(mix.clamp(0.0, 1.0));
    }

    /// Get cue mix
    pub fn cue_mix(&self) -> f32 {
        self.cue_mix.target()
    }

    /// Flag for the UI's clip light: the limiter reduces by more than 1 dB
    pub fn clip_indicator(&self) -> Arc<AtomicBool> {
        self.limiter.indicator()
    }

    /// Set cue/headphone volume (0.0 to 1.0)
    pub fn set_cue_volume(&mut self, volume: f32) {
        self.cue_volume.set(volume.clamp(0.0, 1.0));
    }

    /// Get cue volume
    pub fn cue_volume(&self) -> f32 {
        self.cue_volume.target()
    }

    /// Process deck outputs and produce master + cue outputs
    ///
    /// deck_buffers: Array of processed deck outputs
    /// master_out: Output buffer for master mix
    /// cue_out: Output buffer for cue/headphone mix
    ///
    pub fn process(
        &mut self,
        deck_buffers: &mut [StereoBuffer; NUM_DECKS],
        master_out: &mut StereoBuffer,
        cue_out: &mut StereoBuffer,
    ) {
        master_out.fill_silence();
        cue_out.fill_silence();

        // Phase 1: channel strips (EQ, filters). A few biquads per deck cost
        // less than waking other threads for them.
        for (channel, buffer) in self.channels.iter_mut().zip(deck_buffers.iter_mut()) {
            channel.process(buffer);
        }

        // Phase 2: Sequential summing to master/cue buses + per-channel peak tracking
        // This is fast O(n) and must be sequential to avoid race conditions
        let mut channel_peaks = [0.0f32; NUM_DECKS];
        for (deck_idx, buffer) in deck_buffers.iter().enumerate() {
            self.aim_faders(deck_idx);
            let (fader, cue_send) = (&mut self.faders[deck_idx], &mut self.cue_sends[deck_idx]);

            let mut deck_peak: f32 = 0.0;
            for ((sample, master), cue) in buffer.iter().zip(master_out.iter_mut()).zip(cue_out.iter_mut()) {
                let out = *sample * fader.next();
                *master += out;
                *cue += *sample * cue_send.next();
                deck_peak = deck_peak.max(out.left.abs()).max(out.right.abs());
            }
            channel_peaks[deck_idx] = deck_peak;
        }
        self.finish(channel_peaks, master_out, cue_out);
    }

    /// The same with effects for the sum of all decks. Filters and faders come
    /// first, so the effects play on when a deck is faded out.
    pub(crate) fn process_stems(
        &mut self,
        decks: &mut [&mut [StereoBuffer; NUM_STEMS]; NUM_DECKS],
        fx: GlobalFx,
        master_out: &mut StereoBuffer,
        cue_out: &mut StereoBuffer,
    ) {
        let frames = master_out.len();
        let mut jobs = decks.iter_mut().zip(self.stem_mix.strips.iter_mut()).zip(&self.channels);
        let mut jobs: [_; NUM_DECKS] = std::array::from_fn(|_| jobs.next().expect("four decks"));
        fx.pool.for_each(&mut jobs, |((stems, strips), channel)| {
            for (stem, strip) in stems.iter_mut().zip(strips.iter_mut()) {
                strip.follow(channel);
                strip.process(stem);
            }
        });

        for buffer in self.stem_mix.master.iter_mut().chain(&mut self.stem_mix.cue) {
            buffer.set_len_from_capacity(frames);
            buffer.fill_silence();
        }
        let mut channel_peaks = [0.0f32; NUM_DECKS];
        for (deck, stems) in decks.iter().enumerate() {
            self.aim_faders(deck);
            let (fader, cue_send) = (&mut self.faders[deck], &mut self.cue_sends[deck]);
            for i in 0..frames {
                let (fader, cue_send) = (fader.next(), cue_send.next());
                let mut sum = StereoSample::silence();
                for (s, stem) in stems.iter().enumerate() {
                    let out = stem[i] * fader;
                    sum += out;
                    self.stem_mix.master[s].as_mut_slice()[i] += out;
                    self.stem_mix.cue[s].as_mut_slice()[i] += stem[i] * cue_send;
                }
                channel_peaks[deck] = channel_peaks[deck].max(sum.peak());
            }
        }

        let beat = fx.beat;
        let mut jobs = [(fx.master, &mut self.stem_mix.master), (fx.cue, &mut self.stem_mix.cue)];
        fx.pool.for_each(&mut jobs, |(host, stems)| host.process(stems, &beat));

        for (out, stems) in [(&mut *master_out, &self.stem_mix.master), (&mut *cue_out, &self.stem_mix.cue)] {
            out.fill_silence();
            stems.iter().for_each(|stem| out.add_buffer(stem));
        }
        self.finish(channel_peaks, master_out, cue_out);
    }

    /// Set targets for the fader and the cue send of a deck
    fn aim_faders(&mut self, deck: usize) {
        // Cue bus: the auto-cue fades a deck into the headphones while its
        // fader is down, the CUE button sends it completely
        let channel = &self.channels[deck];
        let auto = if self.auto_cue { auto_cue_weight(channel.volume) } else { 0.0 };
        self.cue_sends[deck].set(if channel.cue_enabled { 1.0 } else { auto });
        self.faders[deck].set(channel.volume);
    }

    /// Master volume, limiter, meters and headphone mix
    fn finish(&mut self, channel_peaks: [f32; NUM_DECKS], master_out: &mut StereoBuffer, cue_out: &mut StereoBuffer) {
        // Publish per-channel peaks to UI thread (lock-free)
        for i in 0..NUM_DECKS {
            self.level_atomics.channel_peaks[i].store(channel_peaks[i].to_bits(), Ordering::Relaxed);
        }

        // Apply master volume
        for sample in master_out.iter_mut() {
            *sample = sample.scale(self.master_volume.next());
        }

        // Limiter first: transparent gain reduction, output stays below its ceiling
        self.limiter.process(master_out);

        // Safety clipper last: never acts unless something went wrong before it
        self.clipper.process(master_out);

        // Publish master peak after all processing
        let master_peak = master_out.as_slice().iter()
            .fold(0.0f32, |acc, s| acc.max(s.left.abs()).max(s.right.abs()));
        self.level_atomics.master_peak.store(master_peak.to_bits(), Ordering::Relaxed);

        // Mix cue/master for headphones (cue_out becomes the headphone output)
        for i in 0..master_out.len() {
            let master = master_out[i];
            let cue = std::mem::replace(&mut self.cue_delay[self.cue_delay_pos], cue_out[i]);
            self.cue_delay_pos = (self.cue_delay_pos + 1) % self.cue_delay.len();

            // Crossfade between cue and master, then apply cue volume
            let (mix, volume) = (self.cue_mix.next(), self.cue_volume.next());
            cue_out.as_mut_slice()[i] = (cue * (1.0 - mix) + master * mix) * volume;
        }
    }

    /// Reset all channel strip filter states
    pub fn reset(&mut self) {
        for channel in &mut self.channels {
            channel.reset();
        }
    }
}

impl Default for Mixer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_channel_strip_defaults() {
        let strip = ChannelStrip::new();
        assert_eq!(strip.trim, 1.0);
        assert_eq!(strip.filter, 0.0);
        assert_eq!(strip.volume, 1.0);
        assert!(!strip.cue_enabled);
    }

    #[test]
    fn test_trim_db_conversion() {
        let mut strip = ChannelStrip::new();

        strip.set_trim_db(0.0);
        assert!((strip.trim - 1.0).abs() < 0.001);

        strip.set_trim_db(6.0);
        assert!((strip.trim - 2.0).abs() < 0.01);

        strip.set_trim_db(-6.0);
        assert!((strip.trim - 0.5).abs() < 0.01);
    }

    #[test]
    fn test_mixer_creation() {
        let mixer = Mixer::new();
        assert_eq!(mixer.master_volume(), 1.0);
        assert_eq!(mixer.cue_mix(), 0.0);
        assert_eq!(mixer.cue_volume(), 0.8);
    }

    #[test]
    fn cue_and_master_stay_aligned_and_master_is_limited() {
        let mut mixer = Mixer::new();
        mixer.set_cue_mix(0.5);
        mixer.set_cue_volume(1.0);
        mixer.channel_mut(0).unwrap().cue_enabled = true;
        let (mut headphones, mut master) = (Vec::new(), Vec::new());
        for block in 0..8 {
            let mut decks: [StereoBuffer; NUM_DECKS] = std::array::from_fn(|_| StereoBuffer::silence(256));
            // After the controls have reached their places
            if block == 4 {
                decks[0].as_mut_slice()[10] = StereoSample::new(0.5, 0.5);
            }
            if block == 6 {
                decks[1].as_mut_slice().fill(StereoSample::new(3.0, 3.0));
            }
            let (mut m, mut c) = (StereoBuffer::silence(256), StereoBuffer::silence(256));
            mixer.process(&mut decks, &mut m, &mut c);
            headphones.extend(c.iter().map(|s| s.left));
            master.extend(m.iter().map(|s| s.left));
        }
        let first = |v: &[f32]| v.iter().position(|s| s.abs() > 0.2).unwrap();
        // Both halves of the headphone mix arrive in the same sample
        assert_eq!(first(&headphones), first(&master));
        assert!((headphones[first(&headphones)] - 0.5).abs() < 0.05);
        assert!(master.iter().all(|s| s.abs() <= 0.8913), "above -1 dBFS");
    }

    #[test]
    fn test_dj_filter_bypass_at_center() {
        let mut strip = ChannelStrip::new();
        strip.filter = 0.0; // center = dead zone

        let mut buffer = StereoBuffer::silence(64);
        for i in 0..buffer.len() {
            buffer.as_mut_slice()[i] = StereoSample::new(1.0, 1.0);
        }

        strip.process(&mut buffer);

        // With flat EQ and centered filter, output ≈ input
        assert!(
            (buffer[63].left - 1.0).abs() < 0.01,
            "Center filter should pass through: {}",
            buffer[63].left
        );
    }

    #[test]
    fn test_dj_filter_lowpass_attenuates_nyquist() {
        let mut strip = ChannelStrip::new();
        strip.filter = -1.0; // full LP

        // Nyquist signal (alternating +1/-1)
        let mut buffer = StereoBuffer::silence(256);
        for i in 0..buffer.len() {
            let val = if i % 2 == 0 { 1.0 } else { -1.0 };
            buffer.as_mut_slice()[i] = StereoSample::new(val, val);
        }

        strip.process(&mut buffer);

        let avg: f32 = buffer.iter().skip(128).map(|s| s.left.abs()).sum::<f32>() / 128.0;
        assert!(
            avg < 0.1,
            "Full LP should strongly attenuate Nyquist, avg={}",
            avg
        );
    }

    #[test]
    fn test_dj_filter_highpass_passes_nyquist() {
        let mut strip = ChannelStrip::new();
        strip.filter = 1.0; // full HP

        // Nyquist signal
        let mut buffer = StereoBuffer::silence(256);
        for i in 0..buffer.len() {
            let val = if i % 2 == 0 { 1.0 } else { -1.0 };
            buffer.as_mut_slice()[i] = StereoSample::new(val, val);
        }

        strip.process(&mut buffer);

        let avg: f32 = buffer.iter().skip(128).map(|s| s.left.abs()).sum::<f32>() / 128.0;
        assert!(
            avg > 0.3,
            "Full HP should pass high frequencies, avg={}",
            avg
        );
    }

    #[test]
    fn test_dj_filter_highpass_rejects_dc() {
        let mut strip = ChannelStrip::new();
        strip.filter = 1.0; // full HP

        // DC signal
        let mut buffer = StereoBuffer::silence(2048);
        for i in 0..buffer.len() {
            buffer.as_mut_slice()[i] = StereoSample::new(1.0, 1.0);
        }

        strip.process(&mut buffer);

        // After settling, DC should be almost completely removed
        let tail_avg: f32 =
            buffer.iter().skip(1024).map(|s| s.left.abs()).sum::<f32>() / 1024.0;
        assert!(
            tail_avg < 0.05,
            "Full HP should reject DC, avg={}",
            tail_avg
        );
    }

    #[test]
    fn a_fast_fader_does_not_click() {
        let mut mixer = Mixer::new();
        let (mut stages, mut peak, mut last) = ([0.0_f32; 4], 0.0_f32, 1.0);
        for block in 0..120 {
            // Cut and back
            mixer.channel_mut(0).unwrap().volume = if block % 40 < 20 { 1.0 } else { 0.0 };
            let mut decks: [StereoBuffer; NUM_DECKS] = std::array::from_fn(|_| StereoBuffer::silence(256));
            for (i, s) in decks[0].iter_mut().enumerate() {
                let v = 0.5 * ((block * 256 + i) as f32 * 55.0 * std::f32::consts::TAU / 48_000.0).sin();
                *s = StereoSample::new(v, v);
            }
            let (mut m, mut c) = (StereoBuffer::silence(256), StereoBuffer::silence(256));
            mixer.process(&mut decks, &mut m, &mut c);
            for s in m.iter() {
                let mut v = s.left;
                for stage in &mut stages {
                    *stage += 0.23 * (v - *stage);
                    v -= *stage;
                }
                if block > 10 {
                    peak = peak.max(v.abs());
                }
            }
            last = m[255].left;
        }
        assert_eq!(last, 0.0, "a closed fader is silent");
        let db = 20.0 * peak.log10();
        println!("fast fader: {db:.0} dBFS");
        assert!(db < -50.0, "click of {db:.0} dBFS");
    }
}
