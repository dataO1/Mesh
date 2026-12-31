//! Query orchestration for the smart suggestion engine.
//!
//! `query_suggestions()` loads seeds and candidates from the database sources,
//! builds per-candidate features, and hands them to [`rank_candidates`], the
//! pure scoring core. Only dimensions assigned to a slot are scored.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use crate::db::{DatabaseService, Track};
use crate::music::MusicalKey;
use super::config::{KeyScoringModel, SuggestionDimension, SUGGESTION_SLOT_COUNT};
use super::scoring::*;

/// Amplitude of the per-track random offset added to the ranking value.
/// Tracks whose scores differ by less than about twice this value can trade
/// places between rolls; a clearly better match still wins.
pub const SIMILAR_SCORE_SPREAD: f32 = 0.15;

/// Scoring configuration passed into `query_suggestions`.
#[derive(Debug, Clone, Copy)]
pub struct SuggestionConfig {
    /// Minimum `base_score(TransitionType)` a candidate needs against every
    /// active deck to enter scoring.
    pub harmonic_floor: f32,
    /// Key strictness preset (Strict / Relaxed / Off). Also controls where the
    /// key-ring focal point lands at the fader ends.
    pub key_filter: super::config::SuggestionKeyFilter,
    /// Enable stem complement penalty (clashing vocals/lead reduce score).
    pub stem_complement: bool,
    /// Energy and Style reach from fader middle to either end, in library rank.
    pub reach: f32,
    /// Custom weights [style, key, energy]. If None, all equal.
    /// Weights of inactive dimensions are ignored.
    pub custom_weights: Option<[f32; 3]>,
    /// PCA whitening alpha: 0.0 = off (default), 1.0 = full whitening.
    pub pca_whitening_alpha: f32,
}

impl SuggestionConfig {
    /// Build a SuggestionConfig from the suggestion settings.
    pub fn from_display(
        key_filter: super::config::SuggestionKeyFilter,
        stem_complement: bool,
        transition_reach: super::config::SuggestionTransitionReach,
    ) -> Self {
        Self {
            harmonic_floor: key_filter.harmonic_floor(),
            key_filter,
            stem_complement,
            reach: transition_reach.reach(),
            custom_weights: None,
            pca_whitening_alpha: 0.0,
        }
    }
}

/// Fader biases (-1..=1) of the assigned dimensions. `None` = not assigned.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct DimensionBiases {
    pub key: Option<f32>,
    pub energy: Option<f32>,
    pub style: Option<f32>,
}

impl DimensionBiases {
    /// Build from slot assignments and slot fader values (0..=1).
    pub fn from_slots(
        slots: &[SuggestionDimension; SUGGESTION_SLOT_COUNT],
        values: &[f32; SUGGESTION_SLOT_COUNT],
    ) -> Self {
        let mut b = Self::default();
        for (dim, &v) in slots.iter().zip(values.iter()) {
            let bias = Some(((v - 0.5) * 2.0).clamp(-1.0, 1.0));
            match dim {
                SuggestionDimension::Key => b.key = bias,
                SuggestionDimension::Energy => b.energy = bias,
                SuggestionDimension::Style => b.style = bias,
                SuggestionDimension::Off => {}
            }
        }
        b
    }
}

/// Per-component score breakdown for a suggested track.
///
/// Populated when `emit_components: true` (graph view / inspection).
/// Inactive dimensions are `None`.
#[derive(Debug, Clone)]
pub struct ComponentScores {
    /// Percentile-rank style distance to the seed blend [0, 1]
    pub style_distance: Option<f32>,
    /// Style reward [0, 1]
    pub style_reward: Option<f32>,
    /// Key reward averaged over active decks [0, 1]
    pub key_reward: Option<f32>,
    /// Energy reward [0, 1]
    pub energy_reward: Option<f32>,
    /// Time-decayed co-play weight [0, 1] (display only, not scored)
    pub coplay_score: f32,
    /// Vocal stem complement [0, 1] (1 = complementary), worst deck
    pub vocal_complement: f32,
    /// Other stem complement [0, 1], worst deck
    pub other_complement: f32,
    /// Transition type against the deck with the lowest key reward
    pub transition_type: TransitionType,
    /// Floor-subtracted components (inputs to the geometric mean)
    pub style_adj: Option<f32>,
    pub key_adj: Option<f32>,
    pub energy_adj: Option<f32>,
    /// Weighted geometric mean over active components — pre balance gate
    pub geo_mean: f32,
    /// Min of active adjusted components — drives the balance gate
    pub min_adj: f32,
    /// Balance gate scale factor applied on top of geo_mean
    pub balance_scale: f32,
    /// Random offset added for ranking
    pub offset: f32,
}

/// A suggested track with its computed score (higher = better match)
#[derive(Debug, Clone)]
pub struct SuggestedTrack {
    pub track: Track,
    pub score: f32,
    /// Auto-generated reason tags as (label, hex_color)
    pub reason_tags: Vec<(String, Option<String>)>,
    /// Playlist names this track belongs to (populated after query)
    pub playlists: Vec<String>,
    /// True when this track has been historically played after a current seed (co-play count ≥ threshold)
    pub is_proven_followup: bool,
    /// Per-component score breakdown (only populated when emit_components=true)
    pub component_scores: Option<ComponentScores>,
}

