use std::collections::HashMap;
use std::path::Path;
use std::sync::{LazyLock, Mutex, MutexGuard};

use super::super::dsp::TICK;
use super::super::effects::{Ctx, Effect, EffectKind, Mix};
use super::super::param::{Kind, Spec};
use super::super::picture::Picture;
use crate::types::{StereoBuffer, StereoSample};

type Hosted = Box<dyn crate::effect::Effect>;

#[derive(Default)]
struct Hosts {
    kinds: HashMap<String, &'static EffectKind>,
    #[cfg(feature = "clap-effects")]
    clap: Option<crate::clap::ClapManager>,
    #[cfg(feature = "pd-effects")]
    pd: Option<crate::pd::PdManager>,
}

// SAFETY: libpd handles are only used behind this lock or the lock of the
// one Pure Data instance.
#[cfg(feature = "pd-effects")]
unsafe impl Send for Hosts {}

static HOSTS: LazyLock<Mutex<Hosts>> = LazyLock::new(Mutex::default);

fn hosts() -> MutexGuard<'static, Hosts> {
    HOSTS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Look for Pure Data patches in the `effects` folder of a collection
pub fn scan(_collection: &Path) {
    #[cfg(feature = "pd-effects")]
    {
        match crate::pd::PdManager::new(_collection) {
            Ok(manager) => hosts().pd = Some(manager),
            Err(e) => log::error!("[fx] Pure Data: {e}"),
        }
    }
}

#[cfg(feature = "clap-effects")]
fn clap(hosts: &mut Hosts) -> &mut crate::clap::ClapManager {
    hosts.clap.get_or_insert_with(|| {
        let mut manager = crate::clap::ClapManager::new();
        manager.scan_plugins();
        manager
    })
}

/// Installed effects: key and name
pub fn all() -> Vec<(String, String)> {
    let mut hosts = hosts();
    let _ = &mut hosts;
    let mut all: Vec<(String, String)> = Vec::new();
    #[cfg(feature = "pd-effects")]
    all.extend(hosts.pd.iter().flat_map(|m| m.available_effects()).map(|e| (format!("pd:{}", e.id), e.metadata.name.clone())));
    #[cfg(feature = "clap-effects")]
    all.extend(clap(&mut hosts).available_plugins().iter().map(|p| (format!("clap:{}", p.id), p.name.clone())));
    all
}

fn open(hosts: &mut Hosts, key: &str) -> Result<Hosted, String> {
    let _ = &hosts;
    #[cfg(feature = "clap-effects")]
    if let Some(id) = key.strip_prefix("clap:") {
        let manager = clap(hosts);
        return manager.create_effect(id).map_err(|e| format!("`{key}`: {e}"));
    }
    #[cfg(feature = "pd-effects")]
    if let Some(id) = key.strip_prefix("pd:") {
        let manager = hosts.pd.as_mut().ok_or("Pure Data has not started")?;
        return manager.create_effect(id).map_err(|e| format!("`{key}`: {e}"));
    }
    Err(super::missing(key))
}

/// Names as in the native effects: small letters, digits and `_`
fn plain(name: &str) -> String {
    let all: String = name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    let words: Vec<&str> = all.split('_').filter(|w| !w.is_empty()).collect();
    if words.is_empty() { "value".into() } else { words.join("_") }
}

/// Description of an effect. Loads it once and keeps what it found until the
/// program ends.
pub fn find(key: &str) -> Result<&'static EffectKind, String> {
    let mut hosts = hosts();
    if let Some(kind) = hosts.kinds.get(key) {
        return Ok(kind);
    }
    let effect = open(&mut hosts, key)?;
    let info = effect.info();
    let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
    let mut params: Vec<Spec> = Vec::new();
    for p in &info.params {
        let base = plain(&p.name);
        let taken = |k: &str| matches!(k, "mix" | "id" | "on" | "use") || params.iter().any(|s| s.key == k);
        let name = (1..).map(|n| if n == 1 { base.clone() } else { format!("{base}_{n}") }).find(|k| !taken(k)).unwrap_or(base);
        let (min, max) = if p.max > p.min { (p.min, p.max) } else { (0.0, 1.0) };
        let default = min + p.default.clamp(0.0, 1.0) * (max - min);
        params.push(Spec::number(leak(name), leak(p.name.clone()), leak(p.unit.clone()), Kind::Linear, (min, max), default, ""));
    }
    let kind: &'static EffectKind = Box::leak(Box::new(EffectKind {
        key: leak(key.to_string()),
        name: leak(info.name.clone()),
        group: "External",
        help: leak(info.category.clone()),
        params: Box::leak(params.into_boxed_slice()),
        mix: Mix::Cross,
        default_mix: 1.0,
        // Racks use `load`, which can fail
        create: |_| Box::new(Nothing),
        picture: |_| Picture::response(2, (-24.0, 24.0), |_| 0.0),
    }));
    hosts.kinds.insert(key.to_string(), kind);
    Ok(kind)
}

pub fn load(key: &str) -> Result<Box<dyn Effect>, String> {
    let kind = find(key)?;
    let inner = open(&mut hosts(), key)?;
    // libpd works in blocks of 64 frames
    let block = if key.starts_with("pd:") { 64 } else { 0 };
    Ok(Box::new(Adapter {
        latency: inner.latency_samples() as usize + block,
        sent: vec![f32::NAN; kind.params.len()],
        specs: kind.params,
        inner,
        buffer: StereoBuffer::silence(block.max(TICK)),
        ready: vec![StereoSample::silence(); block],
        at: 0,
        block,
    }))
}

struct Nothing;

impl Effect for Nothing {
    fn process(&mut self, _: &[f32], _: &Ctx, _: &mut [StereoSample]) {}
    fn reset(&mut self) {}
}

/// An external effect in a rack. Only the audio thread touches it, so its
/// locks never wait. A plugin that wants to restart with another latency
/// keeps the old one until the chain is loaded again, because a restart
/// takes far too long for the audio thread.
struct Adapter {
    inner: Hosted,
    specs: &'static [Spec],
    sent: Vec<f32>,
    buffer: StereoBuffer,
    /// Output of the last block, when blocks have a fixed size
    ready: Vec<StereoSample>,
    at: usize,
    block: usize,
    latency: usize,
}

impl Effect for Adapter {
    fn process(&mut self, p: &[f32], _: &Ctx, audio: &mut [StereoSample]) {
        for (i, ((value, sent), spec)) in p.iter().zip(&mut self.sent).zip(self.specs).enumerate() {
            if *value != *sent {
                *sent = *value;
                self.inner.set_param(i, spec.to_unit(*value));
            }
        }
        if self.block == 0 {
            self.buffer.set_len_from_capacity(audio.len());
            self.buffer.as_mut_slice().copy_from_slice(audio);
            self.inner.process(&mut self.buffer);
            audio.copy_from_slice(self.buffer.as_slice());
            return;
        }
        for s in audio {
            self.buffer.as_mut_slice()[self.at] = std::mem::replace(s, self.ready[self.at]);
            self.at += 1;
            if self.at == self.block {
                self.at = 0;
                self.inner.process(&mut self.buffer);
                self.ready.copy_from_slice(self.buffer.as_slice());
            }
        }
    }

    fn reset(&mut self) {
        self.ready.fill(StereoSample::silence());
        self.inner.reset();
    }

    fn latency(&self) -> usize {
        self.latency
    }
}
