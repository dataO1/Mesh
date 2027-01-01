//! Browser and USB message handler
//!
//! Handles collection browser navigation, track selection, and USB device events.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use iced::Task;

use mesh_core::playlist::NodeId;
use mesh_core::usb::UsbMessage as UsbMsg;
use mesh_widgets::{parse_hex_color, scroll_to_centered_selection, TrackRow, TrackTag};
use mesh_core::types::PlayState;
use mesh_core::suggestions::config::SuggestionDimension;
use mesh_core::suggestions::query::DimensionBiases;
use crate::history::SuggestionContext;
use crate::suggestions::{query_suggestions, SuggestionPool, DbSource, SplitSuggestions, SuggestedTrack};
use crate::ui::app::MeshApp;
use crate::ui::collection_browser::CollectionBrowserMessage;
use crate::ui::message::Message;
use crate::ui::seed_tracker::{silence_window, DeckObservation};

/// Handle collection browser messages
pub fn handle_browser(app: &mut MeshApp, browser_msg: CollectionBrowserMessage) -> Task<Message> {
    // Intercept suggestion messages before delegating to browser state
    match &browser_msg {
        CollectionBrowserMessage::ToggleSuggestions => {
            let was_enabled = app.collection_browser.is_suggestions_enabled();
            app.collection_browser.set_suggestions_enabled(!was_enabled);
            if !was_enabled {
                // Just turned on — bring the active set up to date, then query if seeds available
                refresh_seed_tracker(app);
                if app.seed_tracker.active_paths().is_empty() {
                    log::info!("Suggestions enabled but no active seeds (need playing deck with volume > 0)");
                    app.collection_browser.set_suggestion_loading(false);
                } else {
                    app.collection_browser.set_suggestion_loading(true);
                    return trigger_suggestion_query(app);
                }
            }
            return Task::none();
        }
        CollectionBrowserMessage::RefreshSuggestions => {
            if app.collection_browser.is_suggestions_enabled() {
                if !app.seed_tracker.active_paths().is_empty() {
                    app.collection_browser.set_suggestion_loading(true);
                    return trigger_suggestion_query(app);
                }
            }
            return Task::none();
        }
        CollectionBrowserMessage::WeightsChanged(_) | CollectionBrowserMessage::ToggleWeightTuner => {
            // Weight tuning only available in mesh-cue
            return Task::none();
        }
        CollectionBrowserMessage::SetSuggestionSlot(slot, value) => {
            return set_suggestion_slot(app, *slot, *value);
        }
        CollectionBrowserMessage::OpenSearch => {
            let current = app.collection_browser.browser.table_state.search_query.clone();
            app.keyboard.open("Search tracks...", false);
            app.keyboard.text = current; // pre-fill with existing query
            app.keyboard_for_search = true;
            return Task::none();
        }
        _ => {}
    }

    // Check if this is a scroll message (for auto-scroll after)
    let is_scroll = matches!(browser_msg, CollectionBrowserMessage::ScrollBy(_));

    // Handle collection browser message and check if we need to load a track
    if let Some((deck_idx, path)) = app.collection_browser.handle_message(browser_msg) {
        let path_str = path.to_string_lossy().to_string();
        // If track came from the suggestion panel, capture suggestion metadata
        let suggestion_ctx = app.collection_browser.get_suggestion_context(&path_str);
        return app.update(Message::LoadTrack(deck_idx, path_str, suggestion_ctx));
    }

    // Sync domain layer with collection browser's active storage.
    // Note: load_track_metadata() resolves the correct database from the track
    // path itself, so this sync is not required for metadata correctness. But it
    // keeps active_storage in sync for other consumers (e.g. active_collection_path).
    if let Some((usb_idx, collection_path)) = app.collection_browser.get_active_usb_info() {
        // Always call switch_to_usb — it handles same-stick no-ops internally,
        // and we need it to fire for USB→USB switches (different sticks).
        if let Err(e) = app.domain.switch_to_usb(usb_idx, &collection_path) {
            log::error!("Failed to switch domain to USB: {}", e);
        }
    } else if app.domain.is_browsing_usb() {
        app.domain.switch_to_local();
    }

    // If it was a scroll, create a Task to auto-scroll the track list —
    // or the playlist tree when no track list is active (folder navigation).
    // Without this the encoder walks the selection out of the visible range,
    // and embedded devices have no mouse to bring it back.
    if is_scroll {
        if let Some(selected_idx) = app.collection_browser.get_selected_index() {
            let total_tracks = app.collection_browser.track_count();
            // Assumes ~280px visible height (10 rows at 28px each)
            let visible_height = 280.0;
            return scroll_to_centered_selection(selected_idx, total_tracks, visible_height);
        } else if let Some((node_idx, total_nodes)) = app.collection_browser.get_tree_scroll_info() {
            let visible_height = 280.0;
            return mesh_widgets::scroll_to_centered_tree_selection(node_idx, total_nodes, visible_height);
        }
    }

    Task::none()
}

