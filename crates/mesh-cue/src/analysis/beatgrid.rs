//! Beat grid generation
//!
//! Converts detected beat positions into a fixed-interval beat grid
//! suitable for DJ software synchronization.
//!
//! ## Phase Anchor Algorithm
//!
//! The phase anchor determines where the grid starts (the "downbeat offset").
//! We use a two-stage approach:
//!
//! ### Stage 1: Energy-gated circular median (from detected beats)
//! 1. **Energy gate**: Filter out beats in low-energy regions (intros, breakdowns)
//! 2. **Circular median**: Compute consensus phase offset using atan2 of mean sin/cos
//!
//! ### Stage 2: Onset-weighted phase search (if ODF available)
//! 1. For each candidate phase offset within one beat period at ODF resolution
//! 2. Place a hypothetical grid across the entire track
//! 3. Sum onset detection function values at each grid position
//! 4. The phase with the highest total onset energy wins
//!
//! Stage 2 searches candidate phases in steps of 1/16 ODF frame within ±25%
//! of a beat around the circular median, and over the whole beat in case the
//! tracker locked a fraction of a beat off. The result is corrected for the
//! ODF's latency, so the grid sits on the attack.

use crate::analysis::bpm::OnsetFunctionResult;
use mesh_core::types::SAMPLE_RATE;

/// Essentia always operates at 44100 Hz — beat ticks are relative to this rate
const ESSENTIA_SAMPLE_RATE: f64 = 44100.0;

/// RMS window half-width around each tick for energy measurement (±25ms)
const ENERGY_WINDOW_SAMPLES: usize = 1103; // 0.025 * 44100

/// Ticks with RMS below this fraction of the track's peak tick RMS are discarded.
/// This filters out ghost beats in silent intros/outros.
const ENERGY_THRESHOLD_RATIO: f64 = 0.1;

/// Minimum number of ticks required to use the circular median algorithm.
/// Below this, fall back to the first tick.
const MIN_TICKS_FOR_MEDIAN: usize = 4;

/// A fixed beat grid and the tempo it was built with
#[derive(Debug, Clone, PartialEq)]
pub struct BeatGrid {
    /// Tempo of the grid. Can differ slightly from the BPM passed in when
    /// the beats' attack times show a more precise tempo.
    pub bpm: f64,
    /// Beat positions in samples at SAMPLE_RATE (48 kHz)
    pub beats: Vec<u64>,
}

/// Generate a fixed-interval beat grid from detected beat positions.
/// See [`analyse_beat_grid`]; this returns only the beat positions.
pub fn generate_beat_grid(
    bpm: f64,
    beat_ticks: &[f64],
    samples: &[f32],
    duration_samples: u64,
    onset_function: Option<&OnsetFunctionResult>,
) -> Vec<u64> {
    analyse_beat_grid(bpm, beat_ticks, samples, duration_samples, onset_function).beats
}

/// Build a fixed-interval beat grid from detected beat positions
///
/// Phase anchor stages:
/// 1. Energy-gated circular median of the beat tracker's ticks
/// 1b. Low-band (kick/bass) onsets decide which part of the beat it is on
/// 2. Onset-weighted phase search in 1/16-frame steps (if ODF provided)
/// 3. Attack refinement: each beat's attack is located to 0.36 ms and a line
///    through the attack times gives the final tempo and phase
///
/// # Arguments
/// * `bpm` - Detected BPM value
/// * `beat_ticks` - Raw beat positions in seconds from Essentia
/// * `samples` - Audio samples at Essentia's rate (44100 Hz)
/// * `duration_samples` - Total track duration in samples at SAMPLE_RATE
/// * `onset_function` - Optional onset detection function for phase refinement
pub fn analyse_beat_grid(
    bpm: f64,
    beat_ticks: &[f64],
    samples: &[f32],
    duration_samples: u64,
    onset_function: Option<&OnsetFunctionResult>,
) -> BeatGrid {
    log::info!(
        "generate_beat_grid: bpm={:.3}, beat_ticks={}, duration_samples={}, has_odf={}",
        bpm,
        beat_ticks.len(),
        duration_samples,
        onset_function.is_some()
    );

    if beat_ticks.is_empty() || duration_samples == 0 {
        log::warn!("generate_beat_grid: empty input, returning empty grid");
        return BeatGrid { bpm, beats: Vec::new() };
    }

    // Precise tempo from the onsets of the whole track
    let bpm = match onset_function {
        Some(odf) if !odf.values.is_empty() => refine_tempo_on_onsets(bpm, odf),
        _ => bpm,
    };

    // Compute the phase anchor using energy-filtered circular median
    let (bpm, first_beat_sample) = if beat_ticks.len() >= MIN_TICKS_FOR_MEDIAN && !samples.is_empty() {
        let anchor = compute_phase_anchor(bpm, beat_ticks, samples, onset_function);
        match refine_on_attacks(samples, bpm, anchor as f64) {
            Some((refined_bpm, first)) => (refined_bpm, first),
            None => (bpm, anchor),
        }
    } else {
        // Fallback: use first tick directly (old behavior)
        let first_beat = beat_ticks[0];
        (bpm, (first_beat * SAMPLE_RATE as f64).round() as u64)
    };

    // Calculate samples per beat at the system rate (48kHz)
    let samples_per_beat_f64 = SAMPLE_RATE as f64 * 60.0 / bpm;

    // Generate uniform grid using f64 accumulation (via mesh-core) to prevent drift
    let num_beats = if first_beat_sample < duration_samples {
        ((duration_samples - first_beat_sample) as f64 / samples_per_beat_f64) as usize
    } else {
        0
    };

    log::info!(
        "generate_beat_grid: first_beat_sample={}, samples_per_beat={:.2}, num_beats={}",
        first_beat_sample,
        samples_per_beat_f64,
        num_beats
    );

    let beats = (0..=num_beats)
        .map(|i| (first_beat_sample as f64 + i as f64 * samples_per_beat_f64).round() as u64)
        .collect();
    BeatGrid { bpm, beats }
}

