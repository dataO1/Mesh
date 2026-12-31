//! USB Export modal UI
//!
//! Provides a modal dialog for exporting playlists to USB devices.
//! Shows detected devices, playlist selection with hierarchical tree, sync progress, and export controls.

use super::app::Message;
use super::state::export::{ExportPhase, ExportState};
use iced::widget::{
    button, checkbox, column, container, pick_list, progress_bar, row, rule,
    scrollable, text, text_input, Space,
};
use iced::{Alignment, Element, Length};
use mesh_core::playlist::NodeId;
use mesh_widgets::sz;
use mesh_widgets::TreeNode;

/// Render the export modal content
pub fn view(state: &ExportState, playlist_tree: Vec<TreeNode<NodeId>>) -> Element<'static, Message> {
    let title = text("Export to USB").size(sz(24.0));
    let close_btn = button(text("×").size(sz(20.0)))
        .on_press(Message::CloseExport)
        .style(button::secondary);

    let header = row![title, Space::new().width(Length::Fill), close_btn]
        .align_y(Alignment::Center)
        .width(Length::Fill);

    // Content depends on current phase
    let content: Element<Message> = match &state.phase {
        ExportPhase::SelectDevice => view_device_selection(state, &playlist_tree),
        ExportPhase::Mounting { device_label } => view_mounting(device_label),
        ExportPhase::ScanningUsb => view_scanning_usb(),
        ExportPhase::BuildingSyncPlan {
            files_scanned,
            total_files,
        } => view_building_plan(*files_scanned, *total_files),
        ExportPhase::ReadyToSync { plan } => view_ready_to_sync(state, &playlist_tree, plan),
        ExportPhase::Exporting {
            current_track,
            tracks_complete,
            bytes_complete,
            total_tracks,
            total_bytes,
            start_time,
        } => view_exporting(
            current_track,
            *tracks_complete,
            *bytes_complete,
            *total_tracks,
            *total_bytes,
            start_time,
        ),
        ExportPhase::UpdatingDatabase {
            completed,
            total,
            start_time,
        } => view_updating_database(*completed, *total, start_time),
        ExportPhase::Finalizing => view_waiting(
            "Writing the database to the stick...",
            "Do not unplug the stick yet. The export is finished when everything is on it.",
        ),
        ExportPhase::Cancelling => view_waiting("Cancelling...", "The stick keeps its old playlists"),
        ExportPhase::Complete {
            duration,
            tracks_exported,
            tracks_updated,
            failed_files,
        } => view_complete(
            duration,
            *tracks_exported,
            *tracks_updated,
            failed_files,
            state.selected_device().is_some(),
        ),
        ExportPhase::Ejecting => view_waiting(
            "Ejecting...",
            "Do not unplug the stick yet.",
        ),
        ExportPhase::Ejected { device_label } => view_ejected(device_label),
        ExportPhase::Error(msg) => view_error(msg),
    };

    let body = column![header, content]
        .spacing(20)
        .width(Length::Fixed(600.0));

    container(body)
        .padding(30)
        .style(container::rounded_box)
        .into()
}

