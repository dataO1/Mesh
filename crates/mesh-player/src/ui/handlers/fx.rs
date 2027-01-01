//! FX knobs, chains, and where the chains come from

use std::path::Path;

use iced::Task;
use mesh_core::engine::EngineCommand;
use mesh_core::fx::{FxCommand, FxReady, Library, KNOBS};

use crate::ui::app::MeshApp;
use crate::ui::message::Message;

/// Send commands to the engine and show the new state
pub fn send(app: &mut MeshApp, commands: impl IntoIterator<Item = FxCommand>) {
    for command in commands {
        app.domain.send_command(EngineCommand::Fx(command));
    }
    show(app);
}

fn show(app: &mut MeshApp) {
    for (i, view) in app.deck_views.iter_mut().enumerate().take(KNOBS) {
        view.set_fx(app.fx.knob(i).clone());
    }
}

/// Chains were built on the loader thread
pub fn handle_ready(app: &mut MeshApp, ready: FxReady) -> Task<Message> {
    if let Some(result) = ready.take() {
        let command = app.fx.accept(result);
        send(app, command);
    }
    Task::none()
}

pub fn turn(app: &mut MeshApp, knob: usize, value: f32) {
    let command = app.fx.turn(knob, value);
    send(app, [command]);
}

/// Longer or shorter beats for the knob that was moved last
pub fn step_beats(app: &mut MeshApp, steps: i32) {
    let command = app.fx.step_beats(steps);
    send(app, [command]);
}

/// Load what was chosen in the settings
pub fn apply_settings(app: &mut MeshApp) {
    let chosen = app.settings.draft_fx.clone();
    match app.fx.change(|s| *s = chosen) {
        Ok(commands) => send(app, commands),
        Err(e) => app.status = format!("Cannot save the FX settings: {e}"),
    }
}

/// A stick was plugged in. Players that only play from sticks use its
/// chains, unless they already use those of another stick.
pub fn use_stick(app: &mut MeshApp, collection: &Path) {
    let own = app.fx.library().root().starts_with(app.domain.local_collection_path());
    if app.config.display.show_local_collection || !(own || app.fx_stick_removed) {
        return;
    }
    if let Some(library) = Library::existing(collection) {
        app.fx_stick_removed = false;
        let commands = app.fx.open(library);
        send(app, commands);
    }
}

/// Effects play on without their stick. The next stick replaces them.
pub fn stick_removed(app: &mut MeshApp) {
    app.fx_stick_removed |= !app.fx.library().root().is_dir();
}

/// The settings need a library that can be read and written
pub fn ensure_library(app: &mut MeshApp) {
    if !app.fx.library().root().is_dir() {
        let commands = app.fx.open(Library::open(app.domain.local_collection_path()));
        send(app, commands);
    }
}