/// Handle USB device messages
pub fn handle_usb(app: &mut MeshApp, usb_msg: UsbMsg) -> Task<Message> {
    match usb_msg {
        UsbMsg::DevicesRefreshed(devices) => {
            log::info!("USB: {} devices detected", devices.len());
            let has_usb = devices.iter().any(|d| d.mount_point.is_some() && d.has_mesh_collection);
            app.collection_browser.update_usb_devices(devices.clone());
            // Initialize storages for mounted devices and trigger metadata preload
            for device in &devices {
                if device.mount_point.is_some() && device.has_mesh_collection {
                    app.collection_browser.init_usb_storage(device);
                    // Register USB database as history write target
                    register_usb_history_target(app, &device.device_path);
                    // Trigger background metadata preload for instant browsing
                    let _ = app.domain.send_usb_command(
                        mesh_core::usb::UsbCommand::PreloadMetadata {
                            device_path: device.device_path.clone(),
                        }
                    );
                }
            }
            // Rebuild graph to include USB sources if any were found
            if has_usb {
                return Task::done(Message::RebuildGraph);
            }
        }
        UsbMsg::DeviceConnected(device) => {
            app.collection_browser.add_usb_device(device.clone());
            if device.mount_point.is_some() && device.has_mesh_collection {
                app.collection_browser.init_usb_storage(&device);
                // Register USB database as history write target
                register_usb_history_target(app, &device.device_path);
                // Trigger background metadata preload for instant browsing
                let _ = app.domain.send_usb_command(
                    mesh_core::usb::UsbCommand::PreloadMetadata {
                        device_path: device.device_path.clone(),
                    }
                );
            }
            app.status = format!("USB: {} connected", device.label);
            // Rebuild graph to include the new USB source
            return Task::done(Message::RebuildGraph);
        }
        UsbMsg::DeviceDisconnected { device_path } => {
            // Clear cached database for this USB device
            let collection_root = device_path.join("mesh-collection");
            mesh_core::usb::cache::clear_usb_database(&collection_root);

            // Remove USB database from history write targets
            app.history.remove_write_target(&collection_root);

            app.collection_browser.remove_usb_device(&device_path);
            super::fx::stick_removed(app);
            app.status = "USB: Device disconnected".to_string();
            // Rebuild graph without the removed source
            return Task::done(Message::RebuildGraph);
        }
        UsbMsg::MountComplete { result } => {
            match result {
                Ok(device) => {
                    // Update device in browser and init storage if it has mesh collection
                    app.collection_browser.add_usb_device(device.clone());
                    if device.has_mesh_collection {
                        app.collection_browser.init_usb_storage(&device);
                        // Register USB database as history write target
                        register_usb_history_target(app, &device.device_path);
                        // Trigger background metadata preload for instant browsing
                        let _ = app.domain.send_usb_command(
                            mesh_core::usb::UsbCommand::PreloadMetadata {
                                device_path: device.device_path.clone(),
                            }
                        );
                    }
                }
                Err(e) => {
                    log::warn!("USB mount failed: {}", e);
                }
            }
        }
        UsbMsg::MetadataPreloaded { device_path, metadata } => {
            // Metadata now comes from USB's mesh.db, no caching needed
            log::debug!("USB: Metadata preload complete for {} ({} tracks)",
                device_path.display(), metadata.len());
        }
        UsbMsg::MetadataPreloadProgress { device_path, loaded, total } => {
            log::debug!("USB: Preloading metadata {}/{} from {}",
                loaded, total, device_path.display());
        }
        _ => {
            // Ignore export-related messages in mesh-player (read-only)
        }
    }
    Task::none()
}