/// Render a single tree node with its children (recursive)
fn render_tree_node(
    node: &TreeNode<NodeId>,
    state: &ExportState,
    tree: &[TreeNode<NodeId>],
    depth: usize,
) -> Element<'static, Message> {
    let has_children = !node.children.is_empty();
    let is_expanded = state.is_playlist_expanded(&node.id);
    let is_selected = state.is_playlist_selected(&node.id);

    // Indentation based on depth (16px per level)
    let indent = Space::new().width(Length::Fixed((depth * 16) as f32));

    // Expand/collapse arrow (only for nodes with children)
    let expand_arrow: Element<Message> = if has_children {
        let arrow_text = if is_expanded { "▼" } else { "▶" };
        let id_for_expand = node.id.clone();
        button(text(arrow_text).size(sz(10.0)))
            .on_press(Message::ToggleExportPlaylistExpand(id_for_expand))
            .style(button::text)
            .padding(2)
            .into()
    } else {
        // Placeholder space to align leaf nodes with parents
        Space::new().width(Length::Fixed(20.0)).into()
    };

    // Checkbox for selection
    let id_for_toggle = node.id.clone();
    let label_text = node.label.clone();
    let node_checkbox = checkbox(is_selected)
        .label(label_text)
        .on_toggle(move |_| Message::ToggleExportPlaylist(id_for_toggle.clone()))
        .size(16);

    // Build the row for this node
    let node_row = row![indent, expand_arrow, node_checkbox]
        .spacing(4)
        .align_y(Alignment::Center);

    // If expanded and has children, render children recursively
    if has_children && is_expanded {
        let children_elements: Vec<Element<Message>> = node
            .children
            .iter()
            .map(|child| render_tree_node(child, state, tree, depth + 1))
            .collect();

        column![node_row]
            .push(column(children_elements).spacing(4))
            .spacing(4)
            .into()
    } else {
        node_row.into()
    }
}

/// Device selection view (initial state)
fn view_device_selection(
    state: &ExportState,
    playlist_tree: &[TreeNode<NodeId>],
) -> Element<'static, Message> {
    // Device dropdown - use display_info() for consistent human-readable formatting
    let device_options: Vec<String> = state
        .devices
        .iter()
        .map(|d| d.display_info())
        .collect();

    let selected_label = state
        .selected_device
        .and_then(|idx| device_options.get(idx))
        .cloned();

    let device_label = text("Device:").size(sz(14.0));
    let device_options_for_closure = device_options.clone();
    let device_picker = pick_list(device_options, selected_label, move |selected| {
        let idx = device_options_for_closure
            .iter()
            .position(|o| o == &selected)
            .unwrap_or(0);
        Message::SelectExportDevice(idx)
    })
    .width(Length::Fill)
    .placeholder("Select a USB device...");

    let eject_btn = button(text("Eject"))
        .on_press_maybe(state.selected_device().map(|_| Message::EjectExportDevice))
        .style(button::secondary);

    let device_row = row![device_label, device_picker, eject_btn]
        .spacing(10)
        .align_y(Alignment::Center);

    let no_devices_hint = if state.devices.is_empty() {
        text("No USB devices detected. Insert a USB drive to continue.")
            .size(sz(12.0))
            .color(iced::Color::from_rgb(0.7, 0.5, 0.2))
    } else {
        text("").size(sz(1.0))
    };

    // Device label input (filesystem label to set during export)
    let label_value = state.device_label.clone();
    let label_input: Element<Message> = text_input("e.g. Mesh DJ", &label_value)
        .on_input(Message::SetExportDeviceLabel)
        .size(sz(14.0))
        .width(Length::Fill)
        .into();
    let label_hint_text = if let Some(device) = state.selected_device.and_then(|i| state.devices.get(i)) {
        match device.filesystem {
            mesh_core::usb::FilesystemType::Fat32 => "Max 11 chars, uppercase",
            mesh_core::usb::FilesystemType::ExFat => "Max 15 chars",
            _ => "Max 16 chars",
        }
    } else {
        ""
    };
    let label_row = row![
        text("Label:").size(sz(14.0)),
        label_input,
        text(label_hint_text).size(sz(11.0)).color(iced::Color::from_rgb(0.5, 0.5, 0.5)),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    // Playlist tree with hierarchical checkboxes
    let playlists_title = text("Select Playlists to Export").size(sz(16.0));

    let playlist_items: Vec<Element<Message>> = playlist_tree
        .iter()
        .map(|node| render_tree_node(node, state, playlist_tree, 0))
        .collect();

    let playlists_content: Element<Message> = if playlist_items.is_empty() {
        text("No playlists available. Create playlists first.")
            .size(sz(14.0))
            .into()
    } else {
        scrollable(column(playlist_items).spacing(4))
            .height(Length::Fixed(200.0))
            .into()
    };

    // Config checkbox
    let config_checkbox = checkbox(state.export_config)
        .label("Include audio/display settings")
        .on_toggle(|_| Message::ToggleExportConfig)
        .size(16);

    // Sync summary (shows what will be synced)
    let sync_summary: Element<Message> = if state.sync_plan_computing {
        text("Calculating changes...")
            .size(sz(12.0))
            .color(iced::Color::from_rgb(0.5, 0.5, 0.5))
            .into()
    } else if let Some(ref plan) = state.sync_plan {
        if plan.is_empty() {
            text("✓ Everything up to date")
                .size(sz(12.0))
                .color(iced::Color::from_rgb(0.2, 0.7, 0.2))
                .into()
        } else {
            text(plan.summary())
                .size(sz(12.0))
                .color(iced::Color::from_rgb(0.4, 0.6, 0.9))
                .into()
        }
    } else if state.selected_playlists.is_empty() {
        text("Select playlists to export")
            .size(sz(12.0))
            .color(iced::Color::from_rgb(0.5, 0.5, 0.5))
            .into()
    } else {
        text("Select a USB device")
            .size(sz(12.0))
            .color(iced::Color::from_rgb(0.5, 0.5, 0.5))
            .into()
    };

    // Action buttons
    let cancel_btn = button(text("Cancel"))
        .on_press(Message::CloseExport)
        .style(button::secondary);

    let export_btn = if state.can_start_export() {
        button(text("Export"))
            .on_press(Message::StartExport)
            .style(button::primary)
    } else if state.sync_plan_computing {
        button(text("Calculating...")).style(button::secondary)
    } else if state.sync_plan.as_ref().map(|p| p.is_empty()).unwrap_or(false) {
        button(text("Nothing to Export")).style(button::secondary)
    } else {
        button(text("Export")).style(button::secondary)
    };

    let actions = row![Space::new().width(Length::Fill), cancel_btn, export_btn]
        .spacing(10)
        .width(Length::Fill);

    column![
        device_row,
        label_row,
        no_devices_hint,
        rule::horizontal(1),
        playlists_title,
        playlists_content,
        config_checkbox,
        sync_summary,
        actions,
    ]
    .spacing(15)
    .into()
}