/// Pre-filter for the candidate pool when scoring suggestions.
///
/// Used by the playlist-split feature: the caller runs two separate queries
/// with `Include` and `Exclude` filters so each list shows the best of its
/// own restricted candidate set.
pub enum CandidateFilter<'a> {
    /// Score only tracks whose absolute path is in this set.
    Include(&'a HashSet<String>),
    /// Score every track EXCEPT those whose absolute path is in this set.
    Exclude(&'a HashSet<String>),
}

impl<'a> CandidateFilter<'a> {
    fn allows(&self, path: &str) -> bool {
        match self {
            CandidateFilter::Include(paths) => paths.contains(path),
            CandidateFilter::Exclude(paths) => !paths.contains(path),
        }
    }
}

/// A database source for suggestion queries.
///
/// Each source represents a separate track library (local collection or USB device).
pub struct DbSource {
    pub db: Arc<DatabaseService>,
    pub collection_root: PathBuf,
    /// Human-readable name (e.g., "Local" or USB device label)
    pub name: String,
}

/// Result of a split suggestion query separating playlist-local from global results.
#[derive(Debug)]
pub struct SplitSuggestions {
    /// Tracks found within the currently selected playlist/folder (shown first, no tint)
    pub playlist_suggestions: Vec<SuggestedTrack>,
    /// Tracks from all collections — global fallback (shown second, visually tinted)
    pub global_suggestions: Vec<SuggestedTrack>,
}

// ════════════════════════════════════════════════════════════════════════════
// Random offset
// ════════════════════════════════════════════════════════════════════════════

/// Lower-case "artist\0title" key used for deduplication and the random offset.
pub fn track_key(track: &Track) -> String {
    let artist = track.artist.as_deref().unwrap_or("").to_lowercase();
    let title = track.title.to_lowercase();
    format!("{}\x00{}", artist, title)
}

/// Fixed hash of (roll, track key) mapped to -1.0..=1.0.
/// FNV-1a over the bytes, finished with SplitMix64.
pub fn roll_unit(roll: u64, track_key: &str) -> f32 {
    const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut h = FNV_OFFSET;
    for b in roll.to_le_bytes().iter().chain(track_key.as_bytes()) {
        h ^= *b as u64;
        h = h.wrapping_mul(FNV_PRIME);
    }
    // SplitMix64 finish
    h = h.wrapping_add(0x9e37_79b9_7f4a_7c15);
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^= h >> 31;
    let unit = (h >> 11) as f64 / ((1u64 << 53) - 1) as f64; // 0..=1
    (unit * 2.0 - 1.0) as f32
}

/// Ranking offset for a track: `SIMILAR_SCORE_SPREAD * u`, or 0 without a roll.
pub fn roll_offset(roll: Option<u64>, track_key: &str) -> f32 {
    roll.map_or(0.0, |r| SIMILAR_SCORE_SPREAD * roll_unit(r, track_key))
}

// ════════════════════════════════════════════════════════════════════════════
// Pure scoring core
// ════════════════════════════════════════════════════════════════════════════

/// Neutral stem densities (vocals, drums, bass, other) when none are stored.
const NEUTRAL_STEMS: (f32, f32, f32, f32) = (0.5, 0.4, 0.1, 0.2);

/// Seed-side inputs for [`rank_candidates`]. One entry per active deck.
#[derive(Debug, Clone)]
pub struct SeedFeatures {
    pub key: Option<MusicalKey>,
    pub stems: Option<(f32, f32, f32, f32)>,
}

/// Candidate-side inputs for [`rank_candidates`].
#[derive(Debug, Clone)]
pub struct CandidateFeatures {
    pub key: Option<MusicalKey>,
    /// Library-ranked intensity [0, 1]; 0.5 when unknown
    pub energy: f32,
    /// Library-ranked style distance to the seed blend [0, 1]
    pub style_distance: Option<f32>,
    pub stems: Option<(f32, f32, f32, f32)>,
    /// Tracks from the selected playlist get a 50% lower key floor
    pub preferred: bool,
    /// Lower-case artist/title key (random offset)
    pub track_key: String,
    /// Stable tie-break key (track key + path)
    pub tie_key: String,
}

/// Result of scoring one candidate.
#[derive(Debug, Clone)]
pub struct CandidateScore {
    /// Index into the candidate slice
    pub index: usize,
    /// Score before offset (may be outside 0..1)
    pub base: f32,
    /// `base + offset`, the value the list is sorted by
    pub rank_value: f32,
    pub components: ComponentScores,
}

/// Which dimensions are scored for one query.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActiveDimensions {
    pub key: bool,
    pub energy: bool,
    pub style: bool,
}

impl ActiveDimensions {
    pub fn any(&self) -> bool { self.key || self.energy || self.style }
}

/// Decide which assigned dimensions can be scored.
/// Key needs at least one seed key; Style needs a seed blend vector.
pub fn active_dimensions(biases: &DimensionBiases, any_seed_key: bool, style_available: bool) -> ActiveDimensions {
    ActiveDimensions {
        key: biases.key.is_some() && any_seed_key,
        energy: biases.energy.is_some(),
        style: biases.style.is_some() && style_available,
    }
}

const EPS: f32 = 0.05;
const BALANCE_THRESHOLD: f32 = 0.4;
const STYLE_FLOOR: f32 = 0.20;
const KEY_FLOOR: f32 = 0.20;
const ENERGY_FLOOR: f32 = 0.25;
const W_VOCAL_PEN: f32 = 0.08;
const W_OTHER_PEN: f32 = 0.05;
/// Key reward for a candidate without a key (only reachable with Key Filter Off).
const UNKEYED_KEY_REWARD: f32 = 0.3;

fn floor_sub(x: f32, floor: f32) -> f32 {
    ((x - floor + EPS).max(0.0) / (1.0 - floor + EPS)).clamp(0.0, 1.0)
}

/// Score and sort candidates. Pure: no database access.
///
/// - Key filter: a candidate must pass the harmonic floor against every seed
///   that has a key. If nobody passes, falls back to passing against at least one.
/// - Only `active` dimensions enter the geometric mean, weights and balance gate.
/// - With no active dimension the order is decided by the roll alone.
/// - Sorted by `rank_value` descending, ties broken by `tie_key`.
#[allow(clippy::too_many_arguments)]
pub fn rank_candidates(
    seeds: &[SeedFeatures],
    seed_energy: f32,
    candidates: &[CandidateFeatures],
    biases: &DimensionBiases,
    active: ActiveDimensions,
    config: &SuggestionConfig,
    model: KeyScoringModel,
    roll: Option<u64>,
) -> Vec<CandidateScore> {
    let seed_keys: Vec<MusicalKey> = seeds.iter().filter_map(|s| s.key).collect();
    let key_bias = biases.key.unwrap_or(0.0);
    let energy_bias = biases.energy.unwrap_or(0.0);
    let style_bias = biases.style.unwrap_or(0.0);

    // ── Key filter ──
    let passes = |c: &CandidateFeatures, require_all: bool| -> bool {
        if seed_keys.is_empty() { return true; }
        let floor = if c.preferred { config.harmonic_floor * 0.5 } else { config.harmonic_floor };
        let ok = |sk: &MusicalKey| {
            let tt = match c.key {
                Some(ck) => classify_transition(sk, &ck),
                None => TransitionType::FarStep(6),
            };
            base_score(tt) >= floor
        };
        if require_all { seed_keys.iter().all(ok) } else { seed_keys.iter().any(ok) }
    };
    let mut allowed: Vec<usize> = (0..candidates.len())
        .filter(|&i| passes(&candidates[i], true))
        .collect();
    if allowed.is_empty() && seed_keys.len() > 1 {
        allowed = (0..candidates.len()).filter(|&i| passes(&candidates[i], false)).collect();
        if !allowed.is_empty() {
            log::info!(
                "[SUGGESTIONS] No candidate is key-compatible with all {} decks — falling back to any deck ({} candidates)",
                seed_keys.len(), allowed.len(),
            );
        }
    }

    // ── Weights over active dimensions ──
    let (ws, wk, we) = match config.custom_weights {
        Some([s, k, e]) => (s, k, e),
        None => (1.0, 1.0, 1.0),
    };
    let weight_sum = (if active.style { ws } else { 0.0 })
        + (if active.key { wk } else { 0.0 })
        + (if active.energy { we } else { 0.0 });

    let seed_stems: Vec<(f32, f32, f32, f32)> = seeds.iter()
        .map(|s| s.stems.unwrap_or(NEUTRAL_STEMS))
        .collect();

    let mut out: Vec<CandidateScore> = allowed.into_iter().filter_map(|i| {
        let c = &candidates[i];
        if active.style && c.style_distance.is_none() { return None; }

        // Key: average reward over decks with a key; tag = deck with the lowest reward.
        let (key_reward_avg, tag_tt) = match c.key {
            Some(ck) if !seed_keys.is_empty() => {
                let mut sum = 0.0;
                let mut worst: Option<(f32, TransitionType)> = None;
                for sk in &seed_keys {
                    let r = key_ring_reward(sk, &ck, key_bias, model, config.key_filter);
                    sum += r;
                    let tt = classify_transition(sk, &ck);
                    if worst.map_or(true, |(w, _)| r < w) { worst = Some((r, tt)); }
                }
                (sum / seed_keys.len() as f32, worst.map(|w| w.1).unwrap_or(TransitionType::FarStep(6)))
            }
            _ => (UNKEYED_KEY_REWARD, TransitionType::FarStep(6)),
        };
        let key_reward = active.key.then_some(key_reward_avg);
        let energy_reward = active.energy
            .then(|| aggression_reward(c.energy, seed_energy, energy_bias, config.reach));
        let style_reward = if active.style {
            c.style_distance.map(|d| similarity_reward(d, style_target(config.reach, style_bias)))
        } else {
            None
        };

        let style_adj = style_reward.map(|r| floor_sub(r, STYLE_FLOOR));
        let key_adj = key_reward.map(|r| floor_sub(r, KEY_FLOOR));
        let energy_adj = energy_reward.map(|r| floor_sub(r, ENERGY_FLOOR));

        // Stem clash: highest clash over all decks, separately per stem.
        let cand_stems = c.stems.unwrap_or(NEUTRAL_STEMS);
        let (mut vocal_comp, mut other_comp) = (1.0f32, 1.0f32);
        for s in &seed_stems {
            vocal_comp = vocal_comp.min(stem_complement_component(s.0, cand_stems.0));
            other_comp = other_comp.min(stem_complement_component(s.3, cand_stems.3));
        }
        if seed_stems.is_empty() {
            vocal_comp = stem_complement_component(NEUTRAL_STEMS.0, cand_stems.0);
            other_comp = stem_complement_component(NEUTRAL_STEMS.3, cand_stems.3);
        }

        let offset = roll_offset(roll, &c.track_key);

        let (geo, min_adj, balance_scale, base) = if active.any() && weight_sum > 0.0 {
            let terms = [(style_adj, ws), (key_adj, wk), (energy_adj, we)];
            let mut geo = 1.0f32;
            let mut min_adj = f32::MAX;
            for (adj, w) in terms {
                if let Some(a) = adj {
                    geo *= a.max(1e-6).powf(w / weight_sum);
                    min_adj = min_adj.min(a);
                }
            }
            let balance_scale = 0.7 + 0.3 * (min_adj / BALANCE_THRESHOLD).clamp(0.0, 1.0);
            let stem_penalty = if config.stem_complement {
                W_VOCAL_PEN * (1.0 - vocal_comp) + W_OTHER_PEN * (1.0 - other_comp)
            } else {
                0.0
            };
            (geo, min_adj, balance_scale, geo * balance_scale - stem_penalty)
        } else {
            // All slots off (or nothing scorable): the roll alone decides.
            (0.0, 0.0, 0.0, 0.0)
        };

        Some(CandidateScore {
            index: i,
            base,
            rank_value: base + offset,
            components: ComponentScores {
                style_distance: if active.style { c.style_distance } else { None },
                style_reward,
                key_reward,
                energy_reward,
                coplay_score: 0.0,
                vocal_complement: vocal_comp,
                other_complement: other_comp,
                transition_type: tag_tt,
                style_adj,
                key_adj,
                energy_adj,
                geo_mean: geo,
                min_adj,
                balance_scale,
                offset,
            },
        })
    }).collect();

    out.sort_by(|a, b| {
        b.rank_value.partial_cmp(&a.rank_value)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| candidates[a.index].tie_key.cmp(&candidates[b.index].tie_key))
    });
    out
}