/// Tempo search range around the detected BPM, as a fraction
const TEMPO_SEARCH_FRACTION: f64 = 0.02;

/// Find the tempo whose fixed grid lines up best with the onsets
///
/// The beat tracker's BPM can be off by up to a BPM, and a fixed grid at the
/// wrong tempo drifts against the music. For each candidate tempo within ±2%
/// of the detected one, the best phase's summed ODF over the whole track is
/// its score. Coarse steps of 0.05 BPM, then 0.002 BPM around the best.
/// The result snaps to a whole number when within INTEGER_SNAP_BPM.
pub fn refine_tempo_on_onsets(bpm: f64, odf: &OnsetFunctionResult) -> f64 {
    if bpm <= 0.0 || odf.values.len() < 64 {
        return bpm;
    }
    let score = |tempo: f64| -> f64 {
        let frames_per_beat = 60.0 / tempo * odf.frame_rate;
        let steps = (frames_per_beat * 2.0).ceil() as usize; // half-frame phases
        (0..steps)
            .map(|s| grid_score(&odf.values, s as f64 / 2.0, frames_per_beat))
            .fold(f64::NEG_INFINITY, f64::max)
    };
    let search = |lo: f64, hi: f64, step: f64| -> (f64, f64) {
        let n = ((hi - lo) / step).round() as usize;
        (0..=n)
            .map(|i| lo + i as f64 * step)
            .map(|t| (t, score(t)))
            .fold((bpm, f64::NEG_INFINITY), |best, c| if c.1 > best.1 { c } else { best })
    };

    let span = bpm * TEMPO_SEARCH_FRACTION;
    let (coarse, _) = search(bpm - span, bpm + span, 0.05);
    let (fine, fine_score) = search(coarse - 0.06, coarse + 0.06, 0.002);
    let refined = crate::analysis::bpm::snap_bpm(fine);
    log::info!(
        "refine_tempo_on_onsets: {:.3} → {:.3} BPM (onset score {:.2}, detector score {:.2})",
        bpm,
        refined,
        fine_score,
        score(bpm)
    );
    refined
}

/// Block length and hop of the attack envelope (samples at 44.1 kHz):
/// 32-sample windows every 16 samples, 0.36 ms resolution
const ATTACK_WINDOW: usize = 32;
const ATTACK_HOP: usize = 16;

/// Attacks are searched within this distance of each grid beat (seconds),
/// at most 1/8 of a beat
const ATTACK_SEARCH_SECS: f64 = 0.020;

/// Attack times more than this far off the fitted line are dropped (seconds)
const ATTACK_OUTLIER_SECS: f64 = 0.002;

/// A refined tempo is accepted only within this fraction of the input
/// tempo; further off means the attacks are not beats
const ATTACK_MAX_TEMPO_CHANGE: f64 = 0.002;

/// Position of the attack inside the block where the log energy rises
/// fastest, in samples from the block start (calibrated on synthetic
/// kicks and clicks)
const ATTACK_OFFSET_IN_BLOCK: f64 = 38.0;

/// A whole-number tempo this close to the fitted one is considered (BPM)
const WHOLE_TEMPO_CONSIDER_BPM: f64 = 0.02;

/// The whole-number tempo wins when the attacks' mean distance from its grid
/// is at most this many times (plus WHOLE_TEMPO_COST_SLACK_SECS) the
/// distance from the fitted tempo's grid
const WHOLE_TEMPO_COST_RATIO: f64 = 1.05;
const WHOLE_TEMPO_COST_SLACK_SECS: f64 = 0.000_05;