/// View while mounting device
fn view_mounting(device_label: &str) -> Element<'static, Message> {
    column![
        text(format!("Mounting {}...", device_label)).size(sz(16.0)),
        container(progress_bar(0.0..=1.0, 0.3)).width(Length::Fill),
    ]
    .spacing(10)
    .into()
}

/// View while scanning USB playlists
fn view_scanning_usb() -> Element<'static, Message> {
    column![
        text("Scanning USB playlists...").size(sz(16.0)),
        container(progress_bar(0.0..=1.0, 0.5)).width(Length::Fill),
    ]
    .spacing(10)
    .into()
}

/// View while building sync plan
fn view_building_plan(files_scanned: usize, total_files: usize) -> Element<'static, Message> {
    let progress = if total_files > 0 {
        files_scanned as f32 / total_files as f32
    } else {
        0.0
    };

    let cancel_btn = button(text("Cancel"))
        .on_press(Message::CancelExport)
        .style(button::danger);

    column![
        text(format!(
            "Calculating changes: {}/{} files hashed",
            files_scanned, total_files
        ))
        .size(sz(16.0)),
        container(progress_bar(0.0..=1.0, progress)).width(Length::Fill),
        row![Space::new().width(Length::Fill), cancel_btn],
    ]
    .spacing(10)
    .into()
}