/// Handle the result of a background suggestion query.
///
/// Converts `SplitSuggestions` into `Vec<TrackRow<NodeId>>` with:
/// - Playlist suggestions first (blue playlist-name tag, no row tint)
/// - Global suggestions second (tinted background row, no playlist tag)
pub fn handle_suggestions_ready(
    app: &mut MeshApp,
    query: u64,
    result: Arc<Result<SplitSuggestions, String>>,
) -> Task<Message> {
    if query != app.suggestion_query {
        return Task::none(); // A newer one is on its way
    }
    match result.as_ref() {
        Ok(split) => {
            let capacity = split.playlist_suggestions.len() + split.global_suggestions.len();
            let mut tracks = Vec::with_capacity(capacity);
            let mut paths = HashMap::new();
            let mut contexts = HashMap::new();
            let energy_direction = app.collection_browser.energy_slot_value();

            // Playlist suggestions — prepend per-track playlist pills, no row tint
            for (i, s) in split.playlist_suggestions.iter().enumerate() {
                let reason_tags = prepend_playlist_pills(s);
                let row = suggestion_to_row(s, i, reason_tags, false, energy_direction, &mut paths, &mut contexts);
                tracks.push(row);
            }

            // Global suggestions — same per-track playlist pills, visually tinted row
            let has_playlist_section = !split.playlist_suggestions.is_empty();
            let offset = split.playlist_suggestions.len();
            for (i, s) in split.global_suggestions.iter().enumerate() {
                let reason_tags = prepend_playlist_pills(s);
                let row = suggestion_to_row(s, offset + i, reason_tags, has_playlist_section, energy_direction, &mut paths, &mut contexts);
                tracks.push(row);
            }

            log::info!("Suggestions ready: {} playlist + {} global",
                split.playlist_suggestions.len(), split.global_suggestions.len());
            app.collection_browser.apply_suggestion_results(tracks, paths, contexts);

            // Update graph highlighting with suggestion data
            // Resolve seed track IDs via DB path lookup (before mutable graph borrow),
            // only when there is a graph: this is the UI thread
            let seed_paths_for_graph = app.seed_tracker.active_paths();
            let db = app.collection_browser.db_service_arc();
            let has_graph = app.collection_browser.canvas_state.graph.is_some();
            let seed_ids: Vec<i64> = seed_paths_for_graph.iter()
                .filter(|_| has_graph)
                .filter_map(|p| {
                    db.get_track_by_path(p).ok().flatten().and_then(|t| t.id)
                })
                .collect();

            if let Some(ref mut graph) = app.collection_browser.canvas_state.graph {
                graph.suggestion_ids.clear();
                graph.suggestion_scores.clear();
                graph.suggestion_edges.clear();

                // Collect top-30 suggestion IDs and scores
                let all_suggestions: Vec<&SuggestedTrack> = split.playlist_suggestions.iter()
                    .chain(split.global_suggestions.iter())
                    .collect();

                for s in all_suggestions.iter().take(30) {
                    if let Some(id) = s.track.id {
                        graph.suggestion_ids.insert(id);
                        graph.suggestion_scores.insert(id, s.score);
                        // Build edges from each seed to this suggestion
                        for &seed_id in &seed_ids {
                            graph.suggestion_edges.push((seed_id, id, s.score));
                        }
                    }
                }

                // Update seed stack — include all active seeds (multiple playing decks)
                if !seed_ids.is_empty() {
                    graph.seed_stack = seed_ids.clone();
                    graph.seed_position = 0;
                }

                graph.clear_caches();
            }
        }
        Err(e) => {
            log::warn!("Suggestion query failed: {}", e);
            app.collection_browser.set_suggestion_loading(false);
            app.status = format!("Suggestions: {}", e);
        }
    }
    Task::none()
}