/// Stage 3: locate each beat's attack and fit tempo and phase to them
///
/// For every grid beat, the fastest rise of the log energy within ±20 ms
/// (at most 1/8 beat) is the attack. Beats without a clear attack are
/// skipped. A line through the attack times (beat number → time), with
/// outliers dropped, gives the tempo (snapped to a whole number when within
/// INTEGER_SNAP_BPM) and the phase. Runs twice so the second pass searches around
/// the corrected grid.
///
/// `first_beat_48k` is the Stage 2 first beat at SAMPLE_RATE. Returns the
/// refined (bpm, first beat at SAMPLE_RATE), or None when there are too few
/// clear attacks.
fn refine_on_attacks(samples: &[f32], bpm: f64, first_beat_48k: f64) -> Option<(f64, u64)> {
    const MIN_ATTACKS: usize = 8;
    let sr = ESSENTIA_SAMPLE_RATE;
    if samples.len() < ATTACK_WINDOW * 4 {
        return None;
    }

    // Log energy per block, and its rise over one window
    let blocks = (samples.len() - ATTACK_WINDOW) / ATTACK_HOP + 1;
    let log_energy: Vec<f64> = (0..blocks)
        .map(|b| {
            let start = b * ATTACK_HOP;
            let e: f64 = samples[start..start + ATTACK_WINDOW].iter().map(|&s| (s as f64).powi(2)).sum();
            (e / ATTACK_WINDOW as f64 + 1e-10).ln()
        })
        .collect();
    let step = ATTACK_WINDOW / ATTACK_HOP;
    let rise = |b: usize| if b >= step { log_energy[b] - log_energy[b - step] } else { 0.0 };

    let mut bpm = bpm;
    let mut phase = first_beat_48k / SAMPLE_RATE as f64 * sr; // samples at 44.1 kHz
    for pass in 0..2 {
        let period = 60.0 / bpm * sr;
        let search = (ATTACK_SEARCH_SECS * sr).min(period / 8.0);

        // (beat number, attack time in samples, strength)
        let mut attacks: Vec<(f64, f64, f64)> = Vec::new();
        let mut k = 0i64;
        loop {
            let g = phase + k as f64 * period;
            if g - search >= samples.len() as f64 {
                break;
            }
            if g + search > 0.0 {
                let lo = (((g - search) / ATTACK_HOP as f64).floor().max(step as f64)) as usize;
                let hi = (((g + search) / ATTACK_HOP as f64).ceil() as usize).min(blocks - 1);
                if lo < hi {
                    let (b, strength) = (lo..=hi)
                        .map(|b| (b, rise(b)))
                        .fold((lo, f64::NEG_INFINITY), |best, c| if c.1 > best.1 { c } else { best });
                    let t = (b - step) as f64 * ATTACK_HOP as f64 + ATTACK_OFFSET_IN_BLOCK;
                    attacks.push((k as f64, t, strength));
                }
            }
            k += 1;
        }

        // Keep beats with a clear attack: at least 30% of the strong ones
        let mut strengths: Vec<f64> = attacks.iter().map(|a| a.2).collect();
        strengths.sort_by(|a, b| a.total_cmp(b));
        let reference = strengths.get(strengths.len() * 9 / 10).copied().unwrap_or(0.0);
        if reference <= 0.0 {
            return None;
        }
        let mut points: Vec<(f64, f64)> =
            attacks.iter().filter(|a| a.2 >= 0.3 * reference).map(|a| (a.0, a.1)).collect();

        // Robust line fit
        let fit = |pts: &[(f64, f64)]| -> Option<(f64, f64)> {
            if pts.len() < MIN_ATTACKS {
                return None;
            }
            let n = pts.len() as f64;
            let mx = pts.iter().map(|p| p.0).sum::<f64>() / n;
            let my = pts.iter().map(|p| p.1).sum::<f64>() / n;
            let sxx: f64 = pts.iter().map(|p| (p.0 - mx).powi(2)).sum();
            if sxx <= 0.0 {
                return None;
            }
            let slope = pts.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum::<f64>() / sxx;
            Some((slope, my - slope * mx))
        };
        let mut line = fit(&points)?;
        for _ in 0..3 {
            let kept: Vec<(f64, f64)> = points
                .iter()
                .copied()
                .filter(|&(k, t)| (t - (line.1 + line.0 * k)).abs() <= ATTACK_OUTLIER_SECS * sr)
                .collect();
            match fit(&kept) {
                Some(l) => {
                    points = kept;
                    line = l;
                }
                None => break,
            }
        }

        let fitted_bpm = 60.0 * sr / line.0;
        let fitted_bpm = if (fitted_bpm / bpm - 1.0).abs() <= ATTACK_MAX_TEMPO_CHANGE {
            crate::analysis::bpm::snap_bpm(fitted_bpm)
        } else {
            log::warn!(
                "refine_on_attacks: attack tempo {:.3} too far from {:.3}, keeping the tempo",
                fitted_bpm,
                bpm
            );
            bpm
        };

        // Phase for a tempo (median of attack time minus grid) and how far the
        // attacks sit from that grid on average
        let phase_and_cost = |tempo: f64| -> (f64, f64) {
            let period = 60.0 / tempo * sr;
            let mut offsets: Vec<f64> = points.iter().map(|&(k, t)| t - k * period).collect();
            offsets.sort_by(|a, b| a.total_cmp(b));
            let phase = offsets[offsets.len() / 2];
            let cost = offsets.iter().map(|o| (o - phase).abs()).sum::<f64>() / offsets.len() as f64;
            (phase, cost)
        };

        // Prefer the nearest whole-number tempo when it fits the attacks as
        // well: small fit errors would otherwise drift over a long track
        let whole = fitted_bpm.round();
        let (new_bpm, (new_phase, _)) = if whole != fitted_bpm
            && (whole - fitted_bpm).abs() <= WHOLE_TEMPO_CONSIDER_BPM
        {
            let fitted = phase_and_cost(fitted_bpm);
            let whole_fit = phase_and_cost(whole);
            if whole_fit.1 <= fitted.1 * WHOLE_TEMPO_COST_RATIO + WHOLE_TEMPO_COST_SLACK_SECS * sr {
                (whole, whole_fit)
            } else {
                (fitted_bpm, fitted)
            }
        } else {
            (fitted_bpm, phase_and_cost(fitted_bpm))
        };

        log::info!(
            "refine_on_attacks pass {}: {} of {} beats have clear attacks, tempo {:.3} → {:.3} BPM, \
             phase moved {:+.2} ms",
            pass + 1,
            points.len(),
            attacks.len(),
            bpm,
            new_bpm,
            (new_phase - phase) / sr * 1000.0
        );
        bpm = new_bpm;
        phase = new_phase;
    }

    let period48 = 60.0 / bpm * SAMPLE_RATE as f64;
    let first48 = (phase / sr * SAMPLE_RATE as f64).rem_euclid(period48);
    Some((bpm, first48.round() as u64))
}