/// View when sync plan is ready
fn view_ready_to_sync(
    state: &ExportState,
    _playlist_tree: &[TreeNode<NodeId>],
    plan: &mesh_core::usb::SyncPlan,
) -> Element<'static, Message> {
    let summary_title = text("Sync Summary").size(sz(18.0));

    // Summary stats
    let copy_count = plan.tracks_to_copy.len();
    let update_count = plan.tracks_to_update.len();
    let delete_count = plan.tracks_to_delete.len();
    let playlist_add_count = plan.playlist_entries_added;
    let playlist_remove_count = plan.playlist_entries_removed;

    let grey = iced::Color::from_rgb(0.5, 0.5, 0.5);

    let copy_text = text(format!("{} tracks to copy ({})", copy_count, mesh_core::usb::format_bytes(plan.total_bytes)))
        .size(sz(14.0))
        .color(if copy_count > 0 {
            iced::Color::from_rgb(0.2, 0.7, 0.2)
        } else {
            grey
        });

    let update_text = text(format!("{} tracks to sync metadata", update_count))
        .size(sz(14.0))
        .color(if update_count > 0 {
            iced::Color::from_rgb(0.6, 0.5, 0.9)
        } else {
            grey
        });

    let delete_text = text(format!("{} tracks to delete", delete_count))
        .size(sz(14.0))
        .color(if delete_count > 0 {
            iced::Color::from_rgb(0.9, 0.4, 0.2)
        } else {
            grey
        });

    // Show playlist link changes instead of unchanged count
    let playlist_changes = playlist_add_count + playlist_remove_count;
    let playlist_text = text(format!("{} playlist entries to update (+{} / -{})",
        playlist_changes, playlist_add_count, playlist_remove_count))
        .size(sz(14.0))
        .color(if playlist_changes > 0 {
            iced::Color::from_rgb(0.4, 0.6, 0.9)
        } else {
            grey
        });

    // Device space check
    let device_info: Element<Message> = if let Some(device) = state.selected_device() {
        let has_space = plan.total_bytes <= device.available_bytes;

        let space_color = if has_space {
            iced::Color::from_rgb(0.2, 0.7, 0.2)
        } else {
            iced::Color::from_rgb(0.9, 0.3, 0.2)
        };

        text(format!("{} available on {}", mesh_core::usb::format_bytes(device.available_bytes), device.label))
            .size(sz(12.0))
            .color(space_color)
            .into()
    } else {
        text("").size(sz(1.0)).into()
    };

    // Config export reminder
    let config_note = if state.export_config {
        text("Audio/display settings will be included")
            .size(sz(12.0))
            .color(iced::Color::from_rgb(0.5, 0.5, 0.5))
    } else {
        text("").size(sz(1.0))
    };

    // Show a few files that will be copied
    let files_preview: Element<Message> = if !plan.tracks_to_copy.is_empty() {
        let items: Vec<Element<Message>> = plan
            .tracks_to_copy
            .iter()
            .take(5)
            .map(|f| {
                let name = f
                    .destination
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| f.destination.display().to_string());
                text(format!("  {} ({})", name, mesh_core::usb::format_bytes(f.size)))
                    .size(sz(12.0))
                    .into()
            })
            .collect();

        let mut preview_col = column(items).spacing(2);
        if plan.tracks_to_copy.len() > 5 {
            preview_col = preview_col.push(
                text(format!("  ... and {} more", plan.tracks_to_copy.len() - 5))
                    .size(sz(12.0))
                    .color(grey),
            );
        }

        column![text("Tracks to copy:").size(sz(14.0)), preview_col]
            .spacing(4)
            .into()
    } else if update_count > 0 || playlist_changes > 0 {
        text("All audio files up to date — metadata sync only")
            .size(sz(14.0))
            .color(iced::Color::from_rgb(0.6, 0.5, 0.9))
            .into()
    } else {
        text("All tracks are up to date!")
            .size(sz(14.0))
            .color(iced::Color::from_rgb(0.2, 0.7, 0.2))
            .into()
    };

    // Check if we have space
    let can_export = state
        .selected_device()
        .map(|d| plan.total_bytes <= d.available_bytes && !plan.is_empty())
        .unwrap_or(false);

    // Action buttons
    let cancel_btn = button(text("Cancel"))
        .on_press(Message::CloseExport)
        .style(button::secondary);

    let export_btn = if can_export {
        button(text("Start Export"))
            .on_press(Message::StartExport)
            .style(button::primary)
    } else if plan.is_empty() {
        button(text("Nothing to Export")).style(button::secondary)
    } else {
        button(text("Insufficient Space")).style(button::danger)
    };

    let actions = row![Space::new().width(Length::Fill), cancel_btn, export_btn]
        .spacing(10)
        .width(Length::Fill);

    column![
        summary_title,
        copy_text,
        update_text,
        delete_text,
        playlist_text,
        device_info,
        config_note,
        rule::horizontal(1),
        files_preview,
        actions,
    ]
    .spacing(10)
    .into()
}

