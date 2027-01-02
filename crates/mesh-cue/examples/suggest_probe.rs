//! Mesh's suggestion lists with other keys, for experiments:
//!
//! cargo run --release -p mesh-cue --example suggest_probe -- COLLECTION_COPY KEYS.tsv SEED...
//!
//! Writes the keys (track id, tab, key) into the database, so it only takes a
//! copy of the collection. A seed is a track id. Prints per suggestion: seed,
//! track id, score. Sliders: key and energy, both in the middle.
use mesh_core::db::DatabaseService;
use mesh_core::suggestions::config::{KeyScoringModel, SuggestionKeyFilter, SuggestionTransitionReach};
use mesh_core::suggestions::query::{query_suggestions, DbSource, DimensionBiases, SuggestionConfig};
use std::collections::HashSet;
use std::path::PathBuf;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    anyhow::ensure!(args.len() > 2, "COLLECTION_COPY KEYS.tsv SEED...");
    let root = PathBuf::from(&args[0]).canonicalize()?;
    anyhow::ensure!(!root.join("tracks").exists(), "{root:?} looks like a real collection, use a copy of mesh.db");
    let db = DatabaseService::new(&root).map_err(|e| anyhow::anyhow!("{e}"))?;
    for line in std::fs::read_to_string(&args[1])?.lines() {
        if let Some((id, key)) = line.split_once('\t') {
            db.update_track_field(id.parse()?, "key", key).map_err(|e| anyhow::anyhow!("{e}"))?;
        }
    }
    let sources = vec![DbSource { db: db.clone(), collection_root: root.clone(), name: "Local".into() }];
    let config =
        SuggestionConfig::from_display(SuggestionKeyFilter::Strict, true, SuggestionTransitionReach::Medium);
    for seed in &args[2..] {
        let track = db
            .get_track(seed.parse()?)
            .map_err(|e| anyhow::anyhow!("{e}"))?
            .ok_or_else(|| anyhow::anyhow!("no track {seed}"))?;
        let list = query_suggestions(
            &sources,
            vec![track.path.to_string_lossy().to_string()],
            DimensionBiases { key: Some(0.0), energy: Some(0.0), style: None },
            None,
            KeyScoringModel::Krumhansl,
            config,
            10_000,
            30,
            &HashSet::new(),
            None,
            None,
            false,
        )
        .map_err(|e| anyhow::anyhow!("{e}"))?;
        for s in list {
            println!("{seed}\t{}\t{:.4}", s.track.id.unwrap_or(0), s.score);
        }
    }
    Ok(())
}