/// Build reason tags for a suggestion, prepending a blue pill for each playlist the track belongs to.
fn prepend_playlist_pills(s: &SuggestedTrack) -> Vec<(String, Option<String>)> {
    let mut tags = s.reason_tags.clone();
    // Insert playlist pills at the front (in order)
    for (i, name) in s.playlists.iter().enumerate() {
        tags.insert(i, (name.clone(), Some(mesh_core::suggestions::scoring::TAG_COLOR_SOURCE.to_string())));
    }
    tags
}

/// Convert a `SuggestedTrack` into a `TrackRow<NodeId>`, populating the path and context maps.
fn suggestion_to_row(
    s: &SuggestedTrack,
    idx: usize,
    reason_tags: Vec<(String, Option<String>)>,
    is_global: bool,
    energy_direction: Option<f32>,
    paths: &mut HashMap<NodeId, PathBuf>,
    contexts: &mut HashMap<String, SuggestionContext>,
) -> TrackRow<NodeId> {
    let track = &s.track;
    let node_id = NodeId(format!("suggestion:{}", track.id.unwrap_or(idx as i64)));
    let mut row = TrackRow::new(node_id.clone(), track.title.clone(), idx as i32);
    if let Some(ref artist) = track.artist { row = row.with_artist(artist.clone()); }
    if let Some(bpm) = track.bpm { row = row.with_bpm(bpm); }
    if let Some(ref key) = track.key { row = row.with_key(key.clone()); }
    row = row.with_duration(track.duration_seconds);
    if let Some(lufs) = track.lufs { row = row.with_lufs(lufs); }

    if !reason_tags.is_empty() {
        let tags: Vec<TrackTag> = reason_tags.iter().map(|(label, color)| {
            let mut tag = TrackTag::new(label);
            if let Some(hex) = color {
                if let Some(c) = parse_hex_color(hex) { tag = tag.with_color(c); }
            }
            tag
        }).collect();
        row = row.with_tags(tags);
    }

    row.final_score = Some(s.score);
    if is_global { row = row.with_global_suggestion(true); }
    if s.is_proven_followup { row = row.with_proven_followup(true); }

    let track_path_str = track.path.to_string_lossy().to_string();
    row.track_path = Some(track_path_str.clone());
    contexts.insert(track_path_str, SuggestionContext {
        score: s.score,
        reason_tags: s.reason_tags.clone(),
        energy_direction,
    });
    paths.insert(node_id, track.path.clone());
    row
}

/// Set a suggestion slot fader value (from the browser header or a hardware control).
///
/// Moving an assigned slot switches suggestions on and queries after a 300 ms
/// trailing-edge debounce. Moving a slot set to Off only stores the value.
pub fn set_suggestion_slot(app: &mut MeshApp, slot: usize, value: f32) -> Task<Message> {
    let changed = app.collection_browser.set_slot_value(slot, value);
    let assigned = app.collection_browser.suggestion_slots()
        .get(slot)
        .map_or(false, |d| *d != SuggestionDimension::Off);
    if !assigned {
        return Task::none();
    }
    if !app.collection_browser.is_suggestions_enabled() {
        app.collection_browser.set_suggestions_enabled(true);
    }
    if changed {
        // Trailing-edge debounce: bump generation and start a timer.
        // Only the last timer (matching current gen) will fire the query.
        app.slot_debounce_gen = app.slot_debounce_gen.wrapping_add(1);
        let gen = app.slot_debounce_gen;
        app.collection_browser.set_suggestion_loading(true);
        return Task::perform(
            async move { tokio::time::sleep(std::time::Duration::from_millis(300)).await },
            move |_| Message::CheckSlotDebounce(gen),
        );
    }
    Task::none()
}

