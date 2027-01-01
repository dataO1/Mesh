//! Connects the effect editor with the preview deck

use iced::Task;
use mesh_core::fx::{FxCommand, FxReady};

use crate::ui::app::{MeshCueApp, Message};
use crate::ui::fx_editor::FxEditorMessage;

impl MeshCueApp {
    fn send_fx(&mut self, commands: Vec<FxCommand>) {
        commands.into_iter().for_each(|c| self.audio.fx(c));
    }

    pub fn handle_open_fx_editor(&mut self) -> Task<Message> {
        let commands = self.fx_editor.open();
        self.send_fx(commands);
        Task::none()
    }

    pub fn handle_fx_editor(&mut self, message: FxEditorMessage) -> Task<Message> {
        let commands = self.fx_editor.update(message);
        self.send_fx(commands);
        Task::none()
    }

    pub fn handle_fx_ready(&mut self, ready: FxReady) -> Task<Message> {
        let commands = self.fx_editor.accept(ready);
        self.send_fx(commands);
        Task::none()
    }

    pub fn tick_fx_editor(&mut self) {
        let bpm = self.collection.loaded_track.as_ref().map_or(0.0, |t| t.bpm);
        self.fx_editor.tick(bpm);
    }
}