// ════════════════════════════════════════════════════════════════════════════
// Database pipeline
// ════════════════════════════════════════════════════════════════════════════

/// Query the database for track suggestions based on the active deck seeds.
///
/// This runs on a background thread via `Task::perform()`.
///
/// - `biases`: fader biases of the assigned dimensions; unassigned ones are not scored.
/// - `roll`: random offset seed; `None` = no offset (plain scores).
/// - With no seeds, falls back to opener mode.
///
/// When `emit_components` is true, each result includes a full `ComponentScores`
/// breakdown (graph view).
#[allow(clippy::too_many_arguments)]
pub fn query_suggestions(
    sources: &[DbSource],
    seed_paths: Vec<String>,
    biases: DimensionBiases,
    roll: Option<u64>,
    key_scoring_model: KeyScoringModel,
    suggestion_config: SuggestionConfig,
    _per_seed_limit: usize,
    total_limit: usize,
    played_paths: &HashSet<String>,
    // Tracks in this set get a 50% more lenient key filter threshold.
    preferred_paths: Option<&HashSet<String>>,
    // Restrict (Include) or exclude (Exclude) candidates by absolute path.
    candidate_filter: Option<CandidateFilter<'_>>,
    emit_components: bool,
) -> Result<Vec<SuggestedTrack>, String> {
    // Opener mode: no seeds playing → score candidates on-the-fly from intro quality
    if seed_paths.is_empty() {
        let energy_value = biases.energy.map(|b| (b + 1.0) / 2.0);
        return query_opener_suggestions(sources, energy_value, total_limit, played_paths);
    }

    let pool = SuggestionPool::load(sources, &seed_paths, biases, key_scoring_model, suggestion_config, played_paths);
    Ok(pool.map_or_else(Vec::new, |pool| {
        pool.suggest(roll, total_limit, preferred_paths, candidate_filter, emit_components)
    }))
}

/// Everything read from the databases for one set of seeds. Several lists,
/// for example one per playlist filter, can be made from it.
pub struct SuggestionPool<'a> {
    sources: &'a [DbSource],
    biases: DimensionBiases,
    active: ActiveDimensions,
    key_scoring_model: KeyScoringModel,
    suggestion_config: SuggestionConfig,
    seeds: Vec<SeedFeatures>,
    seed_energy: f32,
    /// (source, track id) → (track with absolute path, library rank of the style distance)
    entries: Vec<((usize, i64), (Track, Option<f32>))>,
    coplay: HashMap<(usize, i64), f32>,
    stem_map: HashMap<(usize, i64), (f32, f32, f32, f32)>,
    energy_map: HashMap<(usize, i64), f32>,
}