/// Draw a new random roll for the suggestion offset.
pub fn new_suggestion_roll() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0),
    );
    h.finish()
}

/// Feed the current deck states into the seed tracker. When the active set
/// changes, a new roll is drawn. Returns true when the set changed.
pub fn refresh_seed_tracker(app: &mut MeshApp) -> bool {
    let paths: [Option<String>; 4] =
        std::array::from_fn(|i| app.deck_views[i].loaded_track_path().map(String::from));
    let obs: [DeckObservation<'_>; 4] = std::array::from_fn(|i| DeckObservation {
        playing: app.deck_views[i].play_state() == PlayState::Playing,
        volume: app.mixer_view.channel_volume(i),
        track: paths[i].as_deref(),
    });
    let window = silence_window(app.domain.global_bpm());
    let changed = app.seed_tracker.update(&obs, std::time::Instant::now(), window);
    if changed {
        app.suggestion_roll = new_suggestion_roll();
        log::info!(
            "[SUGGESTIONS] active seeds changed → {:?} (new roll {})",
            app.seed_tracker.active_paths(), app.suggestion_roll,
        );
    }
    changed
}

/// Record a channel volume crossing 0 for the seed tracker. When the volume
/// reaches 0, starts the 16-bar silence timer for that deck.
pub fn note_seed_volume(app: &mut MeshApp, deck: usize, silent: bool) -> Task<Message> {
    let now = std::time::Instant::now();
    let gen = app.seed_tracker.note_volume(deck, silent, now);
    if !silent {
        return Task::none();
    }
    schedule_silence_check(deck, gen, silence_window(app.domain.global_bpm()))
}

fn schedule_silence_check(deck: usize, gen: u64, after: std::time::Duration) -> Task<Message> {
    Task::perform(
        async move { tokio::time::sleep(after + std::time::Duration::from_millis(20)).await },
        move |_| Message::CheckSeedSilence(deck, gen),
    )
}

/// Handle `CheckSeedSilence`: re-check the active set when a deck's silence
/// timer fires. Outdated timers (volume came back in between) are ignored.
/// If the BPM dropped meanwhile and the window is not over yet, re-arms.
pub fn check_seed_silence(app: &mut MeshApp, deck: usize, gen: u64) -> Task<Message> {
    if gen != app.seed_tracker.silence_gen(deck) {
        return Task::none();
    }
    let window = silence_window(app.domain.global_bpm());
    if let Some(remaining) = app.seed_tracker.silence_remaining(deck, std::time::Instant::now(), window) {
        if !remaining.is_zero() {
            return schedule_silence_check(deck, gen, remaining);
        }
    }
    check_suggestion_seeds(app)
}

