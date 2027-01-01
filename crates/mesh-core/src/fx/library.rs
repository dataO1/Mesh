//! The FX library: the `fx` folder of a collection.
//!
//! ```text
//! fx/settings.yaml      modes, knobs, which chain on which knob
//! fx/chains/*.yaml      chains
//! fx/impulses/*.wav     impulse responses for `convolution`
//! fx/tables/*.wav       wavetables for `filter_table`
//! ```

use std::io;
use std::path::{Path, PathBuf};

use super::chain::{Chain, Problem};
use super::settings::Settings;

/// Name of the folder in a collection
pub const FOLDER: &str = "fx";

const DEFAULTS: [(&str, &str); 4] = [
    ("reverb-wash", include_str!("chains/reverb-wash.yaml")),
    ("drum-suspend", include_str!("chains/drum-suspend.yaml")),
    ("neuro-phaser", include_str!("chains/neuro-phaser.yaml")),
    ("build-up", include_str!("chains/build-up.yaml")),
];

#[derive(Debug, Clone)]
pub struct Library {
    root: PathBuf,
}

impl Library {
    /// Library of a collection. Creates it with the default chains if it
    /// does not exist.
    pub fn open(collection: &Path) -> Self {
        #[cfg(feature = "pd-effects")]
        super::external::scan(collection);
        let library = Self::at(&collection.join(FOLDER));
        if !library.root.join("chains").exists() {
            if let Err(e) = library.create() {
                log::error!("[fx] cannot create {:?}: {e}", library.root);
            }
        }
        library
    }

    /// Library on a stick, if there is one
    pub fn existing(collection: &Path) -> Option<Self> {
        let library = Self::at(&collection.join(FOLDER));
        library.root.join("chains").is_dir().then_some(library)
    }

    pub fn at(folder: &Path) -> Self {
        Self { root: folder.to_path_buf() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn create(&self) -> io::Result<()> {
        for folder in ["chains", "impulses", "tables"] {
            std::fs::create_dir_all(self.root.join(folder))?;
        }
        for (file, text) in DEFAULTS {
            mesh_files::save(&self.path(file), text)?;
        }
        Ok(())
    }

    pub fn path(&self, file: &str) -> PathBuf {
        self.root.join("chains").join(format!("{file}.yaml"))
    }

    /// File names without .yaml, sorted
    pub fn files(&self) -> Vec<String> {
        let mut files: Vec<String> = std::fs::read_dir(self.root.join("chains"))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok()?.strip_suffix(".yaml").filter(|n| !n.starts_with('.')).map(str::to_string))
            .collect();
        files.sort_by_key(|f| f.to_lowercase());
        files
    }

    pub fn load(&self, file: &str) -> Result<Chain, Problem> {
        let text = std::fs::read_to_string(self.path(file)).map_err(|e| Problem { line: None, text: format!("cannot read {}: {e}", self.path(file).display()) })?;
        Chain::parse(&text)
    }

    /// Name of a chain for display, the file name if it cannot be read
    pub fn title(&self, file: &str) -> String {
        self.load(file).map_or_else(|_| file.to_string(), |c| c.name)
    }

    pub fn save(&self, file: &str, chain: &Chain) -> Result<(), String> {
        mesh_files::save(&self.path(file), &chain.to_yaml()).map_err(|e| e.to_string())
    }

    pub fn delete(&self, file: &str) -> io::Result<()> {
        std::fs::remove_file(self.path(file))
    }

    /// File name for a new chain: "Neuro Phaser" becomes neuro-phaser
    pub fn free_name(&self, title: &str) -> String {
        let plain: String = title.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
        let words: Vec<&str> = plain.split('-').filter(|w| !w.is_empty()).collect();
        let base = if words.is_empty() { "chain".to_string() } else { words.join("-") };
        (1..).map(|n| if n == 1 { base.clone() } else { format!("{base}-{n}") }).find(|n| !self.path(n).exists()).unwrap_or(base)
    }

    pub fn settings(&self) -> Settings {
        crate::config::load_config(&self.root.join("settings.yaml"))
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<(), String> {
        crate::config::save_config(settings, &self.root.join("settings.yaml")).map_err(|e| format!("{e:#}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::settings::{Mode, Neutral};

    #[test]
    fn a_new_library_has_working_chains() {
        let dir = tempfile::tempdir().unwrap();
        assert!(Library::existing(dir.path()).is_none());
        let library = Library::open(dir.path());
        let settings = library.settings();
        for file in settings.global.iter().chain(&settings.decks).flatten() {
            let chain = library.load(file).unwrap_or_else(|e| panic!("{file}: {e}"));
            assert!(!chain.knob.right.is_empty(), "{file}");
            assert_eq!(Chain::parse(&chain.to_yaml()).unwrap(), chain);
        }
        // Deleted chains do not come back
        library.delete("build-up").unwrap();
        assert_eq!(Library::open(dir.path()).files().len(), 3);
        assert_eq!(library.free_name("Reverb  Wash!"), "reverb-wash-2");
    }

    #[test]
    fn settings_survive() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(dir.path());
        let mut s = library.settings();
        s.mode = Mode::Deck;
        s.knobs[2] = Some(Neutral::Zero);
        s.global[1] = None;
        library.save_settings(&s).unwrap();
        assert_eq!(library.settings(), s);
        assert_eq!((s.neutral(2), s.neutral(0)), (Neutral::Zero, Neutral::Middle));
    }
}