impl<'a> SuggestionPool<'a> {
    /// Read the seeds and all candidates that have not been played. `None` when
    /// there is nothing to suggest from.
    pub fn load(
        sources: &'a [DbSource],
        seed_paths: &[String],
        biases: DimensionBiases,
        key_scoring_model: KeyScoringModel,
        suggestion_config: SuggestionConfig,
        played_paths: &HashSet<String>,
    ) -> Option<Self> {
        // Step 1: Resolve seed paths to tracks across all database sources.
        let mut seed_tracks: Vec<(usize, Track)> = Vec::new(); // (source_index, track)
        for path in seed_paths {
            let path_buf = PathBuf::from(path);
            let mut found = false;
            for (src_idx, source) in sources.iter().enumerate() {
                // Try absolute path (local DB stores full paths)
                if let Ok(Some(track)) = source.db.get_track_by_path(path) {
                    if track.id.is_some() {
                        seed_tracks.push((src_idx, track));
                        found = true;
                        break;
                    }
                }
                // Try relative path (USB DB stores paths relative to collection_root)
                if let Ok(rel) = path_buf.strip_prefix(&source.collection_root) {
                    let rel_str = rel.to_string_lossy();
                    if let Ok(Some(track)) = source.db.get_track_by_path(&rel_str) {
                        if track.id.is_some() {
                            seed_tracks.push((src_idx, track));
                            found = true;
                            break;
                        }
                    }
                }
            }
            if !found {
                log::debug!("Suggestion seed not found in any database: {}", path);
            }
        }

        log::debug!(
            "[SUGGESTIONS] Resolved {}/{} seeds across {} sources",
            seed_tracks.len(), seed_paths.len(), sources.len()
        );

        if seed_tracks.is_empty() {
            log::debug!("[SUGGESTIONS] No seeds resolved in any DB — returning empty");
            return None;
        }

        let seed_keys_set: HashSet<String> = seed_tracks.iter().map(|(_, t)| track_key(t)).collect();
        let seed_music_keys: Vec<Option<MusicalKey>> = seed_tracks.iter()
            .map(|(_, t)| t.key.as_deref().and_then(MusicalKey::parse))
            .collect();
        let any_seed_key = seed_music_keys.iter().any(|k| k.is_some());

        // Step 2: Style blend vector — averaged, L2-normalised PCA vector of all
        // seeds, each read from its own source. Only built when Style is assigned.
        let whiten_alpha = suggestion_config.pca_whitening_alpha;
        let mut whiten_scales: Option<Vec<f32>> = None;
        let mut blend: Option<Vec<f32>> = None;
        if biases.style.is_some() {
            if whiten_alpha > 1e-6 {
                let lib_pca: Vec<Vec<f32>> = sources.first()
                    .and_then(|s| s.db.get_all_pca_with_tracks().ok())
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(_, v)| v)
                    .collect();
                if lib_pca.len() > 10 {
                    let dim = lib_pca[0].len();
                    let n = lib_pca.len() as f32;
                    let mut means = vec![0.0f32; dim];
                    for v in &lib_pca { for (k, &val) in v.iter().enumerate() { means[k] += val; } }
                    for m in &mut means { *m /= n; }
                    let mut stds = vec![0.0f32; dim];
                    for v in &lib_pca { for (k, &val) in v.iter().enumerate() { stds[k] += (val - means[k]).powi(2); } }
                    whiten_scales = Some(stds.iter().map(|s| (s / n).sqrt().max(1e-10).powf(whiten_alpha)).collect());
                }
            }
            let seed_vecs: Vec<Vec<f32>> = seed_tracks.iter()
                .filter_map(|(src_idx, track)| {
                    let id = track.id?;
                    let v = sources[*src_idx].db.get_pca_embedding_raw(id).ok().flatten()?;
                    Some(match whiten_scales.as_ref() {
                        Some(s) => whiten_vec(&v, s),
                        None => normalized(v),
                    })
                })
                .collect();
            if let Some(first) = seed_vecs.first() {
                let dim = first.len();
                let mut avg = vec![0.0f32; dim];
                let mut count = 0usize;
                for v in seed_vecs.iter().filter(|v| v.len() == dim) {
                    for (a, x) in avg.iter_mut().zip(v) { *a += x; }
                    count += 1;
                }
                for a in &mut avg { *a /= count as f32; }
                l2_normalize(&mut avg);
                if avg.iter().any(|x| *x != 0.0) {
                    blend = Some(avg);
                }
            }
        }
        let active = active_dimensions(&biases, any_seed_key, blend.is_some());

        // Step 3: Candidate pool. With Style active only tracks with a PCA vector
        // can be scored; otherwise every track is a candidate.
        // Entries: (source, track id) → (track with absolute path, raw style distance)
        let mut pool: HashMap<(usize, i64), (Track, Option<f32>)> = HashMap::new();
        for (src_idx, source) in sources.iter().enumerate() {
            let rows: Vec<(Track, Option<Vec<f32>>)> = if active.style {
                match source.db.get_all_pca_with_tracks() {
                    Ok(v) => v.into_iter().map(|(t, v)| (t, Some(v))).collect(),
                    Err(e) => {
                        log::warn!("[SUGGESTIONS] Failed to load PCA embeddings from source {}: {}", source.name, e);
                        continue;
                    }
                }
            } else {
                match source.db.get_all_tracks() {
                    Ok(v) => v.into_iter().map(|t| (t, None)).collect(),
                    Err(e) => {
                        log::warn!("[SUGGESTIONS] Failed to load tracks from source {}: {}", source.name, e);
                        continue;
                    }
                }
            };
            for (mut track, vec) in rows {
                let Some(track_id) = track.id else { continue };
                if seed_keys_set.contains(&track_key(&track)) { continue; }
                if !track.path.is_absolute() {
                    track.path = source.collection_root.join(&track.path);
                }
                let dist = match (&blend, vec) {
                    (Some(b), Some(v)) => {
                        let v = match whiten_scales.as_ref() { Some(s) => whiten_vec(&v, s), None => v };
                        Some(cosine_distance(b, &v))
                    }
                    _ => None,
                };
                pool.insert((src_idx, track_id), (track, dist));
            }
        }

        // Cross-source dedup by artist-title: keep the smallest distance, then the
        // lowest source index (deterministic when there is no distance).
        if sources.len() > 1 {
            let mut best: HashMap<String, (usize, i64, f32)> = HashMap::new();
            for (&(src_idx, track_id), (track, dist)) in &pool {
                let d = dist.unwrap_or(0.0);
                best.entry(track_key(track))
                    .and_modify(|e| {
                        if d < e.2 || (d == e.2 && (src_idx, track_id) < (e.0, e.1)) {
                            *e = (src_idx, track_id, d);
                        }
                    })
                    .or_insert((src_idx, track_id, d));
            }
            let keep: HashSet<(usize, i64)> = best.values().map(|&(s, id, _)| (s, id)).collect();
            pool.retain(|k, _| keep.contains(k));
        }