/// Compute the phase anchor using energy-filtered circular median + onset refinement
///
/// Two-stage algorithm:
/// 1. Energy-gated circular median of beat tick phases (robust initial estimate)
/// 2. Onset-weighted phase search around that estimate (precise refinement)
///
/// Stage 2 searches candidate phases within one beat period at ODF frame resolution.
/// For each candidate, it places a hypothetical grid across the full track and sums
/// the ODF values at grid positions. The candidate with the highest cumulative onset
/// energy becomes the final phase anchor.
fn compute_phase_anchor(
    bpm: f64,
    beat_ticks: &[f64],
    samples: &[f32],
    onset_function: Option<&OnsetFunctionResult>,
) -> u64 {
    let samples_per_beat_output = SAMPLE_RATE as f64 * 60.0 / bpm;
    let num_samples = samples.len();

    // ── Stage 1: Energy-gated circular median ──────────────────────────

    // Step 1a: Compute RMS energy around each tick
    let tick_energies: Vec<(f64, f64)> = beat_ticks
        .iter()
        .map(|&tick_secs| {
            let center = (tick_secs * ESSENTIA_SAMPLE_RATE) as usize;
            let start = center.saturating_sub(ENERGY_WINDOW_SAMPLES);
            let end = (center + ENERGY_WINDOW_SAMPLES).min(num_samples);

            if start >= end {
                return (tick_secs, 0.0);
            }

            let sum_sq: f64 = samples[start..end]
                .iter()
                .map(|&s| (s as f64) * (s as f64))
                .sum();
            let rms = (sum_sq / (end - start) as f64).sqrt();
            (tick_secs, rms)
        })
        .collect();

    // Step 1b: Filter by energy threshold
    let peak_rms = tick_energies
        .iter()
        .map(|&(_, rms)| rms)
        .fold(0.0_f64, f64::max);

    let threshold = peak_rms * ENERGY_THRESHOLD_RATIO;

    let active_ticks: Vec<f64> = tick_energies
        .iter()
        .filter(|&&(_, rms)| rms > threshold)
        .map(|&(tick, _)| tick)
        .collect();

    let ticks_to_use = if active_ticks.len() >= MIN_TICKS_FOR_MEDIAN {
        log::info!(
            "compute_phase_anchor: {} of {} ticks pass energy gate (threshold RMS={:.4})",
            active_ticks.len(),
            beat_ticks.len(),
            threshold
        );
        &active_ticks
    } else {
        log::info!(
            "compute_phase_anchor: only {} ticks pass energy gate, using all {} ticks",
            active_ticks.len(),
            beat_ticks.len()
        );
        beat_ticks
    };

    // Step 1c: Circular median of phase offsets
    let beat_period_secs = 60.0 / bpm;

    let (sin_sum, cos_sum) = ticks_to_use
        .iter()
        .map(|&tick_secs| {
            let phase_frac = (tick_secs % beat_period_secs) / beat_period_secs;
            let angle = phase_frac * std::f64::consts::TAU;
            (angle.sin(), angle.cos())
        })
        .fold((0.0, 0.0), |(s, c), (si, ci)| (s + si, c + ci));

    let mean_angle = sin_sum.atan2(cos_sum);
    let mean_angle = if mean_angle < 0.0 {
        mean_angle + std::f64::consts::TAU
    } else {
        mean_angle
    };
    let circular_phase_frac = mean_angle / std::f64::consts::TAU;
    let circular_phase_samples = circular_phase_frac * samples_per_beat_output;

    log::info!(
        "compute_phase_anchor: Stage 1 circular mean phase={:.1}° ({:.1}ms)",
        circular_phase_frac * 360.0,
        circular_phase_samples / SAMPLE_RATE as f64 * 1000.0,
    );

    // ── Stage 1b: which part of the beat the kicks are on ──────────────
    //
    // The beat tracker sometimes locks a fraction of a beat off, and the
    // broadband ODF can favour off-beat hi-hats over the kick. A low-band
    // onset envelope decides which part of the beat the grid belongs to.

    let low_band = low_band_onsets(samples);
    let center_frac = match &low_band {
        Some(env) => recenter_on_low_band(bpm, env, circular_phase_frac),
        None => circular_phase_frac,
    };

    // ── Stage 2: Onset-weighted phase search ───────────────────────────

    let first_beat_sample = match onset_function {
        Some(odf) if !odf.values.is_empty() => {
            onset_weighted_phase_search(
                bpm,
                &odf.values,
                odf.frame_rate,
                center_frac,
                low_band.as_deref(),
            )
        }
        _ => {
            // No ODF available — use circular median result directly
            circular_phase_samples.round() as u64
        }
    };

    log::info!(
        "compute_phase_anchor: final first_beat_sample={}",
        first_beat_sample
    );

    first_beat_sample
}

/// Phase candidates per ODF frame. One frame is 11.6 ms (hop 512 at
/// 44.1 kHz). Searching whole frames left an error of up to one frame,
/// depending on where the beat fell inside the frame.
const PHASE_STEPS_PER_FRAME: f64 = 16.0;

/// Search window around the center phase, as a fraction of one beat.
/// ±1/8 keeps 16th-note hi-hats (at ±1/4) and off-beats (at 1/2) out.
const PHASE_WINDOW_FRACTION: f64 = 0.125;