/// View while exporting
fn view_exporting(
    current_track: &str,
    tracks_complete: usize,
    bytes_complete: u64,
    total_tracks: usize,
    total_bytes: u64,
    start_time: &std::time::Instant,
) -> Element<'static, Message> {
    let progress = if total_bytes > 0 {
        bytes_complete as f32 / total_bytes as f32
    } else {
        0.0
    };

    // Calculate ETA
    let elapsed = start_time.elapsed();
    let eta_text = if bytes_complete > 0 {
        let rate = bytes_complete as f64 / elapsed.as_secs_f64();
        let remaining_bytes = total_bytes.saturating_sub(bytes_complete);
        let eta_secs = remaining_bytes as f64 / rate;
        if eta_secs > 60.0 {
            format!(
                "ETA: {}m {}s",
                (eta_secs / 60.0) as u32,
                (eta_secs % 60.0) as u32
            )
        } else {
            format!("ETA: {:.0}s", eta_secs)
        }
    } else {
        String::from("Calculating...")
    };

    // Truncate filename if too long
    let length = current_track.chars().count();
    let display_name = if length > 50 {
        format!("...{}", current_track.chars().skip(length - 47).collect::<String>())
    } else {
        current_track.to_string()
    };

    let status = text(format!(
        "Exporting: {} ({}/{})",
        display_name, tracks_complete, total_tracks
    ))
    .size(sz(14.0));

    let bytes_text = text(format!(
        "{} / {}",
        mesh_core::usb::format_bytes(bytes_complete),
        mesh_core::usb::format_bytes(total_bytes)
    ))
    .size(sz(12.0));

    let eta = text(eta_text).size(sz(12.0));

    let cancel_btn = button(text("Cancel"))
        .on_press(Message::CancelExport)
        .style(button::danger);

    column![
        status,
        container(progress_bar(0.0..=1.0, progress)).width(Length::Fill),
        row![bytes_text, Space::new().width(Length::Fill), eta],
        row![Space::new().width(Length::Fill), cancel_btn],
    ]
    .spacing(10)
    .into()
}

/// View while updating database (metadata + playlists + deletions + DB writeback)
fn view_updating_database(
    completed: usize,
    total: usize,
    start_time: &std::time::Instant,
) -> Element<'static, Message> {
    let progress = if total > 0 {
        completed as f32 / total as f32
    } else {
        0.0
    };

    let elapsed = start_time.elapsed();
    let eta_text = if completed > 0 {
        let rate = completed as f64 / elapsed.as_secs_f64();
        let remaining = total.saturating_sub(completed);
        let eta_secs = remaining as f64 / rate;
        if eta_secs > 60.0 {
            format!(
                "ETA: {}m {}s",
                (eta_secs / 60.0) as u32,
                (eta_secs % 60.0) as u32
            )
        } else {
            format!("ETA: {:.0}s", eta_secs)
        }
    } else {
        String::from("Calculating...")
    };

    let status = text(format!(
        "Updating database: {}/{}",
        completed, total
    ))
    .size(sz(14.0));

    let detail = text("Syncing metadata, playlists, and audio features...")
        .size(sz(12.0))
        .color(iced::Color::from_rgb(0.5, 0.5, 0.5));

    let eta = text(eta_text).size(sz(12.0));

    let cancel_btn = button(text("Cancel"))
        .on_press(Message::CancelExport)
        .style(button::danger);

    column![
        status,
        detail,
        container(progress_bar(0.0..=1.0, progress)).width(Length::Fill),
        row![Space::new().width(Length::Fill), eta],
        row![Space::new().width(Length::Fill), cancel_btn],
    ]
    .spacing(10)
    .into()
}