/// Build and dispatch a background suggestion query from the active seeds.
///
/// When no deck is active, delegates to opener mode which scores candidates
/// on-the-fly by intro quality.
pub fn trigger_suggestion_query(app: &mut MeshApp) -> Task<Message> {
    let seed_paths = app.seed_tracker.active_paths();
    let slots = app.collection_browser.suggestion_slots();
    let values = app.collection_browser.slot_values();
    let biases = DimensionBiases::from_slots(&slots, &values);
    let roll = Some(app.suggestion_roll);

    // Collect all available database sources: local collection + all mounted USBs
    let mut sources = vec![DbSource {
        db: app.domain.local_db_arc(),
        collection_root: app.domain.local_collection_path().to_path_buf(),
        name: "Local".to_string(),
    }];
    for (_, usb_storage) in &app.collection_browser.usb_storages {
        if let Some(db) = usb_storage.db() {
            sources.push(DbSource {
                db: db.clone(),
                collection_root: usb_storage.collection_root().clone(),
                name: usb_storage.device().label.clone(),
            });
        }
    }

    let key_model = app.config.display.key_scoring_model;
    let played = app.history.played_paths().clone();

    let suggestion_config = crate::suggestions::SuggestionConfig::from_display(
        app.config.display.suggestion_key_filter,
        app.config.display.suggestion_stem_complement,
        app.config.display.suggestion_transition_reach,
    );
    // Snapshot current playlist context for the split logic
    let playlist_paths = app.collection_browser.playlist_track_paths().map(|(p, _)| p);
    let playlist_split = app.config.display.suggestion_playlist_split;

    app.suggestion_query = app.suggestion_query.wrapping_add(1);
    let query = app.suggestion_query;

    let work = move || -> Result<SplitSuggestions, String> {
        use mesh_core::suggestions::query::CandidateFilter;
        let _running = mesh_core::activity::begin(mesh_core::activity::Activity::Suggestions);

        // Run two separate scoring passes when playlist split is enabled:
        // one restricted to the playlist's tracks (so the playlist bucket
        // shows the best of those 26-ish tracks), and one excluding them
        // (so the global bucket shows the best of the rest). This avoids
        // the broken post-filter behaviour where the geometric-mean
        // scoring would crush playlist tracks against the full library
        // and leave the playlist bucket nearly empty. The library is read
        // once for both.
        //
        // When playlist_split is off (or no playlist context or deck is active),
        // we run a single unfiltered pass and put everything in the
        // global bucket.
        const PLAYLIST_LIMIT: usize = 15;
        const GLOBAL_LIMIT: usize = 35;

        let split_paths = playlist_paths.as_ref().filter(|p| playlist_split && !p.is_empty());
        let (mut playlist_suggestions, mut global_suggestions) =
            if let (Some(pl_paths), false) = (split_paths, seed_paths.is_empty()) {
                let pool = SuggestionPool::load(
                    &sources, &seed_paths, biases, key_model, suggestion_config, &played,
                );
                pool.map_or_else(Default::default, |pool| (
                    pool.suggest(roll, PLAYLIST_LIMIT, Some(pl_paths), Some(CandidateFilter::Include(pl_paths)), false),
                    pool.suggest(roll, GLOBAL_LIMIT, None, Some(CandidateFilter::Exclude(pl_paths)), false),
                ))
            } else {
                let global = query_suggestions(
                    &sources, seed_paths, biases, roll, key_model,
                    suggestion_config, 10_000, GLOBAL_LIMIT + PLAYLIST_LIMIT, &played,
                    playlist_paths.as_ref(),
                    None,
                    false,
                )?;
                (Vec::new(), global)
            };

        // Attach per-track playlist memberships.
        //
        // Fetch each source's memberships once (1 query per source).
        // First pass: claim suggestions whose path lives under a source's
        // collection_root and that source has memberships for the id.
        // Second pass (fallback): for any suggestion still without
        // memberships, look it up by id across all sources and take the
        // first match. Needed because the path-filter alone fails on some
        // setups (e.g., USB-only embedded mode) where path canonicalisation
        // between query_suggestions and this loop diverges in subtle ways.
        // Cross-source ID collisions are essentially nonexistent in
        // practice (track ids are timestamp/hash-based, not autoincrement),
        // so the fallback is safe.
        let source_memberships: Vec<HashMap<i64, Vec<String>>> = sources.iter()
            .map(|src| match src.db.get_all_playlist_memberships() {
                Ok(m) => m,
                Err(e) => {
                    log::warn!("Failed to load playlist memberships from '{}': {}", src.name, e);
                    HashMap::new()
                }
            })
            .collect();

        let attach = |suggestions: &mut Vec<SuggestedTrack>| {
            for s in suggestions.iter_mut() {
                let Some(id) = s.track.id else { continue };
                let mut matched = false;
                for (idx, src) in sources.iter().enumerate() {
                    if s.track.path.starts_with(&src.collection_root) {
                        if let Some(names) = source_memberships[idx].get(&id) {
                            s.playlists = names.clone();
                            matched = true;
                            break;
                        }
                    }
                }
                if !matched {
                    for mems in &source_memberships {
                        if let Some(names) = mems.get(&id) {
                            s.playlists = names.clone();
                            break;
                        }
                    }
                }
            }
        };
        attach(&mut playlist_suggestions);
        attach(&mut global_suggestions);

        Ok(SplitSuggestions { playlist_suggestions, global_suggestions })
    };

    // On its own thread, away from the UI and the audio
    Task::perform(
        async move {
            let (tx, rx) = tokio::sync::oneshot::channel();
            std::thread::Builder::new()
                .name("suggestions".into())
                .spawn(move || {
                    mesh_core::rt::setup_query_thread();
                    let _ = tx.send(work());
                })
                .map_err(|e| e.to_string())?;
            rx.await.unwrap_or_else(|_| Err("the query stopped early".into()))
        },
        move |result| Message::SuggestionsReady(query, Arc::new(result)),
    )
}