/// Without low-band content, a phase outside the window replaces the
/// in-window one only when its onset score is at least this many times
/// higher (recovers a beat tracker that locked a fraction of a beat off).
const PHASE_OVERRIDE_RATIO: f64 = 1.25;

/// The low-band envelope moves the center only when its best phase scores
/// this many times higher than the beat tracker's phase
const LOW_BAND_OVERRIDE_RATIO: f64 = 1.25;

/// Low-pass cutoff for the kick envelope (Hz)
const LOW_BAND_CUTOFF_HZ: f64 = 150.0;

/// Low-band energy below this fraction of the full-band energy means the
/// track has no kick or bass to anchor to
const LOW_BAND_MIN_ENERGY_RATIO: f64 = 0.02;

/// Hop of the low-band envelope, same as the ODF (512 at 44.1 kHz)
const LOW_BAND_HOP: usize = 512;

/// Onset envelope of the content below LOW_BAND_CUTOFF_HZ (kick drum, bass),
/// one value per LOW_BAND_HOP samples: positive change of log frame energy.
/// None when the track has (almost) no low-band content.
fn low_band_onsets(samples: &[f32]) -> Option<Vec<f32>> {
    if samples.len() < 4 * LOW_BAND_HOP {
        return None;
    }

    // 2nd-order Butterworth low-pass (RBJ biquad)
    let w0 = 2.0 * std::f64::consts::PI * LOW_BAND_CUTOFF_HZ / ESSENTIA_SAMPLE_RATE;
    let alpha = w0.sin() / (2.0 * std::f64::consts::FRAC_1_SQRT_2);
    let cos = w0.cos();
    let a0 = 1.0 + alpha;
    let (b0, b1, b2) = ((1.0 - cos) / 2.0 / a0, (1.0 - cos) / a0, (1.0 - cos) / 2.0 / a0);
    let (a1, a2) = (-2.0 * cos / a0, (1.0 - alpha) / a0);

    let (mut x1, mut x2, mut y1, mut y2) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let mut frame_energy = Vec::with_capacity(samples.len() / LOW_BAND_HOP + 1);
    let (mut acc, mut low_total, mut full_total) = (0.0f64, 0.0f64, 0.0f64);
    for (i, &s) in samples.iter().enumerate() {
        let x = s as f64;
        let y = b0 * x + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2;
        x2 = x1;
        x1 = x;
        y2 = y1;
        y1 = y;
        acc += y * y;
        low_total += y * y;
        full_total += x * x;
        if (i + 1) % LOW_BAND_HOP == 0 {
            frame_energy.push(acc);
            acc = 0.0;
        }
    }

    if full_total <= 0.0 || low_total / full_total < LOW_BAND_MIN_ENERGY_RATIO {
        log::info!(
            "low_band_onsets: low-band energy {:.3} of total, too little to anchor to",
            if full_total > 0.0 { low_total / full_total } else { 0.0 }
        );
        return None;
    }

    // Log compression relative to the loudest frame, then rectified rise
    let peak = frame_energy.iter().cloned().fold(0.0f64, f64::max);
    let log_energy: Vec<f64> = frame_energy.iter().map(|&e| (1.0 + 1000.0 * e / peak).ln()).collect();
    // The first frames only show the filter starting up
    let mut onsets = vec![0.0f32; log_energy.len()];
    for i in 3..log_energy.len() {
        onsets[i] = (log_energy[i] - log_energy[i - 1]).max(0.0) as f32;
    }

    // Steady low-band content (a drone, DC) has no onsets to anchor to
    let max = onsets.iter().cloned().fold(0.0f32, f32::max);
    let clear_onsets = onsets.iter().filter(|&&v| v > 0.1 * max).count();
    if max <= 0.0 || clear_onsets < 8 {
        log::info!("low_band_onsets: only {} clear low-band onsets, not anchoring to them", clear_onsets);
        return None;
    }
    Some(onsets)
}

/// Sum of an envelope at the grid positions of one phase (in frames)
fn grid_score(envelope: &[f32], phase_frame: f64, frames_per_beat: f64) -> f64 {
    let mut score = 0.0;
    let mut pos = phase_frame;
    while pos < envelope.len() as f64 {
        let lo = pos.floor() as usize;
        let frac = pos - lo as f64;
        score += match (envelope.get(lo), envelope.get(lo + 1)) {
            (Some(&a), Some(&b)) => a as f64 + frac * (b as f64 - a as f64),
            (Some(&a), None) => a as f64,
            _ => 0.0,
        };
        pos += frames_per_beat;
    }
    score
}