        // Library rank of the style distance, over the whole deduplicated library
        // (before removing played tracks and applying the candidate filter).
        if active.style {
            let mut ranking: Vec<((usize, i64), f32)> = pool.iter()
                .filter_map(|(&k, (_, d))| d.map(|d| (k, d)))
                .collect();
            ranking.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(&b.0)));
            let denom = (ranking.len() as f32 - 1.0).max(1.0);
            for (rank, (key, _)) in ranking.iter().enumerate() {
                if let Some((_, d)) = pool.get_mut(key) {
                    *d = Some(rank as f32 / denom);
                }
            }
        }

        pool.retain(|_, (track, _)| !played_paths.contains(track.path.to_string_lossy().as_ref()));

        if pool.is_empty() {
            log::debug!("[SUGGESTIONS] No candidates — returning empty");
            return None;
        }

        // Co-play history: only for the proven-follow-up row highlight.
        let coplay: HashMap<(usize, i64), f32> = {
            let mut m: HashMap<(usize, i64), f32> = HashMap::new();
            for (seed_src_idx, seed_track) in &seed_tracks {
                let Some(seed_id) = seed_track.id else { continue };
                match sources[*seed_src_idx].db.get_played_after_neighbors(seed_id, 100) {
                    Ok(neighbors) => {
                        for (cand_id, w) in neighbors {
                            m.entry((*seed_src_idx, cand_id)).and_modify(|v| *v = v.max(w)).or_insert(w);
                        }
                    }
                    Err(e) => log::debug!("[SUGGESTIONS] co-play fetch failed for seed {}: {}", seed_id, e),
                }
            }
            m
        };

        // Stem densities: each seed from its own source, candidates batched.
        let seed_stems: Vec<Option<(f32, f32, f32, f32)>> = seed_tracks.iter()
            .map(|(idx, t)| t.id.and_then(|id| sources[*idx].db.get_stem_energy(id).ok().flatten()))
            .collect();
        let stem_map: HashMap<(usize, i64), (f32, f32, f32, f32)> = {
            let mut ids_by_source: HashMap<usize, Vec<i64>> = HashMap::new();
            for &(src_idx, track_id) in pool.keys() {
                ids_by_source.entry(src_idx).or_default().push(track_id);
            }
            let mut merged = HashMap::new();
            for (src_idx, ids) in &ids_by_source {
                if let Ok(m) = sources[*src_idx].db.batch_get_stem_energy(ids) {
                    for (id, densities) in m {
                        merged.insert((*src_idx, id), densities);
                    }
                }
            }
            merged
        };

        // Intensity percentiles — V18.X scalars, pooled across sources so a
        // 90th-percentile track means the same thing in every library. Tracks
        // without a scalar fall back to neutral 0.5.
        let mut energy_map: HashMap<(usize, i64), f32> = HashMap::new();
        {
            let mut pooled: Vec<((usize, i64), f32)> = Vec::new();
            for (src_idx, source) in sources.iter().enumerate() {
                match source.db.get_all_intensity_scores() {
                    Ok(rows) => pooled.extend(rows.into_iter().map(|(id, v, _)| ((src_idx, id), v))),
                    Err(e) => log::warn!(
                        "[INTENSITY] Source '{}' (idx={}): failed to load intensity scalars: {}",
                        source.name, src_idx, e,
                    ),
                }
            }
            if pooled.len() >= 2 {
                pooled.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
                let n = pooled.len() as f32;
                for (rank, (key, _)) in pooled.into_iter().enumerate() {
                    energy_map.insert(key, rank as f32 / (n - 1.0));
                }
            } else {
                for (key, raw) in pooled {
                    energy_map.insert(key, raw);
                }
            }
        }
        let unscored = pool.keys().filter(|k| !energy_map.contains_key(k)).count();
        if unscored > 0 && active.energy {
            log::warn!("[INTENSITY] {} candidate(s) have no intensity scalar → neutral 0.5", unscored);
        }
        let seed_energy = {
            let vals: Vec<f32> = seed_tracks.iter()
                .filter_map(|(idx, t)| t.id.and_then(|id| energy_map.get(&(*idx, id)).copied()))
                .collect();
            if vals.is_empty() { 0.5 } else { vals.iter().sum::<f32>() / vals.len() as f32 }
        };

        let seeds: Vec<SeedFeatures> = seed_music_keys.iter().zip(seed_stems.iter())
            .map(|(k, s)| SeedFeatures { key: *k, stems: *s })
            .collect();

        Some(Self {
            sources, biases, active, key_scoring_model, suggestion_config, seeds, seed_energy,
            entries: pool.into_iter().collect(),
            coplay, stem_map, energy_map,
        })
    }

    /// Rank the candidates that pass the filter. See [`query_suggestions`].
    pub fn suggest(
        &self,
        roll: Option<u64>,
        total_limit: usize,
        preferred_paths: Option<&HashSet<String>>,
        candidate_filter: Option<CandidateFilter<'_>>,
        emit_components: bool,
    ) -> Vec<SuggestedTrack> {
        let Self {
            sources, biases, active, key_scoring_model, suggestion_config, seeds, seed_energy,
            entries, coplay, stem_map, energy_map,
        } = self;
        let (active, seed_energy, key_scoring_model) = (*active, *seed_energy, *key_scoring_model);
        let entries: Vec<_> = entries.iter()
            .filter(|(_, (track, _))| {
                candidate_filter.as_ref().map_or(true, |f| f.allows(&track.path.to_string_lossy()))
            })
            .collect();
        if entries.is_empty() {
            return Vec::new();
        }

        let features: Vec<CandidateFeatures> = entries.iter().map(|(key, (track, dist))| {
            let (src_idx, id) = *key;
            let p = track.path.to_string_lossy();
            let tk = track_key(track);
            CandidateFeatures {
                key: track.key.as_deref().and_then(MusicalKey::parse),
                energy: energy_map.get(&(src_idx, id)).copied().unwrap_or(0.5),
                style_distance: *dist,
                stems: stem_map.get(&(src_idx, id)).copied(),
                preferred: preferred_paths.map_or(false, |pp| pp.contains(p.as_ref())),
                tie_key: format!("{}\x00{}", tk, p),
                track_key: tk,
            }
        }).collect();
        let ranked = rank_candidates(
            seeds, seed_energy, &features, biases, active,
            suggestion_config, key_scoring_model, roll,
        );

        log::info!(
            "[SUGGESTIONS] active: key={} energy={} style={} | biases: key={:?} energy={:?} style={:?} | reach={:.2} | roll={:?} | key_filter={:?} model={:?} | seeds={} candidates={} ranked={}",
            active.key, active.energy, active.style,
            biases.key, biases.energy, biases.style,
            suggestion_config.reach, roll,
            suggestion_config.key_filter, key_scoring_model,
            seeds.len(), features.len(), ranked.len(),
        );

        let multi_source = entries.iter().map(|((s, _), _)| *s).collect::<HashSet<_>>().len() > 1;
        let w_vocal_tag = if suggestion_config.stem_complement { W_VOCAL_PEN } else { 0.0 };
        let w_other_tag = if suggestion_config.stem_complement { W_OTHER_PEN } else { 0.0 };

        let mut results: Vec<SuggestedTrack> = Vec::with_capacity(ranked.len().min(total_limit));
        for (rank, cs) in ranked.into_iter().enumerate() {
            if rank >= total_limit { break; }
            let ((src_idx, track_id), (track, _)) = &entries[cs.index];
            let feat = &features[cs.index];
            let coplay_w = coplay.get(&(*src_idx, *track_id)).copied().unwrap_or(0.0);

            let mut reason_tags = generate_reason_tags(
                cs.components.transition_type,
                cs.components.style_distance.map(|d| 1.0 - d),
                feat.energy - seed_energy,
                cs.components.vocal_complement, cs.components.other_complement,
                w_vocal_tag, w_other_tag,
            );
            if multi_source {
                let source_name = sources.get(*src_idx).map(|s| s.name.as_str()).unwrap_or("?");
                reason_tags.insert(0, (source_name.to_string(), Some("#808080".to_string())));
            }

            if rank < 10 {
                log::debug!(
                    "[SUGGESTIONS] #{:>2} base={:.3} offset={:+.3} key={:?} nrg={:?} style={:?} gate={:.2} | {}",
                    rank + 1, cs.base, cs.components.offset,
                    cs.components.key_reward, cs.components.energy_reward, cs.components.style_reward,
                    cs.components.balance_scale, track.title,
                );
            }

            let mut components = cs.components;
            components.coplay_score = coplay_w;
            results.push(SuggestedTrack {
                track: track.clone(),
                score: cs.base.clamp(0.0, 1.0),
                reason_tags,
                playlists: Vec::new(),
                is_proven_followup: coplay_w >= 0.3,
                component_scores: emit_components.then_some(components),
            });
        }

        results
    }
}

/// L2-normalise and return.
fn normalized(mut v: Vec<f32>) -> Vec<f32> {
    l2_normalize(&mut v);
    v
}

/// Apply PCA whitening (divide by std^alpha) and L2-normalise.
fn whiten_vec(v: &[f32], scales: &[f32]) -> Vec<f32> {
    let mut w: Vec<f32> = v.iter().zip(scales.iter()).map(|(&x, &s)| x / s).collect();
    l2_normalize(&mut w);
    w
}