/// View while nothing can be done but wait
fn view_waiting(title: &'static str, detail: &'static str) -> Element<'static, Message> {
    column![
        text(title).size(sz(14.0)),
        text(detail)
            .size(sz(12.0))
            .color(iced::Color::from_rgb(0.5, 0.5, 0.5)),
        container(progress_bar(0.0..=1.0, 1.0)).width(Length::Fill),
    ]
    .spacing(10)
    .into()
}

/// View when export is complete
fn view_complete(
    duration: &std::time::Duration,
    tracks_exported: usize,
    tracks_updated: usize,
    failed_files: &[(String, String)],
    can_eject: bool,
) -> Element<'static, Message> {
    let duration_text = if duration.as_secs() > 60 {
        format!(
            "Completed in {}m {:.1}s",
            duration.as_secs() / 60,
            duration.as_secs_f64() % 60.0
        )
    } else {
        format!("Completed in {:.1}s", duration.as_secs_f64())
    };

    let success_icon = if failed_files.is_empty() {
        text("✓")
            .size(sz(48.0))
            .color(iced::Color::from_rgb(0.2, 0.8, 0.2))
    } else {
        text("!")
            .size(sz(48.0))
            .color(iced::Color::from_rgb(0.9, 0.6, 0.2))
    };

    let mut parts = vec![
        format!("{} tracks copied", tracks_exported),
        format!("{} updated", tracks_updated),
    ];
    if !failed_files.is_empty() {
        parts.push(format!("{} problems", failed_files.len()));
    }
    let summary = text(parts.join(", ")).size(sz(16.0));
    let eject_hint = text("Everything is on the stick. Eject it before you unplug it.").size(sz(12.0));

    let duration_label = text(duration_text).size(sz(12.0));

    // Show failed files if any
    let failures: Element<Message> = if !failed_files.is_empty() {
        let failed_items: Vec<Element<Message>> = failed_files
            .iter()
            .take(10)
            .map(|(filename, error)| {
                text(format!("• {}: {}", filename, error))
                    .size(sz(12.0))
                    .color(iced::Color::from_rgb(0.9, 0.3, 0.3))
                    .into()
            })
            .collect();

        let mut failures_col = column(failed_items).spacing(4);
        if failed_files.len() > 10 {
            failures_col = failures_col.push(
                text(format!("  ... and {} more", failed_files.len() - 10))
                    .size(sz(12.0))
                    .color(iced::Color::from_rgb(0.5, 0.5, 0.5)),
            );
        }

        column![
            text("Problems:").size(sz(14.0)),
            scrollable(failures_col).height(Length::Fixed(100.0)),
        ]
        .spacing(5)
        .into()
    } else {
        Space::new().height(0).into()
    };

    let ok_btn = button(text("OK"))
        .on_press(Message::DismissExportResults)
        .style(button::secondary);
    let eject_btn = button(text("Eject"))
        .on_press_maybe(can_eject.then_some(Message::EjectExportDevice))
        .style(button::primary);

    let actions = row![Space::new().width(Length::Fill), ok_btn, eject_btn]
        .spacing(10)
        .width(Length::Fill);

    column![
        row![
            success_icon,
            column![summary, eject_hint, duration_label].spacing(5)
        ]
        .spacing(15)
        .align_y(Alignment::Center),
        failures,
        actions,
    ]
    .spacing(15)
    .into()
}

