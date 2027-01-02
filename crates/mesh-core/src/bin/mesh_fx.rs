//! Tool for developing FX chains without the app. See `docs/effects.md`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use mesh_core::fx::analyse::{self, FollowerReport, Material, Measures};
use mesh_core::fx::param::{Kind, Spec};
use mesh_core::fx::{effects, Chain, EffectKind, Library, StemName};
use serde::Serialize;

const HELP: &str = "\
mesh-fx: develop FX chains

  mesh-fx list [EFFECT]           effects, or the parameters of one effect
  mesh-fx check CHAIN.yaml        read a chain, print what it contains
  mesh-fx render CHAIN.yaml       write one WAV file per knob position
  mesh-fx analyse CHAIN.yaml      render, measure, draw spectrograms

Options for render and analyse
  --out DIR          where files go (default: <chain>-fx next to the chain)
  --in FILE          Mesh track (4 stems) or WAV. Default: built-in loop
  --stem NAME        stem a WAV file counts as (default: other)
  --bpm N            tempo of the input (default: 174)
  --from SECONDS     start in the file (default: 0)
  --beats N          length (default: 16)
  --knob A,B,C       positions from -1 to 1 (default: -1,-0.5,0.25,0.5,1)
  --library DIR      fx folder with impulses and tables
                     (default: the folder above the chain's folder)
  --json             list as JSON

Files written by analyse
  report.json        measurements for dry, each position, sweep and release
  knob<N>.png        spectrogram: dry on top, wet below
  knob<N>.wav        the audio
  sweep.png/.wav     knob from neutral to each end over the whole length
  release.png/.wav   knob at the end, back to neutral in the middle
";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = run(&args) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let options = Options::read(args)?;
    match options.words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["list"] => list(options.json),
        ["list", key] => describe(effects::find(key).ok_or(format!("there is no effect `{key}`, see `mesh-fx list`"))?, options.json),
        ["check", file] => check(Path::new(file)),
        ["render", file] => produce(Path::new(file), &options, false),
        ["analyse" | "analyze", file] => produce(Path::new(file), &options, true),
        _ => {
            print!("{HELP}");
            Ok(())
        }
    }
}

struct Options {
    words: Vec<String>,
    json: bool,
    out: Option<PathBuf>,
    input: Option<PathBuf>,
    library: Option<PathBuf>,
    stem: StemName,
    bpm: f64,
    from: f32,
    beats: usize,
    knob: Vec<f32>,
}

impl Options {
    fn read(args: &[String]) -> Result<Self, String> {
        let mut o = Self { words: Vec::new(), json: false, out: None, input: None, library: None, stem: StemName::Other, bpm: 174.0, from: 0.0, beats: 16, knob: vec![-1.0, -0.5, 0.25, 0.5, 1.0] };
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            if !arg.starts_with("--") {
                o.words.push(arg.clone());
                continue;
            }
            if arg == "--json" {
                o.json = true;
                continue;
            }
            if arg == "--help" {
                o.words.clear();
                break;
            }
            let value = args.next().ok_or(format!("{arg} needs a value"))?;
            let number = || value.parse::<f64>().map_err(|_| format!("{arg}: `{value}` is not a number"));
            match arg.as_str() {
                "--out" => o.out = Some(value.into()),
                "--in" => o.input = Some(value.into()),
                "--library" => o.library = Some(value.into()),
                "--bpm" => o.bpm = number()?.clamp(30.0, 300.0),
                "--from" => o.from = number()?.max(0.0) as f32,
                "--beats" => o.beats = number()?.clamp(1.0, 512.0) as usize,
                "--stem" => o.stem = serde_yaml::from_str(value).map_err(|_| "--stem must be vocals, drums, bass or other".to_string())?,
                "--knob" => {
                    o.knob = value.split(',').map(|v| v.trim().parse::<f32>().ok().filter(|v| (-1.0..=1.0).contains(v))).collect::<Option<_>>().ok_or("--knob needs positions from -1 to 1, like -1,0.5,1")?
                }
                _ => return Err(format!("unknown option {arg}\n\n{HELP}")),
            }
        }
        Ok(o)
    }
}