/// Score candidates for opener mode: no decks playing, DJ is choosing the first track.
///
/// Scoring is on-the-fly from existing DB data — no re-import needed.
/// Eligible tracks must have a `drop_marker` and at least 8 intro bars.
fn query_opener_suggestions(
    sources: &[DbSource],
    energy_value: Option<f32>,
    total_limit: usize,
    played_paths: &HashSet<String>,
) -> Result<Vec<SuggestedTrack>, String> {
    let intent_intensity = energy_value;
    let mut results: Vec<SuggestedTrack> = Vec::new();

    #[inline]
    fn gauss(x: f32, mu: f32, sigma: f32) -> f32 {
        (-(x - mu).powi(2) / (2.0 * sigma * sigma)).exp()
    }

    for source in sources {
        let tracks = source.db.get_tracks_with_drop_marker()
            .map_err(|e| e.to_string())?;

        let ids: Vec<i64> = tracks.iter().filter_map(|t| t.id).collect();
        let stem_map     = source.db.batch_get_stem_energy(&ids).unwrap_or_default();
        let intensity_map = source.db.batch_get_intensity_scores(&ids).unwrap_or_default();

        for track in &tracks {
            if played_paths.contains(&*track.path.to_string_lossy()) { continue; }
            let Some(id) = track.id else { continue };
            let Some(drop_sample) = track.drop_marker else { continue };
            let Some(bpm) = track.bpm else { continue };
            if bpm < 1.0 { continue; }

            let intro_secs = drop_sample as f32 / crate::types::SAMPLE_RATE as f32;
            let bars_per_sec = bpm as f32 / 240.0;
            let intro_bars = intro_secs * bars_per_sec;
            if intro_bars < 8.0 { continue; }

            let (vocal, drums, _bass, other) = stem_map.get(&id)
                .copied()
                .unwrap_or((0.2, 0.3, 0.25, 0.25));

            let intensity = intensity_map.get(&id).copied().unwrap_or(0.5);

            let long_intro     = (intro_bars / 64.0).min(1.0);
            let other_interest = gauss(other, 0.25, 0.12);
            let vocal_interest = gauss(vocal, 0.15, 0.10);
            // Intensity term only when the Energy slot is assigned.
            let intensity_term = intent_intensity
                .map(|target| 0.15 * (1.0 - (intensity - target).abs().clamp(0.0, 1.0)))
                .unwrap_or(0.0);
            let drums_ok       = 1.0 - drums.clamp(0.0, 1.0);

            let raw = 0.35 * long_intro + 0.20 * other_interest
                    + 0.15 * vocal_interest + 0.15 * drums_ok + intensity_term;
            let score = 1.0 - raw;

            let reason_tags = vec![
                (format!("{:.0}b intro", intro_bars), Some("#3b82f6".to_string())),
            ];
            let mut track_abs = track.clone();
            if !track_abs.path.is_absolute() {
                track_abs.path = source.collection_root.join(&track_abs.path);
            }
            results.push(SuggestedTrack {
                track: track_abs,
                score,
                reason_tags,
                playlists: Vec::new(),
                is_proven_followup: false,
                component_scores: None,
            });
        }
    }

    log::debug!(
        "[SUGGESTIONS] opener mode: {} candidates scored (intent_intensity={:?})",
        results.len(), intent_intensity
    );

    results.sort_by(|a, b| a.score.partial_cmp(&b.score).unwrap_or(std::cmp::Ordering::Equal));
    results.dedup_by(|a, b| {
        a.track.artist.as_deref().unwrap_or("").eq_ignore_ascii_case(
            b.track.artist.as_deref().unwrap_or("")
        ) && a.track.title.eq_ignore_ascii_case(&b.track.title)
    });
    results.truncate(total_limit);
    Ok(results)
}

// ════════════════════════════════════════════════════════════════════════════
// Graph edge types for the suggestion graph view
// ════════════════════════════════════════════════════════════════════════════

/// Edge in the precomputed suggestion graph (in-memory only, not a DB relation).
#[derive(Debug, Clone)]
pub struct GraphEdge {
    pub from_id: i64,
    pub to_id: i64,
    /// Raw HNSW cosine distance
    pub hnsw_distance: f32,
    /// True if a played_after edge also exists between these tracks
    pub is_played_after: bool,
    /// Time-decayed co-play weight (0 if no co-play history)
    pub played_after_weight: f32,
}

/// L2-normalize a vector in-place. No-op for near-zero vectors.
fn l2_normalize(v: &mut Vec<f32>) {
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm > 1e-10 {
        for x in v.iter_mut() {
            *x /= norm;
        }
    }
}

/// Cosine distance between two vectors: 1 - cosine_similarity.
/// Returns 0.0 for identical vectors, 2.0 for opposite vectors.
pub fn cosine_distance_pub(a: &[f32], b: &[f32]) -> f32 {
    cosine_distance(a, b)
}