/// Move the phase center to where the low-band onsets are, when the beat
/// tracker's phase is clearly off. Coarse: the ODF search refines it.
/// Returns the center as a fraction of one beat.
fn recenter_on_low_band(bpm: f64, envelope: &[f32], tracker_phase_frac: f64) -> f64 {
    let frames_per_beat = 60.0 / bpm * ESSENTIA_SAMPLE_RATE / LOW_BAND_HOP as f64;
    if frames_per_beat <= 0.0 {
        return tracker_phase_frac;
    }
    // A max over a small neighbourhood, so a frame boundary does not matter
    let near = |phase_frame: f64| {
        (-4..=4)
            .map(|k| grid_score(envelope, (phase_frame + k as f64 * 0.25).rem_euclid(frames_per_beat), frames_per_beat))
            .fold(0.0f64, f64::max)
    };

    let tracker_frame = tracker_phase_frac * frames_per_beat;
    let tracker_score = near(tracker_frame);

    let steps = (frames_per_beat * 4.0).ceil() as usize;
    let (best_frame, best_score) = (0..steps)
        .map(|s| {
            let f = s as f64 / 4.0;
            (f, grid_score(envelope, f, frames_per_beat))
        })
        .fold((tracker_frame, f64::NEG_INFINITY), |best, c| if c.1 > best.1 { c } else { best });

    let distance = {
        let d = (best_frame - tracker_frame).rem_euclid(frames_per_beat);
        d.min(frames_per_beat - d)
    };
    if distance > frames_per_beat * PHASE_WINDOW_FRACTION && best_score > tracker_score * LOW_BAND_OVERRIDE_RATIO {
        log::warn!(
            "recenter_on_low_band: beat tracker phase {:.1}% of a beat disagrees with the kick/bass onsets at {:.1}% ({:.2}x the score), using the onsets",
            tracker_phase_frac * 100.0,
            best_frame / frames_per_beat * 100.0,
            best_score / tracker_score.max(f64::MIN_POSITIVE)
        );
        best_frame / frames_per_beat
    } else {
        tracker_phase_frac
    }
}

/// Correction from the ODF score maximum to the onset (attack start).
/// The beat_emphasis ODF scores highest 3.3 ms before the onset, so grids
/// sat 3.3 ms early on every track. Measured on synthetic onsets at every
/// sub-frame position (see the beat-grid tests).
pub(crate) const ODF_ANCHOR_CORRECTION_SECS: f64 = 0.003_32;

/// Refine the phase offset using onset detection function values
///
/// Scores every candidate phase over one beat in steps of 1/16 ODF frame.
/// A candidate's score is the sum of the (linearly interpolated) ODF at its
/// grid positions over the whole track. The best candidate within ±1/8 of a
/// beat around the center phase wins. With a low-band envelope, each score is
/// the ODF score plus the low-band score, both relative to their maximum, so
/// a kick without a sharp attack still counts. Without one, a candidate
/// elsewhere in the beat that scores PHASE_OVERRIDE_RATIO times higher wins.
///
/// Returns the first beat in output samples (48 kHz).
fn onset_weighted_phase_search(
    bpm: f64,
    odf_values: &[f32],
    odf_frame_rate: f64,
    circular_phase_frac: f64,
    low_band: Option<&[f32]>,
) -> u64 {
    let allow_override = low_band.is_none();
    let beat_period_secs = 60.0 / bpm;
    let frames_per_beat = beat_period_secs * odf_frame_rate;
    let total_frames = odf_values.len();

    if frames_per_beat <= 0.0 || total_frames == 0 {
        return 0;
    }

    // Score every candidate, ODF and low band, then combine relative to the maxima
    let steps = (frames_per_beat * PHASE_STEPS_PER_FRAME).ceil() as usize;
    let phases: Vec<f64> = (0..steps).map(|s| s as f64 / PHASE_STEPS_PER_FRAME).collect();
    let odf_scores: Vec<f64> = phases.iter().map(|&p| grid_score(odf_values, p, frames_per_beat)).collect();
    let scores: Vec<f64> = match low_band {
        Some(env) => {
            let lf_scores: Vec<f64> = phases.iter().map(|&p| grid_score(env, p, frames_per_beat)).collect();
            let odf_max = odf_scores.iter().cloned().fold(f64::MIN_POSITIVE, f64::max);
            let lf_max = lf_scores.iter().cloned().fold(f64::MIN_POSITIVE, f64::max);
            odf_scores.iter().zip(&lf_scores).map(|(o, l)| o / odf_max + l / lf_max).collect()
        }
        None => odf_scores,
    };

    // Center of search = circular median phase (in ODF frames)
    let center_frame = circular_phase_frac * frames_per_beat;
    let window = frames_per_beat * PHASE_WINDOW_FRACTION;
    let circular_distance = |a: f64, b: f64| {
        let d = (a - b).rem_euclid(frames_per_beat);
        d.min(frames_per_beat - d)
    };

    let mut best_window = (center_frame, f64::NEG_INFINITY);
    let mut best_global = (center_frame, f64::NEG_INFINITY);
    for (&phase_frame, &score) in phases.iter().zip(&scores) {
        if score > best_global.1 {
            best_global = (phase_frame, score);
        }
        if circular_distance(phase_frame, center_frame) <= window && score > best_window.1 {
            best_window = (phase_frame, score);
        }
    }

    let (best_phase_frame, best_score) =
        if allow_override && best_global.1 > best_window.1 * PHASE_OVERRIDE_RATIO {
            log::warn!(
                "onset_weighted_phase_search: beat tracker phase {:.1} frames is off; \
                 onsets favour {:.1} frames ({:.2}x the score)",
                center_frame,
                best_global.0,
                best_global.1 / best_window.1.max(f64::MIN_POSITIVE)
            );
            best_global
        } else {
            best_window
        };

    // Convert best phase from ODF frames to output samples (48kHz)
    let best_phase_secs = best_phase_frame / odf_frame_rate + ODF_ANCHOR_CORRECTION_SECS;
    let best_phase_samples = (best_phase_secs * SAMPLE_RATE as f64).round();

    log::info!(
        "onset_weighted_phase_search: center={:.2} frames, best={:.3} frames ({:.2}ms incl. correction), \
         score={:.2}, searched {} candidates over {} ODF frames",
        center_frame,
        best_phase_frame,
        best_phase_secs * 1000.0,
        best_score,
        steps,
        total_frames
    );

    best_phase_samples.max(0.0) as u64
}