/// View for error state
fn view_error(message: &str) -> Element<'static, Message> {
    let error_icon = text("✗")
        .size(sz(48.0))
        .color(iced::Color::from_rgb(0.9, 0.3, 0.2));

    let error_text = text(format!("Error: {}", message)).size(sz(14.0));

    let ok_btn = button(text("OK"))
        .on_press(Message::CloseExport)
        .style(button::secondary);

    let actions = row![Space::new().width(Length::Fill), ok_btn].width(Length::Fill);

    column![
        row![error_icon, error_text]
            .spacing(15)
            .align_y(Alignment::Center),
        actions,
    ]
    .spacing(20)
    .into()
}

/// Render a compact progress bar for the collection browser bottom
///
/// This is displayed at the bottom of the collection view while export is running.
pub fn view_progress_bar(state: &ExportState) -> Option<Element<'static, Message>> {
    match &state.phase {
        ExportPhase::Exporting {
            current_track,
            tracks_complete,
            bytes_complete,
            total_tracks,
            total_bytes,
            start_time,
        } => {
            let progress = if *total_bytes > 0 {
                *bytes_complete as f32 / *total_bytes as f32
            } else {
                0.0
            };

            // Calculate ETA
            let elapsed = start_time.elapsed();
            let eta_text = if *bytes_complete > 0 {
                let rate = *bytes_complete as f64 / elapsed.as_secs_f64();
                let remaining = total_bytes.saturating_sub(*bytes_complete);
                let eta_secs = remaining as f64 / rate;
                format!("{}/{}  ETA: {:.0}s", tracks_complete, total_tracks, eta_secs)
            } else {
                format!("{}/{}", tracks_complete, total_tracks)
            };

            // Truncate filename if too long. Use char-based slicing — naïve
            // byte slicing panics on multi-byte UTF-8 chars at the boundary.
            let display_name = if current_track.chars().count() > 40 {
                let truncated: String = current_track.chars().take(37).collect();
                format!("{}...", truncated)
            } else {
                current_track.clone()
            };

            Some(super::import_modal::build_status_bar(
                format!("Exporting: {}", display_name),
                eta_text,
                progress,
                Message::CancelExport,
            ))
        }
        ExportPhase::BuildingSyncPlan {
            files_scanned,
            total_files,
        } => {
            let progress = if *total_files > 0 {
                *files_scanned as f32 / *total_files as f32
            } else {
                0.0
            };

            Some(super::import_modal::build_status_bar(
                "Calculating changes...".to_string(),
                format!("{}/{} files", files_scanned, total_files),
                progress,
                Message::CancelExport,
            ))
        }
        ExportPhase::UpdatingDatabase {
            completed,
            total,
            ..
        } => {
            let progress = if *total > 0 {
                *completed as f32 / *total as f32
            } else {
                0.0
            };

            Some(super::import_modal::build_status_bar(
                "Updating database...".to_string(),
                format!("{}/{}", completed, total),
                progress,
                Message::CancelExport,
            ))
        }
        ExportPhase::Finalizing | ExportPhase::Cancelling => {
            Some(super::import_modal::build_status_bar(
                state.phase.status_message(),
                String::new(),
                1.0,
                Message::CancelExport,
            ))
        }
        _ => None,
    }
}

/// Render the message that the stick can be unplugged
fn view_ejected(device_label: &str) -> Element<'static, Message> {
    let icon = text("✓")
        .size(sz(48.0))
        .color(iced::Color::from_rgb(0.2, 0.8, 0.2));
    let ok_btn = button(text("OK"))
        .on_press(Message::DismissExportResults)
        .style(button::primary);

    column![
        row![icon, text(format!("You can unplug {} now.", device_label)).size(sz(16.0))]
            .spacing(15)
            .align_y(Alignment::Center),
        row![Space::new().width(Length::Fill), ok_btn].width(Length::Fill),
    ]
    .spacing(20)
    .into()
}