fn cosine_distance(a: &[f32], b: &[f32]) -> f32 {
    let mut dot = 0.0f32;
    let mut norm_a = 0.0f32;
    let mut norm_b = 0.0f32;
    for i in 0..a.len().min(b.len()) {
        dot += a[i] * b[i];
        norm_a += a[i] * a[i];
        norm_b += b[i] * b[i];
    }
    let denom = (norm_a * norm_b).sqrt();
    if denom < 1e-10 { 1.0 } else { 1.0 - dot / denom }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::config::SuggestionKeyFilter;

    fn key(s: &str) -> Option<MusicalKey> { MusicalKey::parse(s) }

    fn cand(name: &str, k: &str, energy: f32, dist: Option<f32>) -> CandidateFeatures {
        let tk = format!("artist\x00{}", name.to_lowercase());
        CandidateFeatures {
            key: key(k),
            energy,
            style_distance: dist,
            stems: None,
            preferred: false,
            tie_key: format!("{}\x00/music/{}.flac", tk, name),
            track_key: tk,
        }
    }

    fn seed(k: &str) -> SeedFeatures { SeedFeatures { key: key(k), stems: None } }

    fn cfg(filter: SuggestionKeyFilter) -> SuggestionConfig {
        SuggestionConfig::from_display(filter, false, super::super::config::SuggestionTransitionReach::Medium)
    }

    fn rank(
        seeds: &[SeedFeatures],
        cands: &[CandidateFeatures],
        biases: DimensionBiases,
        filter: SuggestionKeyFilter,
        roll: Option<u64>,
    ) -> Vec<CandidateScore> {
        let active = active_dimensions(&biases, seeds.iter().any(|s| s.key.is_some()), true);
        rank_candidates(seeds, 0.5, cands, &biases, active, &cfg(filter), KeyScoringModel::Krumhansl, roll)
    }

    fn base_of(out: &[CandidateScore], cands: &[CandidateFeatures], name: &str) -> f32 {
        let tk = format!("artist\x00{}", name.to_lowercase());
        out.iter().find(|s| cands[s.index].track_key == tk).map(|s| s.base).expect(name)
    }

    fn names(out: &[CandidateScore], cands: &[CandidateFeatures]) -> Vec<String> {
        out.iter().map(|s| cands[s.index].track_key.clone()).collect()
    }

    #[test]
    fn biases_from_slots() {
        use SuggestionDimension::*;
        let b = DimensionBiases::from_slots(&[Key, Off, Style], &[0.0, 0.9, 1.0]);
        assert_eq!(b.key, Some(-1.0));
        assert_eq!(b.energy, None);
        assert_eq!(b.style, Some(1.0));
    }

    #[test]
    fn inactive_energy_has_no_effect() {
        let seeds = [seed("Am")];
        let cands = [cand("a", "Am", 0.1, None), cand("b", "Am", 0.9, None)];
        let biases = DimensionBiases { key: Some(0.0), ..Default::default() };
        let out = rank(&seeds, &cands, biases, SuggestionKeyFilter::Strict, None);
        assert_eq!(base_of(&out, &cands, "a"), base_of(&out, &cands, "b"));
    }

    #[test]
    fn inactive_key_has_no_effect_with_filter_off() {
        let seeds = [seed("Am")];
        let cands = [cand("a", "Am", 0.5, None), cand("b", "D#m", 0.5, None)];
        let biases = DimensionBiases { energy: Some(0.0), ..Default::default() };
        let out = rank(&seeds, &cands, biases, SuggestionKeyFilter::Off, None);
        assert_eq!(base_of(&out, &cands, "a"), base_of(&out, &cands, "b"));
    }

    #[test]
    fn inactive_style_has_no_effect() {
        let seeds = [seed("Am")];
        let cands = [cand("a", "Am", 0.5, Some(0.0)), cand("b", "Am", 0.5, Some(0.9))];
        let biases = DimensionBiases { key: Some(0.0), energy: Some(0.0), style: None };
        let out = rank(&seeds, &cands, biases, SuggestionKeyFilter::Strict, None);
        assert_eq!(base_of(&out, &cands, "a"), base_of(&out, &cands, "b"));
    }

    #[test]
    fn gate_ignores_inactive_dimensions() {
        let seeds = [seed("Am")];
        let cands = [cand("a", "Am", 0.0, None)];
        let biases = DimensionBiases { key: Some(0.0), ..Default::default() };
        let out = rank(&seeds, &cands, biases, SuggestionKeyFilter::Strict, None);
        let c = &out[0].components;
        assert!((c.geo_mean * c.balance_scale - 1.0).abs() < 1e-5, "{} * {}", c.geo_mean, c.balance_scale);
        assert!(c.energy_reward.is_none() && c.style_reward.is_none());
    }

    fn many_candidates() -> Vec<CandidateFeatures> {
        let keys = ["Am", "Em", "Dm", "C", "G", "Bm", "Gm", "F"];
        (0..60).map(|i| {
            let k = keys[i % keys.len()];
            let energy = 0.3 + 0.4 * ((i * 37 % 60) as f32 / 60.0);
            cand(&format!("t{i:02}"), k, energy, Some((i * 13 % 60) as f32 / 60.0))
        }).collect()
    }

    #[test]
    fn same_inputs_same_order_regardless_of_input_order() {
        let seeds = [seed("Am")];
        let cands = many_candidates();
        let biases = DimensionBiases { key: Some(0.2), energy: Some(-0.3), style: Some(0.1) };
        let reference = names(&rank(&seeds, &cands, biases, SuggestionKeyFilter::Relaxed, Some(42)), &cands);
        for run in 0..20 {
            let mut shuffled = cands.clone();
            shuffled.rotate_left(run * 7 % cands.len());
            if run % 2 == 1 { shuffled.reverse(); }
            let out = rank(&seeds, &shuffled, biases, SuggestionKeyFilter::Relaxed, Some(42));
            assert_eq!(names(&out, &shuffled), reference, "run {run}");
        }
    }

    #[test]
    fn fader_moves_keep_offsets() {
        let seeds = [seed("Am")];
        let cands = many_candidates();
        let offsets = |b: DimensionBiases| -> HashMap<String, f32> {
            rank(&seeds, &cands, b, SuggestionKeyFilter::Off, Some(7)).iter()
                .map(|s| (cands[s.index].track_key.clone(), s.components.offset))
                .collect()
        };
        let a = offsets(DimensionBiases { key: Some(0.0), energy: Some(0.0), style: None });
        let b = offsets(DimensionBiases { key: Some(0.8), energy: Some(-0.6), style: None });
        assert_eq!(a, b);
    }

    #[test]
    fn different_roll_reorders_similar_scores() {
        let seeds = [seed("Am")];
        // Identical scores: only the roll separates them.
        let cands: Vec<_> = (0..30).map(|i| cand(&format!("s{i:02}"), "Am", 0.5, None)).collect();
        let biases = DimensionBiases { key: Some(0.0), energy: Some(0.0), style: None };
        let a = names(&rank(&seeds, &cands, biases, SuggestionKeyFilter::Strict, Some(1)), &cands);
        let b = names(&rank(&seeds, &cands, biases, SuggestionKeyFilter::Strict, Some(2)), &cands);
        assert_ne!(a, b);
    }

    #[test]
    fn clearly_better_match_always_wins() {
        let seeds = [seed("Am")];
        let cands = many_candidates();
        let biases = DimensionBiases { key: Some(0.0), energy: Some(0.5), style: Some(-0.5) };
        let plain = rank(&seeds, &cands, biases, SuggestionKeyFilter::Relaxed, None);
        // roll: None → order follows base
        for w in plain.windows(2) {
            assert!(w[0].base >= w[1].base);
        }
        let base: HashMap<String, f32> = plain.iter()
            .map(|s| (cands[s.index].track_key.clone(), s.base)).collect();
        for roll in 0..200u64 {
            let out = rank(&seeds, &cands, biases, SuggestionKeyFilter::Relaxed, Some(roll));
            let pos: HashMap<&str, usize> = out.iter().enumerate()
                .map(|(i, s)| (cands[s.index].track_key.as_str(), i)).collect();
            for (a, ba) in &base {
                for (b, bb) in &base {
                    if ba - bb > 0.30 {
                        assert!(pos[a.as_str()] < pos[b.as_str()], "roll {roll}: {a} ({ba}) vs {b} ({bb})");
                    }
                }
            }
        }
    }

    #[test]
    fn two_decks_prefer_both_seed_keys() {
        let seeds = [seed("Fm"), seed("Cm")];
        let cands = [
            cand("fm", "Fm", 0.5, None), cand("cm", "Cm", 0.5, None),
            cand("bbm", "Bbm", 0.5, None), cand("gm", "Gm", 0.5, None),
            cand("ab", "G#", 0.5, None), cand("eb", "D#", 0.5, None),
        ];
        let biases = DimensionBiases { key: Some(0.0), ..Default::default() };
        let out = rank(&seeds, &cands, biases, SuggestionKeyFilter::Relaxed, None);
        let top: HashSet<String> = names(&out, &cands).into_iter().take(2).collect();
        assert!(top.contains("artist\x00fm") && top.contains("artist\x00cm"), "{top:?}");
    }

    #[test]
    fn candidate_must_fit_every_deck_unless_none_does() {
        let floor = SuggestionKeyFilter::Strict.harmonic_floor();
        let fits = |a: &str, b: &str| base_score(classify_transition(&key(a).unwrap(), &key(b).unwrap())) >= floor;
        let seeds = [seed("Am"), seed("Em")];
        let all_keys = ["Am", "Em", "Dm", "Bm", "C", "G", "F", "D", "F#m", "Gm", "C#m", "A#"];
        let cands: Vec<_> = all_keys.iter().map(|k| cand(k, k, 0.5, None)).collect();
        let biases = DimensionBiases { key: Some(0.0), ..Default::default() };
        let out = rank(&seeds, &cands, biases, SuggestionKeyFilter::Strict, None);
        assert!(!out.is_empty());
        let returned: HashSet<String> = names(&out, &cands).into_iter().collect();
        let mut one_deck_only = 0;
        for k in all_keys {
            let both = fits("Am", k) && fits("Em", k);
            let either = fits("Am", k) || fits("Em", k);
            assert_eq!(returned.contains(&format!("artist\x00{}", k.to_lowercase())), both, "{k}");
            if either && !both { one_deck_only += 1; }
        }
        assert!(one_deck_only > 0, "test needs a one-deck-only candidate");

        // No candidate fits both decks → fall back to fitting at least one.
        let seeds = [seed("Am"), seed("D#m")];
        let only_one: Vec<_> = ["Am", "Em", "D#m", "A#m"].iter()
            .filter(|k| fits("Am", k) != fits("D#m", k))
            .map(|k| cand(k, k, 0.5, None)).collect();
        assert!(!only_one.is_empty());
        let out = rank(&seeds, &only_one, biases, SuggestionKeyFilter::Strict, None);
        assert_eq!(out.len(), only_one.len());
    }

    #[test]
    fn all_slots_off_uses_key_filter_and_roll_only() {
        let seeds = [seed("Am")];
        let cands = [
            cand("a", "Am", 0.1, Some(0.0)),
            cand("b", "Am", 0.9, Some(0.9)),
            cand("c", "C", 0.5, Some(0.5)),
            cand("tritone", "D#m", 0.5, Some(0.1)),
        ];
        let biases = DimensionBiases::default();
        let out = rank(&seeds, &cands, biases, SuggestionKeyFilter::Strict, Some(99));
        assert!(!names(&out, &cands).contains(&"artist\x00tritone".to_string()));
        for s in &out {
            assert_eq!(s.base, 0.0);
            assert_eq!(s.rank_value, roll_offset(Some(99), &cands[s.index].track_key));
        }
        for w in out.windows(2) { assert!(w[0].rank_value >= w[1].rank_value); }
    }

    #[test]
    fn no_seed_key_skips_key_dimension_and_filter() {
        let seeds = [SeedFeatures { key: None, stems: None }];
        let cands = [cand("a", "Am", 0.5, None), cand("b", "D#m", 0.5, None)];
        let biases = DimensionBiases { key: Some(0.0), ..Default::default() };
        let out = rank(&seeds, &cands, biases, SuggestionKeyFilter::Strict, None);
        assert_eq!(out.len(), 2);
        assert!(out.iter().all(|s| s.components.key_reward.is_none()));
    }

    #[test]
    fn style_active_excludes_candidates_without_vector() {
        let seeds = [seed("Am")];
        let cands = [cand("a", "Am", 0.5, Some(0.1)), cand("novec", "Am", 0.5, None)];
        let with_style = DimensionBiases { style: Some(0.0), ..Default::default() };
        assert_eq!(rank(&seeds, &cands, with_style, SuggestionKeyFilter::Strict, None).len(), 1);
        let without = DimensionBiases { key: Some(0.0), ..Default::default() };
        assert_eq!(rank(&seeds, &cands, without, SuggestionKeyFilter::Strict, None).len(), 2);
    }

    #[test]
    fn roll_unit_is_fixed_and_bounded() {
        assert_eq!(roll_unit(1, "a\x00b"), roll_unit(1, "a\x00b"));
        assert_ne!(roll_unit(1, "a\x00b"), roll_unit(2, "a\x00b"));
        for r in 0..1000u64 {
            let u = roll_unit(r, "artist\x00title");
            assert!((-1.0..=1.0).contains(&u));
        }
    }

    // ── Database pipeline ──

    fn test_db() -> (tempfile::TempDir, Arc<DatabaseService>, Vec<String>) {
        let dir = tempfile::TempDir::new().unwrap();
        let db = DatabaseService::in_memory(dir.path()).unwrap();
        let mut paths = Vec::new();
        for (i, (title, k, pca)) in [
            ("seed", "Am", Some(vec![1.0f32, 0.0, 0.0])),
            ("near", "Am", Some(vec![0.9, 0.1, 0.0])),
            ("far", "Am", Some(vec![0.0, 1.0, 0.0])),
            ("novec", "Am", None),
        ].into_iter().enumerate() {
            let path = dir.path().join(format!("{title}.flac"));
            std::fs::write(&path, b"x").unwrap();
            let mut t = Track::new(path.clone(), title);
            t.artist = Some(format!("artist{i}"));
            t.key = Some(k.to_string());
            let id = db.save_track(&t).unwrap();
            if let Some(v) = pca { db.store_pca_embedding(id, &v).unwrap(); }
            paths.push(path.to_string_lossy().to_string());
        }
        (dir, db, paths)
    }

    fn run_query(db: &Arc<DatabaseService>, root: &std::path::Path, seed: &str, biases: DimensionBiases, roll: Option<u64>, emit: bool) -> Vec<SuggestedTrack> {
        let sources = vec![DbSource { db: db.clone(), collection_root: root.to_path_buf(), name: "Local".into() }];
        query_suggestions(
            &sources, vec![seed.to_string()], biases, roll, KeyScoringModel::Krumhansl,
            cfg(SuggestionKeyFilter::Strict), 10_000, 100, &HashSet::new(), None, None, emit,
        ).unwrap()
    }

    #[test]
    fn one_pool_gives_the_same_lists_as_separate_queries() {
        let (dir, db, paths) = test_db();
        let sources = vec![DbSource { db: db.clone(), collection_root: dir.path().to_path_buf(), name: "Local".into() }];
        let biases = DimensionBiases { key: Some(0.3), energy: Some(-0.2), style: Some(0.5) };
        let (played, playlist) = (HashSet::new(), HashSet::from([paths[2].clone()]));
        let config = cfg(SuggestionKeyFilter::Strict);
        let pool = SuggestionPool::load(&sources, &paths[..1], biases, KeyScoringModel::Krumhansl, config, &played).unwrap();
        let list = |v: Vec<SuggestedTrack>| v.into_iter().map(|s| (s.track.title, s.score)).collect::<Vec<_>>();
        for (preferred, filter) in [
            (Some(&playlist), CandidateFilter::Include(&playlist)),
            (None, CandidateFilter::Exclude(&playlist)),
        ] {
            let filter_again = match filter {
                CandidateFilter::Include(p) => CandidateFilter::Include(p),
                CandidateFilter::Exclude(p) => CandidateFilter::Exclude(p),
            };
            let separate = query_suggestions(
                &sources, paths[..1].to_vec(), biases, Some(7), KeyScoringModel::Krumhansl, config,
                10_000, 100, &played, preferred, Some(filter_again), false,
            ).unwrap();
            assert_eq!(separate.len(), 1);
            assert_eq!(list(pool.suggest(Some(7), 100, preferred, Some(filter), false)), list(separate));
        }
    }

    #[test]
    fn track_without_vector_appears_when_style_inactive() {
        let (dir, db, paths) = test_db();
        let titles = |v: &[SuggestedTrack]| v.iter().map(|s| s.track.title.clone()).collect::<Vec<_>>();
        let no_style = run_query(&db, dir.path(), &paths[0], DimensionBiases { key: Some(0.0), ..Default::default() }, None, false);
        assert!(titles(&no_style).contains(&"novec".to_string()), "{:?}", titles(&no_style));
        let style = run_query(&db, dir.path(), &paths[0], DimensionBiases { style: Some(-1.0), ..Default::default() }, None, false);
        let t = titles(&style);
        assert!(!t.contains(&"novec".to_string()), "{t:?}");
        assert_eq!(t.first().map(String::as_str), Some("near"), "{t:?}");
    }

    #[test]
    fn score_does_not_depend_on_roll_or_components() {
        let (dir, db, paths) = test_db();
        let biases = DimensionBiases { key: Some(0.3), energy: Some(-0.2), style: Some(0.5) };
        let graph = run_query(&db, dir.path(), &paths[0], biases, None, true);
        let player = run_query(&db, dir.path(), &paths[0], biases, Some(12345), false);
        let g: HashMap<String, f32> = graph.iter().map(|s| (s.track.title.clone(), s.score)).collect();
        assert_eq!(g.len(), player.len());
        for s in &player { assert_eq!(g[&s.track.title], s.score, "{}", s.track.title); }
    }
}