/// Handle `ScheduleSuggestionRefresh`: start debounce timer if not already pending.
///
/// Called from event handlers (play/pause, volume threshold, track load) when the
/// active seed set may have changed. Only one timer runs at a time — if a refresh
/// is already pending, additional events are coalesced into the same window.
/// Runs even while suggestions are off, so the active set (and its roll) stays current.
pub fn schedule_suggestion_refresh(app: &mut MeshApp) -> Task<Message> {
    if app.suggestion_refresh_pending {
        return Task::none();
    }
    app.suggestion_refresh_pending = true;
    Task::perform(
        async { tokio::time::sleep(std::time::Duration::from_secs(1)).await },
        |_| Message::CheckSuggestionSeeds,
    )
}

/// Handle `CheckSuggestionSeeds`: debounce timer expired, update the active
/// set and re-query only if it changed.
pub fn check_suggestion_seeds(app: &mut MeshApp) -> Task<Message> {
    app.suggestion_refresh_pending = false;

    let changed = refresh_seed_tracker(app);
    if changed && app.collection_browser.is_suggestions_enabled() {
        app.collection_browser.set_suggestion_loading(true);
        trigger_suggestion_query(app)
    } else {
        Task::none()
    }
}

/// Handle `CheckSlotDebounce`: trailing-edge debounce for the suggestion slot faders.
///
/// Each fader movement bumps a generation counter and starts a 300ms timer carrying
/// that generation. When the timer fires, if no newer movement has occurred (gen matches),
/// the fader has stopped — fire the suggestion query.
pub fn check_slot_debounce(app: &mut MeshApp, gen: u64) -> Task<Message> {
    if gen != app.slot_debounce_gen {
        // A newer movement happened — this timer is stale, ignore it
        return Task::none();
    }

    if !app.collection_browser.is_suggestions_enabled() {
        app.collection_browser.set_suggestion_loading(false);
        return Task::none();
    }

    trigger_suggestion_query(app)
}

/// Register a USB device's database as a history write target.
///
/// Looks up the USB storage by device path, and if it has a DB, adds it
/// as a write target so session history is persisted to the USB stick.
fn register_usb_history_target(app: &mut MeshApp, device_path: &PathBuf) {
    if let Some((_, usb_storage)) = app.collection_browser.usb_storages
        .iter()
        .find(|(path, _)| path == device_path)
    {
        let collection = usb_storage.collection_root().clone();
        if let Some(db) = usb_storage.db() {
            app.history.add_write_target(
                db.clone(),
                usb_storage.collection_root().clone(),
            );
        }
        super::fx::use_stick(app, &collection);
    }
}