/// Adjust beat grid start position (nudge first beat)
///
/// Used when the user manually adjusts the downbeat position
pub fn adjust_grid_start(grid: &[u64], offset_samples: i64) -> Vec<u64> {
    grid.iter()
        .map(|&pos| {
            if offset_samples >= 0 {
                pos.saturating_add(offset_samples as u64)
            } else {
                pos.saturating_sub((-offset_samples) as u64)
            }
        })
        .collect()
}

/// Regenerate beat grid with new BPM (user override)
pub fn regenerate_grid(first_beat_sample: u64, bpm: f64, duration_samples: u64) -> Vec<u64> {
    mesh_core::audio_file::BeatGrid::regenerate(first_beat_sample, bpm, duration_samples).beats
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_beat_grid_generation_basic() {
        // 120 BPM = 0.5 seconds per beat
        let bpm = 120.0;
        let beat_ticks = vec![0.0, 0.5, 1.0, 1.5, 2.0];
        // 10 seconds of audio at 48000 Hz (SAMPLE_RATE)
        let duration_samples = SAMPLE_RATE as u64 * 10;

        // Create synthetic audio with clicks at beat positions (at 44100 Hz)
        let audio_len = (10.0 * ESSENTIA_SAMPLE_RATE) as usize;
        let mut samples = vec![0.0f32; audio_len];
        for &tick in &beat_ticks {
            let idx = (tick * ESSENTIA_SAMPLE_RATE) as usize;
            if idx < audio_len {
                // Short click impulse
                for i in 0..100.min(audio_len - idx) {
                    samples[idx + i] = 0.8;
                }
            }
        }

        let grid = generate_beat_grid(bpm, &beat_ticks, &samples, duration_samples, None);

        let samples_per_beat = (SAMPLE_RATE as f64 * 60.0 / bpm) as u64;

        assert!(!grid.is_empty());
        // Grid should be evenly spaced
        for i in 1..grid.len() {
            assert_eq!(grid[i] - grid[i - 1], samples_per_beat);
        }
        // Should have beats for full 10 seconds (20 beats at 120 BPM)
        assert_eq!(grid.len(), 21); // 0..=20 = 21 beats
    }

    #[test]
    fn test_beat_grid_empty_input() {
        let grid = generate_beat_grid(120.0, &[], &[], 0, None);
        assert!(grid.is_empty());
    }

    #[test]
    fn test_beat_grid_fallback_few_ticks() {
        // With fewer than MIN_TICKS_FOR_MEDIAN ticks, should use first tick
        let bpm = 174.0;
        let beat_ticks = vec![1.0, 1.345]; // Only 2 ticks
        let duration_samples = SAMPLE_RATE as u64 * 10;
        let samples = vec![0.5f32; (10.0 * ESSENTIA_SAMPLE_RATE) as usize];

        let grid = generate_beat_grid(bpm, &beat_ticks, &samples, duration_samples, None);

        // First beat should be at tick[0] converted to 48kHz
        let expected_first = (1.0 * SAMPLE_RATE as f64) as u64;
        assert_eq!(grid[0], expected_first);
    }

    #[test]
    fn test_energy_gating_skips_silent_intro() {
        let bpm = 120.0;
        let beat_period = 60.0 / bpm; // 0.5 seconds

        // Simulate: 2 phantom beats in silence at 0.0 and 0.5s,
        // then real beats starting at 5.0s (offset by 0.1s from the phantom phase)
        let mut beat_ticks = vec![0.0, 0.5]; // phantom beats in silence
        // Real beats starting at 5.1s (phase offset 0.1s into beat)
        for i in 0..20 {
            beat_ticks.push(5.1 + i as f64 * beat_period);
        }

        let audio_len = (16.0 * ESSENTIA_SAMPLE_RATE) as usize;
        let mut samples = vec![0.0f32; audio_len];

        // Only put energy at the real beat positions (starting at 5.1s)
        for i in 0..20 {
            let tick = 5.1 + i as f64 * beat_period;
            let idx = (tick * ESSENTIA_SAMPLE_RATE) as usize;
            if idx < audio_len {
                for j in 0..200.min(audio_len - idx) {
                    samples[idx + j] = 0.9;
                }
            }
        }

        let duration_samples = SAMPLE_RATE as u64 * 16;
        let grid = generate_beat_grid(bpm, &beat_ticks, &samples, duration_samples, None);

        // The first beat should NOT be at 0 (phantom), it should be near the
        // phase of the real beats (0.1s offset)
        let first_beat_secs = grid[0] as f64 / SAMPLE_RATE as f64;

        // Phase should be ~0.1s (the real beats' offset modulo beat period)
        // Allow some tolerance for circular median computation
        let phase_in_beat = first_beat_secs % beat_period;
        assert!(
            (phase_in_beat - 0.1).abs() < 0.02,
            "Phase should be ~0.1s, got {:.3}s (first_beat at {:.3}s)",
            phase_in_beat,
            first_beat_secs
        );
    }

    #[test]
    fn test_grid_offset() {
        // Samples per beat at 48kHz, 120 BPM
        let spb = (SAMPLE_RATE as f64 * 60.0 / 120.0) as u64;
        let grid = vec![0, spb, spb * 2];
        let offset = adjust_grid_start(&grid, 1000);

        assert_eq!(offset[0], 1000);
        assert_eq!(offset[1], spb + 1000);
        assert_eq!(offset[2], spb * 2 + 1000);
    }

    #[test]
    fn test_circular_median_wraparound() {
        // Test that circular statistics correctly handle phase near 0/period boundary
        let bpm = 120.0;
        let beat_period = 0.5; // seconds

        // Beats near the end and start of the period (should average to ~0)
        // Phase at 0.49s = 98% into period, phase at 0.01s = 2% into period
        // Circular mean should be near 0% (i.e., on the beat boundary)
        let beat_ticks: Vec<f64> = (0..20)
            .map(|i| {
                let base = i as f64 * beat_period;
                // Alternate between slightly before and slightly after the beat
                if i % 2 == 0 {
                    base + 0.01
                } else {
                    base - 0.01
                }
            })
            .filter(|&t| t >= 0.0)
            .collect();

        let audio_len = (12.0 * ESSENTIA_SAMPLE_RATE) as usize;
        let mut samples = vec![0.0f32; audio_len];
        for &tick in &beat_ticks {
            let idx = (tick * ESSENTIA_SAMPLE_RATE) as usize;
            if idx < audio_len {
                for j in 0..100.min(audio_len - idx) {
                    samples[idx + j] = 0.8;
                }
            }
        }

        let duration_samples = SAMPLE_RATE as u64 * 12;
        let grid = generate_beat_grid(bpm, &beat_ticks, &samples, duration_samples, None);

        // Phase should be near 0 (within ~10ms)
        let first_beat_secs = grid[0] as f64 / SAMPLE_RATE as f64;
        let phase_in_beat = first_beat_secs % beat_period;
        // Phase near 0 could be very small or very close to beat_period
        let phase_distance = phase_in_beat.min(beat_period - phase_in_beat);
        assert!(
            phase_distance < 0.015,
            "Phase should be near 0, got {:.3}s (distance {:.3}s)",
            phase_in_beat,
            phase_distance
        );
    }

    #[test]
    fn test_onset_weighted_phase_refinement() {
        // Test that the ODF-based phase search refines the circular median
        // within the ±25% search window.
        let bpm = 120.0;
        let beat_period = 0.5; // seconds
        let odf_frame_rate = 44100.0 / 512.0; // ~86.13 fps
        let frames_per_beat = beat_period * odf_frame_rate; // ~43.07 frames

        // Create a synthetic ODF with strong peaks at a phase offset of 0.05s
        // (10% of beat period — well within the ±25% search window around 0.0)
        let target_phase_secs = 0.05;
        let target_phase_frame = target_phase_secs * odf_frame_rate; // ~4.3 frames

        let total_frames = (10.0 * odf_frame_rate) as usize; // 10 seconds
        let mut odf_values = vec![0.0f32; total_frames];

        // Place strong impulses at the target phase positions
        let mut pos = target_phase_frame;
        while (pos as usize) < total_frames {
            let idx = pos as usize;
            if idx < total_frames {
                odf_values[idx] = 1.0;
                if idx > 0 {
                    odf_values[idx - 1] = 0.3;
                }
                if idx + 1 < total_frames {
                    odf_values[idx + 1] = 0.3;
                }
            }
            pos += frames_per_beat;
        }

        let odf = OnsetFunctionResult {
            values: odf_values,
            frame_rate: odf_frame_rate,
        };

        // Create beat ticks at phase 0.0s — circular median will be ~0.0
        // The ODF should refine this to ~0.05s
        let beat_ticks: Vec<f64> = (0..20)
            .map(|i| i as f64 * beat_period)
            .collect();

        // Audio with energy everywhere (so energy gating doesn't filter anything)
        let audio_len = (10.0 * ESSENTIA_SAMPLE_RATE) as usize;
        let samples = vec![0.5f32; audio_len];
        let duration_samples = SAMPLE_RATE as u64 * 10;

        let grid = generate_beat_grid(
            bpm,
            &beat_ticks,
            &samples,
            duration_samples,
            Some(&odf),
        );

        assert!(!grid.is_empty());

        // The grid phase should be near 0.05s (from ODF refinement)
        let first_beat_secs = grid[0] as f64 / SAMPLE_RATE as f64;
        let phase_in_beat = first_beat_secs % beat_period;
        assert!(
            (phase_in_beat - target_phase_secs).abs() < 0.015,
            "ODF should refine circular median: expected phase ~{:.3}s, got {:.3}s",
            target_phase_secs,
            phase_in_beat
        );
    }

    #[test]
    fn test_onset_search_none_odf_matches_circular_median() {
        // When no ODF is provided, result should match pure circular median
        let bpm = 174.0;
        let beat_period = 60.0 / bpm;

        // Create beats at a specific phase offset (0.05s)
        let beat_ticks: Vec<f64> = (0..40)
            .map(|i| 0.05 + i as f64 * beat_period)
            .collect();

        let audio_len = (16.0 * ESSENTIA_SAMPLE_RATE) as usize;
        let samples = vec![0.5f32; audio_len]; // uniform energy
        let duration_samples = SAMPLE_RATE as u64 * 16;

        let grid_no_odf = generate_beat_grid(
            bpm,
            &beat_ticks,
            &samples,
            duration_samples,
            None,
        );

        assert!(!grid_no_odf.is_empty());

        // Phase should be ~0.05s (from the ticks)
        let first_beat_secs = grid_no_odf[0] as f64 / SAMPLE_RATE as f64;
        let phase_in_beat = first_beat_secs % beat_period;
        assert!(
            (phase_in_beat - 0.05).abs() < 0.01,
            "Without ODF, should use circular median: expected ~0.050s, got {:.3}s",
            phase_in_beat
        );
    }
}