#[derive(Serialize)]
struct ParamInfo {
    key: &'static str,
    name: &'static str,
    values: String,
    default: String,
    follows_knob: bool,
    follows_audio: bool,
    help: &'static str,
}

fn param_info(s: &Spec) -> ParamInfo {
    let values = match s.kind {
        Kind::Choice(o) => o.join(" | "),
        Kind::Time => "time: 1x | 1/4 | 1/8T | 1/2D | 120ms".into(),
        Kind::Asset { folder, builtin } => format!("{} | file in fx/{folder}", builtin.join(" | ")),
        _ => format!("{} to {} {}", s.min, s.max, s.unit).trim_end().into(),
    };
    ParamInfo { key: s.key, name: s.name, values, default: s.default_value().to_string(), follows_knob: !s.is_stepped(), follows_audio: !s.is_stepped() && s.kind != Kind::Time, help: s.help }
}

fn list(json: bool) -> Result<(), String> {
    if json {
        #[derive(Serialize)]
        struct Info {
            key: &'static str,
            name: &'static str,
            group: &'static str,
            help: &'static str,
            default_mix: f32,
            params: Vec<ParamInfo>,
        }
        let all: Vec<_> = effects::ALL.iter().map(|k| Info { key: k.key, name: k.name, group: k.group, help: k.help, default_mix: k.default_mix, params: k.params.iter().map(param_info).collect() }).collect();
        println!("{}", serde_json::to_string_pretty(&all).map_err(|e| e.to_string())?);
        return Ok(());
    }
    let mut group = "";
    for k in effects::ALL {
        if k.group != group {
            group = k.group;
            println!("\n{group}");
        }
        println!("  {:<14}{}", k.key, k.help);
    }
    println!("\nParameters: mesh-fx list EFFECT");
    Ok(())
}

fn describe(k: &EffectKind, json: bool) -> Result<(), String> {
    let params: Vec<_> = k.params.iter().map(param_info).collect();
    if json {
        println!("{}", serde_json::to_string_pretty(&params).map_err(|e| e.to_string())?);
        return Ok(());
    }
    println!("{}: {}\n", k.name, k.help);
    println!("  {:<14}{}", "mix", format_args!("0 to 1, default {}", k.default_mix));
    for p in params {
        println!("  {:<14}{}, default {}{}\n  {:<14}{}", p.key, p.values, p.default, if p.follows_knob { "" } else { " (fixed, cannot follow the knob)" }, "", p.help);
    }
    Ok(())
}

fn load(file: &Path) -> Result<Chain, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    Chain::parse(&text).map_err(|e| format!("{}: {e}", file.display()))
}

fn check(file: &Path) -> Result<(), String> {
    let chain = load(file)?;
    let (effects, left, right) = (chain.effects().count(), chain.knob.left.len(), chain.knob.right.len());
    println!("{}: {effects} effects, {left} mappings on the left half, {right} on the right half, {} by the envelope follower", chain.name, chain.follower.moves.len());
    Ok(())
}

#[derive(Serialize)]
struct Report {
    chain: String,
    bpm: f64,
    beats: usize,
    input: String,
    pictures: &'static str,
    dry: Measures,
    knob: BTreeMap<String, Position>,
    sweep: BTreeMap<String, Position>,
    release: BTreeMap<String, Release>,
}

#[derive(Serialize)]
struct Position {
    files: [String; 2],
    /// Share of one CPU core on this computer
    cpu_percent: f32,
    /// What the envelope follower did, if the chain has one
    #[serde(skip_serializing_if = "Option::is_none")]
    follower: Option<FollowerReport>,
    wet: Measures,
    /// Wet minus dry
    change: Change,
}

#[derive(Serialize)]
struct Change {
    loudness_lu: f32,
    crest_db: f32,
    centroid_factor: f32,
    side_vs_mid_db: f32,
    bands_db: Vec<(String, f32)>,
}

#[derive(Serialize)]
struct Release {
    files: [String; 2],
    /// Time until the added sound is 40 dB below the music
    tail_seconds: f32,
}

fn produce(file: &Path, o: &Options, measure: bool) -> Result<(), String> {
    let chain = load(file)?;
    let stem = file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let out = o.out.clone().unwrap_or_else(|| file.with_file_name(format!("{stem}-fx")));
    let library = o.library.clone().unwrap_or_else(|| file.parent().and_then(Path::parent).map(Path::to_path_buf).unwrap_or_default());
    let library = Library::at(&library);
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let seconds = (o.beats as f64 * 60.0 / o.bpm) as f32;
    let material = match &o.input {
        Some(path) => Material::load(path, o.bpm, o.stem, o.from, seconds)?,
        None => Material::example(o.bpm, o.beats),
    };
    let dry: Vec<_> = (0..material.frames()).map(|i| material.stems.iter().fold(Default::default(), |a, s| a + s[i])).collect();
    analyse::write_wave(&out.join("dry.wav"), &dry)?;
    let dry_measures = analyse::measure(&dry, o.bpm);

    let position = |name: String, knob: &dyn Fn(f64) -> f32| -> Result<Position, String> {
        let analyse::Rendered { audio: wet, load, follower } = analyse::render(&chain, library.root(), &material, 0.0, knob)?;
        let files = [format!("{name}.wav"), format!("{name}.png")];
        analyse::write_wave(&out.join(&files[0]), &wet)?;
        if measure {
            analyse::write_spectrograms(&out.join(&files[1]), &[&dry, &wet], o.bpm)?;
        }
        let m = analyse::measure(&wet, o.bpm);
        let d = &dry_measures;
        let change = Change {
            loudness_lu: m.loudness_lufs - d.loudness_lufs,
            crest_db: m.crest_db - d.crest_db,
            centroid_factor: m.centroid_hz / d.centroid_hz.max(1.0),
            side_vs_mid_db: m.side_vs_mid_db - d.side_vs_mid_db,
            bands_db: m.bands_db.iter().zip(&d.bands_db).map(|((n, a), (_, b))| (n.clone(), a - b)).collect(),
        };
        Ok(Position { files, cpu_percent: 100.0 * load, follower, wet: m, change })
    };

    let mut knob = BTreeMap::new();
    for k in &o.knob {
        knob.insert(format!("{k:+}"), position(format!("knob{k:+}"), &|_| *k)?);
    }
    if !measure {
        println!("{}", out.display());
        return Ok(());
    }
    let beats = o.beats as f64;
    let (mut sweep, mut release) = (BTreeMap::new(), BTreeMap::new());
    let sides = [("left", -1.0f32, !chain.knob.left.is_empty()), ("right", 1.0, !chain.knob.right.is_empty())];
    for (name, sign, _) in sides.into_iter().filter(|s| s.2) {
        sweep.insert(name.to_string(), position(format!("sweep-{name}"), &|b| sign * (b / beats) as f32)?);
        // Back to neutral in the middle, then only what still rings counts
        let middle = beats / 2.0;
        let wet = analyse::render(&chain, library.root(), &material, 16.0, |b| if b < middle { sign } else { 0.0 })?.audio;
        let files = [format!("release-{name}.wav"), format!("release-{name}.png")];
        analyse::write_wave(&out.join(&files[0]), &wet)?;
        let mut all = dry.clone();
        all.resize(wet.len(), Default::default());
        analyse::write_spectrograms(&out.join(&files[1]), &[&all, &wet], o.bpm)?;
        let start = (middle * material.beat() as f64) as usize;
        let rest: Vec<_> = wet[start.min(wet.len())..].iter().zip(&all[start.min(all.len())..]).map(|(w, d)| *w + *d * -1.0).collect();
        release.insert(name.to_string(), Release { files, tail_seconds: analyse::tail_seconds(&rest, dry_measures.loudness_lufs) });
    }
    let report = Report {
        chain: chain.name.clone(),
        bpm: o.bpm,
        beats: o.beats,
        input: o.input.as_ref().map_or("built-in loop".into(), |p| p.display().to_string()),
        pictures: "dry on top, wet below; 30 Hz to 20 kHz on a log scale, lines at 100 Hz, 1 kHz, 10 kHz and on every beat; dark -90 dB, bright 0 dB",
        dry: dry_measures,
        knob,
        sweep,
        release,
    };
    let text = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    std::fs::write(out.join("report.json"), &text).map_err(|e| e.to_string())?;
    println!("{text}");
    eprintln!("{}", out.display());
    Ok(())
}
