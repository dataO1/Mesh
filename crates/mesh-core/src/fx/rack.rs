//! Running chains.
//!
//! A [`Rack`] is built on the loader thread and then works on the audio
//! thread without allocation. It holds the chains of one deck or the chains
//! of all four knobs.

use std::path::Path;

use super::assets::Assets;
use super::chain::{kind_of, travel, Chain, Source, Tails};
use super::dsp::{Crossover, NoDenormals, Ramp, RATE, TICK};
use super::effects::{Ctx, Effect, EffectKind, Mix};
use super::follower::Listener;
use super::live::LiveSender;
use super::param::{Kind, Setting};
use super::settings::Neutral;
use crate::types::{StereoBuffer, StereoSample, NUM_STEMS};

/// Parameters reach a new value in about this time
const SMOOTH_MS: f32 = 12.0;
/// Fade when a chain starts or stops getting input
const GATE_MS: f32 = 8.0;
/// Fade of the tails that are cut
const CUT_MS: f32 = 60.0;
const SILENCE: f32 = 1e-4;
/// Silence after which a chain sleeps
const QUIET: usize = RATE as usize;
/// Effects that never go quiet are faded out after this time
const LONGEST: usize = 30 * QUIET;
/// Width of the neutral zone on each side
pub const NEUTRAL_ZONE: f32 = 0.02;

pub(super) type Frame = [StereoSample; TICK];
const EMPTY: Frame = [StereoSample { left: 0.0, right: 0.0 }; TICK];

/// Time of the current buffer
#[derive(Debug, Clone, Copy)]
pub struct Clock {
    pub bpm: f64,
    /// Beats at the start of the buffer
    pub beat: f64,
}

impl Clock {
    pub fn beats_per_frame(&self) -> f64 {
        self.bpm / (60.0 * RATE as f64)
    }
}

/// A change that needs no new rack
#[derive(Debug, Clone, Copy)]
pub enum Edit {
    Param { effect: usize, param: usize, value: Setting },
    Mix { effect: usize, mix: f32 },
    On { effect: usize, on: bool },
    Split { part: usize, index: usize, hz: f32 },
    /// Beat length of the chain
    Beats(f32),
    Tails(Tails),
    Neutral(Neutral),
    Route { source: Source, index: u16, route: Route },
    /// How the envelope follower listens
    Follower { low_cut: f32, high_cut: f32, speed: f32 },
}

/// A checked knob mapping. Small, because it travels through the queue to
/// the audio thread.
#[derive(Debug, Clone, Copy)]
pub struct Route {
    pub effect: u16,
    /// None is dry/wet
    pub param: Option<u16>,
    pub from: Option<Setting>,
    pub to: Setting,
    pub curve: f32,
    pub range: [f32; 2],
}

impl Route {
    pub fn new(chain: &Chain, m: &super::chain::Mapping) -> Result<Self, String> {
        let (effect, param) = chain.target(&m.set)?;
        let read = |v: &super::param::Value| match (param, v) {
            (None, super::param::Value::Number(n)) => Ok(Setting::Plain(n.clamp(0.0, 1.0))),
            (None, _) => Err("`mix` must be a number".to_string()),
            (Some(p), v) => kind_of(&chain.effects().nth(effect).expect("target exists").kind)?.params[p].read(v),
        };
        Ok(Self { effect: effect as u16, param: param.map(|p| p as u16), from: m.from.as_ref().map(read).transpose()?, to: read(&m.to)?, curve: m.curve, range: m.range })
    }

    /// Whether it moves this parameter (None is dry/wet) of this effect
    pub fn moves(&self, effect: usize, param: Option<usize>) -> bool {
        self.effect as usize == effect && self.param.map(usize::from) == param
    }
}

/// Where the knob takes a value, on its 0–1 scale. `own` is the value of the
/// effect. Of several routes for one value the last one that has begun counts.
pub fn follow<'a>(routes: impl Iterator<Item = &'a Route>, own: f32, amount: f32, scale: impl Fn(Setting) -> f32) -> f32 {
    let mut at = None;
    for r in routes {
        if at.is_some() && amount <= r.range[0] {
            continue;
        }
        let from = r.from.map_or(at.unwrap_or(own), &scale);
        at = Some(from + (scale(r.to) - from) * travel(amount, r.curve, r.range));
    }
    at.unwrap_or(own)
}

/// Part of the knob's way after which the envelope follower moves values all the way
const FULL_SWING: f32 = 1.0 / 3.0;

/// How far the envelope follower may go at this `amount` of the knob. Close
/// to neutral it starts small, so that nothing jumps.
pub fn swing_depth(amount: f32) -> f32 {
    (amount.abs() / FULL_SWING).min(1.0)
}

/// Where the envelope follower takes a value, on its 0–1 scale. `own` is the
/// value of the effect, `now` where the knob has it, `out` the follower.
/// Near an end of the scale the whole way moves inwards (`shift`), so that
/// the value does not stick to the end.
pub fn swing<'a>(routes: impl Iterator<Item = &'a Route>, own: f32, now: f32, out: f32, depth: f32, shift: bool, scale: impl Fn(Setting) -> f32) -> f32 {
    let (mut at, mut low, mut high) = (0.0, 0.0f32, 0.0f32);
    for r in routes {
        let from = r.from.map_or(own, &scale) - own;
        let to = scale(r.to) - own;
        at += from + (to - from) * travel(out, r.curve, r.range);
        low += from.min(to);
        high += from.max(to);
    }
    let room = if !shift { 0.0 } else { (1.0 - now - depth * high).min(0.0) + (-now - depth * low).max(0.0) };
    (now + depth * at + room).clamp(0.0, 1.0)
}

/// Everything a chain needs to be built
#[derive(Debug, Clone)]
pub struct Slot {
    pub knob: usize,
    pub chain: Chain,
    pub neutral: Neutral,
    /// Beat length, if it differs from the chain's
    pub beats: Option<f32>,
}

/// Values of one effect, shared by its copies
struct Def {
    kind: &'static EffectKind,
    on: bool,
    mix: f32,
    base: Vec<Setting>,
    /// Smoothed position on each scale
    units: Vec<f32>,
    /// Real values for the effect
    values: Vec<f32>,
    mix_now: f32,
}

impl Def {
    /// Move towards the targets. `snap` arrives at once.
    fn update(&mut self, index: usize, routes: &[Route], audio: &[Route], out: f32, amount: f32, beats: f32, bpm: f32, snap: bool) {
        let depth = swing_depth(amount);
        let real = |s: Setting| match s {
            Setting::Plain(v) => v,
            Setting::Time(t) => t.beats(beats, bpm),
        };
        for (p, spec) in self.kind.params.iter().enumerate() {
            let mut value = real(self.base[p]);
            if spec.is_stepped() {
                self.values[p] = value;
                continue;
            }
            let own = spec.to_unit(value);
            let target = follow(routes.iter().filter(|r| r.moves(index, Some(p))), own, amount, |s| spec.to_unit(real(s)));
            if spec.kind == Kind::Time {
                // Effects change their times without clicks on their own
                if target != own {
                    value = spec.from_unit(target);
                }
                self.values[p] = value;
                continue;
            }
            let off = target - self.units[p];
            let mut audio = audio.iter().filter(|r| r.moves(index, Some(p))).peekable();
            if audio.peek().is_some() {
                self.units[p] = if snap { target } else { self.units[p] + off * SMOOTH };
                self.values[p] = spec.from_unit(swing(audio, own, self.units[p], out, depth, true, |s| spec.to_unit(real(s))));
            } else if off != 0.0 || snap {
                self.units[p] = if snap || off.abs() < 1e-4 { target } else { self.units[p] + off * SMOOTH };
                self.values[p] = spec.from_unit(self.units[p]);
            }
        }
        let plain = |s| if let Setting::Plain(v) = s { v } else { 0.0 };
        let mut mix = follow(routes.iter().filter(|r| r.moves(index, None)), self.mix, amount, plain);
        let mut audio = audio.iter().filter(|r| r.moves(index, None)).peekable();
        if audio.peek().is_some() {
            mix = swing(audio, self.mix, mix, out, depth, false, plain);
        }
        if !self.on {
            mix = 0.0;
        }
        let off = mix - self.mix_now;
        self.mix_now = if snap || off.abs() < 1e-4 { mix } else { self.mix_now + off * SMOOTH };
    }
}

/// 1 - exp(-TICK / (SMOOTH_MS · 48))
const SMOOTH: f32 = 0.054;
const _: () = assert!(SMOOTH_MS == 12.0 && TICK == 32);

/// Delays audio by the latency of an external effect
struct Hold {
    buffer: Vec<StereoSample>,
    at: usize,
}

impl Hold {
    fn new(frames: usize) -> Self {
        Self { buffer: vec![StereoSample::silence(); frames], at: 0 }
    }

    #[inline]
    fn process(&mut self, audio: &mut [StereoSample]) {
        if self.buffer.is_empty() {
            return;
        }
        for s in audio {
            std::mem::swap(s, &mut self.buffer[self.at]);
            self.at = (self.at + 1) % self.buffer.len();
        }
    }
}

/// One running effect
struct Unit {
    def: usize,
    fx: Box<dyn Effect>,
    dry: Ramp,
    wet: Ramp,
    /// Frames since the effect was last heard
    unheard: usize,
    hold: Hold,
}

impl Unit {
    fn run(&mut self, defs: &[Def], ctx: &Ctx, audio: &mut [StereoSample], live: &mut Option<LiveSender>) {
        let def = &defs[self.def];
        let n = audio.len();
        let mix = def.mix_now;
        let (dry, wet) = match def.kind.mix {
            Mix::Cross => (1.0 - mix, mix),
            Mix::Add => ((2.0 - 2.0 * mix).min(1.0), (2.0 * mix).min(1.0)),
            Mix::Own => (0.0, 1.0),
        };
        if mix > 0.0 {
            self.unheard = 0;
        } else if self.unheard < 2 * TICK {
            // The ramps need a moment to reach zero
            self.unheard += n;
            if self.unheard >= 2 * TICK {
                self.fx.reset();
                self.dry = Ramp::new(1.0);
                self.wet = Ramp::new(0.0);
            }
        }
        let mut input = EMPTY;
        input[..n].copy_from_slice(audio);
        if self.unheard >= 2 * TICK {
            self.hold.process(audio);
        } else {
            self.fx.process(&def.values, &Ctx { mix, ..*ctx }, audio);
            let mut through = input;
            self.hold.process(&mut through[..n]);
            self.dry.aim(dry, n);
            self.wet.aim(wet, n);
            for (s, d) in audio.iter_mut().zip(&through) {
                *s = *s * self.wet.next() + *d * self.dry.next();
            }
        }
        if let Some(live) = live {
            live.effect(self.def, &*self.fx, &input[..n], audio);
        }
    }

    fn reset(&mut self) {
        self.fx.reset();
    }
}

/// Stems that are processed together
struct Group {
    stems: [bool; NUM_STEMS],
    /// Where the result goes
    first: usize,
    before: Vec<Unit>,
    split: Option<Crossover>,
    bands: Vec<Vec<Unit>>,
    band_holds: Vec<Hold>,
    after: Vec<Unit>,
    dry: Hold,
}

impl Group {
    fn units(&mut self) -> impl Iterator<Item = &mut Unit> {
        self.before.iter_mut().chain(self.bands.iter_mut().flatten()).chain(&mut self.after)
    }

    fn effects(&mut self, defs: &[Def], ctx: &Ctx, audio: &mut [StereoSample], live: &mut Option<LiveSender>) {
        for u in &mut self.before {
            u.run(defs, ctx, audio, live);
        }
        if let Some(split) = &mut self.split {
            let mut bands = [EMPTY; MAX_BANDS];
            let mut one = [StereoSample::silence(); MAX_BANDS];
            for (i, s) in audio.iter().enumerate() {
                split.process(*s, &mut one);
                for (b, x) in bands.iter_mut().zip(&one).take(self.bands.len()) {
                    b[i] = *x;
                }
            }
            audio.fill(StereoSample::silence());
            for ((band, units), hold) in bands.iter_mut().zip(&mut self.bands).zip(&mut self.band_holds) {
                let band = &mut band[..audio.len()];
                for u in units {
                    u.run(defs, ctx, band, live);
                }
                hold.process(band);
                audio.iter_mut().zip(band).for_each(|(a, b)| *a += *b);
            }
        }
        for u in &mut self.after {
            u.run(defs, ctx, audio, live);
        }
    }
}

pub const MAX_BANDS: usize = 8;

struct Part {
    groups: Vec<Group>,
    /// Stems that are not in this part wait for its latency
    others: [Hold; NUM_STEMS],
    touched: [bool; NUM_STEMS],
}

struct Run {
    knob: usize,
    neutral: Neutral,
    raw: f32,
    /// False until the knob has been at neutral once
    armed: bool,
    beats: f32,
    tails: Tails,
    defs: Vec<Def>,
    /// Left and right half
    routes: [Vec<Route>; 2],
    listener: Option<Listener>,
    parts: Vec<Part>,
    latency: usize,
    gate: f32,
    tail: f32,
    /// Frames without input and output
    quiet: usize,
    /// Quiet for so long that nothing will come without input
    resting: bool,
    asleep: bool,
    /// Half and amount that were last in use, for the tail
    tail_side: bool,
    last: f32,
    /// Frames of silence after the knob returned to neutral
    silent_tail: usize,
    released: usize,
    without_input: usize,
}

/// -1 to 1 for a knob position, 0 within the neutral zone
pub fn knob_amount(raw: f32, neutral: Neutral) -> f32 {
    match neutral {
        Neutral::Middle => {
            let x = raw - 0.5;
            ((x.abs() - NEUTRAL_ZONE).max(0.0) / (0.5 - NEUTRAL_ZONE)).min(1.0).copysign(x)
        }
        Neutral::Zero => ((raw - NEUTRAL_ZONE).max(0.0) / (1.0 - NEUTRAL_ZONE)).min(1.0),
    }
}

impl Run {
    fn turn(&mut self, raw: f32) {
        let before = knob_amount(self.raw, self.neutral);
        self.raw = raw;
        let now = knob_amount(raw, self.neutral);
        // Also armed when a fast turn jumped over neutral
        self.armed |= now == 0.0 || before * now < 0.0;
    }

    fn amount(&self) -> f32 {
        if self.armed { knob_amount(self.raw, self.neutral) } else { 0.0 }
    }

    fn tick(&mut self, stems: &mut [Frame; NUM_STEMS], n: usize, ctx: &Ctx, live: &mut Option<LiveSender>) {
        let amount = self.amount();
        let engaged = amount != 0.0;
        // Also at neutral, so that it knows the music when the knob is turned
        if let Some(l) = &mut self.listener {
            l.listen(stems, n, ctx.bpm);
            if let (Some(live), Some(point)) = (live.as_mut(), l.point()) {
                live.follower(point);
            }
        }
        self.without_input = if ctx.input { 0 } else { self.without_input.saturating_add(n) };
        self.released = if engaged { 0 } else { self.released.saturating_add(n) };
        if self.asleep && (!engaged || !ctx.input) {
            if self.latency > 0 {
                self.pass(stems, n);
            }
            return;
        }
        // At neutral the last half stays in charge while the tail rings
        let right = if engaged { amount > 0.0 } else { self.tail_side };
        let snap = self.asleep;
        self.tail_side = right;
        self.asleep = false;
        let (audio, out) = self.listener.as_ref().map_or((&[][..], 0.0), |l| (&l.routes[..], l.out()));
        for (i, d) in self.defs.iter_mut().enumerate() {
            d.update(i, &self.routes[right as usize], audio, out, if engaged { amount.abs() } else { self.last }, self.beats, ctx.bpm, snap);
        }
        if engaged {
            self.last = amount.abs();
        }

        let gate_step = 1.0 / (GATE_MS * 0.001 * RATE);
        let (gate, tail) = (self.gate, self.tail);
        let toward = |x: f32, up: bool, step: f32| if up { (x + step).min(1.0) } else { (x - step).max(0.0) };
        // Effects with endless feedback stop at some point
        let endless = self.released.max(self.without_input) > LONGEST;
        let tail_up = (engaged || self.tails == Tails::Ring) && !endless;
        let tail_step = if tail_up { gate_step } else { 1.0 / (CUT_MS * 0.001 * RATE) };
        let mut loud = false;
        for part in &mut self.parts {
            for (i, hold) in part.others.iter_mut().enumerate().filter(|(i, _)| !part.touched[*i]) {
                hold.process(&mut stems[i][..n]);
            }
            for group in &mut part.groups {
                let mut dry = EMPTY;
                for (_, stem) in stems.iter_mut().enumerate().filter(|(i, _)| group.stems[*i]) {
                    dry.iter_mut().zip(stem.iter()).take(n).for_each(|(d, s)| *d += *s);
                    *stem = EMPTY;
                }
                let mut wet = dry;
                let mut g = gate;
                for s in &mut wet[..n] {
                    g = toward(g, engaged, gate_step);
                    *s = *s * g;
                }
                group.effects(&self.defs, ctx, &mut wet[..n], live);
                group.dry.process(&mut dry[..n]);
                let (mut g, mut t) = (gate, tail);
                let out = &mut stems[group.first];
                for i in 0..n {
                    g = toward(g, engaged, gate_step);
                    t = toward(t, tail_up, tail_step);
                    let w = wet[i] * t;
                    loud |= w.peak() > SILENCE;
                    out[i] = dry[i] * (1.0 - g) + w;
                }
            }
        }
        for _ in 0..n {
            self.gate = toward(self.gate, engaged, gate_step);
            self.tail = toward(self.tail, tail_up, tail_step);
        }

        self.quiet = if loud || ctx.input { 0 } else { self.quiet + n };
        self.resting = self.quiet >= self.patience(ctx);
        self.silent_tail = if loud || engaged || self.gate > 0.0 { 0 } else { self.silent_tail + n };
        let cut = !tail_up && self.tail == 0.0;
        if cut || self.silent_tail >= self.patience(ctx) {
            self.sleep();
        }
    }

    /// Silence in frames after which nothing is expected: longer than the
    /// gap between two echoes
    fn patience(&self, ctx: &Ctx) -> usize {
        let gap = self.defs.iter().flat_map(|d| d.kind.params.iter().zip(&d.values)).filter(|(s, _)| s.kind == Kind::Time && s.key == "time").map(|(_, v)| *v).fold(0.0, f32::max);
        QUIET + (ctx.frames(gap) as usize).min(12 * QUIET)
    }

    fn sleep(&mut self) {
        self.asleep = true;
        self.silent_tail = 0;
        self.gate = 0.0;
        self.tail = 1.0;
        for g in self.parts.iter_mut().flat_map(|p| &mut p.groups) {
            g.units().for_each(Unit::reset);
            if let Some(s) = &mut g.split {
                s.reset();
            }
        }
    }

    /// Only the latency of external effects
    fn pass(&mut self, stems: &mut [Frame; NUM_STEMS], n: usize) {
        for part in &mut self.parts {
            for (i, hold) in part.others.iter_mut().enumerate().filter(|(i, _)| !part.touched[*i]) {
                hold.process(&mut stems[i][..n]);
            }
            for group in &mut part.groups {
                let mut sum = EMPTY;
                for (_, stem) in stems.iter_mut().enumerate().filter(|(i, _)| group.stems[*i]) {
                    sum.iter_mut().zip(stem.iter()).for_each(|(d, s)| *d += *s);
                    *stem = EMPTY;
                }
                group.dry.process(&mut sum[..n]);
                stems[group.first] = sum;
            }
        }
    }

    fn edit(&mut self, edit: Edit) {
        match edit {
            Edit::Param { effect, param, value } => {
                if let Some(b) = self.defs.get_mut(effect).and_then(|d| d.base.get_mut(param)) {
                    *b = value;
                }
            }
            Edit::Mix { effect, mix } => {
                if let Some(d) = self.defs.get_mut(effect) {
                    d.mix = mix;
                }
            }
            Edit::On { effect, on } => {
                if let Some(d) = self.defs.get_mut(effect) {
                    d.on = on;
                }
            }
            Edit::Split { part, index, hz } => {
                for g in self.parts.get_mut(part).into_iter().flat_map(|p| &mut p.groups) {
                    if let Some(s) = &mut g.split {
                        s.set(index, hz);
                    }
                }
            }
            Edit::Beats(beats) => self.beats = beats,
            Edit::Tails(tails) => self.tails = tails,
            Edit::Neutral(neutral) => {
                if neutral != self.neutral {
                    self.neutral = neutral;
                    self.armed = knob_amount(self.raw, neutral) == 0.0;
                }
            }
            Edit::Route { source, index, route } => {
                let list = match source {
                    Source::Left => Some(&mut self.routes[0]),
                    Source::Right => Some(&mut self.routes[1]),
                    Source::Audio => self.listener.as_mut().map(|l| &mut l.routes),
                };
                if let Some(r) = list.and_then(|l| l.get_mut(index as usize)) {
                    *r = route;
                }
            }
            Edit::Follower { low_cut, high_cut, speed } => {
                if let Some(l) = &mut self.listener {
                    l.set(low_cut, high_cut, speed);
                }
            }
        }
    }
}

/// Chains that run one after the other on the four stems
pub struct Rack {
    chains: Vec<Run>,
    live: Option<LiveSender>,
}

impl Rack {
    /// Build a rack. Loads files and allocates, so never on the audio thread.
    pub fn build(slots: &[Slot], assets: &mut Assets, live: Option<LiveSender>) -> Result<Self, String> {
        // Chains for few stems first: what is mixed by one chain can no
        // longer be told apart by the next.
        let widest = |s: &Slot| s.chain.parts.iter().map(|p| p.stems.len()).max().unwrap_or(0);
        let mut slots: Vec<&Slot> = slots.iter().collect();
        slots.sort_by_key(|s| widest(s));
        // A follower that listens to its own choice of stems needs them separate too
        let uses: Vec<[bool; NUM_STEMS]> = slots
            .iter()
            .flat_map(|s| {
                let heard = &s.chain.follower.stems;
                let follower = (!heard.is_empty()).then(|| std::array::from_fn(|i| heard.iter().any(|h| *h as usize == i)));
                follower.into_iter().chain(s.chain.parts.iter().map(|p| std::array::from_fn(|i| p.has(i))))
            })
            .collect();

        let mut at = 0;
        let mut chains = Vec::new();
        for slot in slots {
            let in_chain = |e: String| format!("{}: {e}", slot.chain.name);
            slot.chain.check().map_err(|e| in_chain(e.to_string()))?;
            at += !slot.chain.follower.stems.is_empty() as usize;
            let mut defs = Vec::new();
            for e in slot.chain.effects() {
                let kind = kind_of(&e.kind).map_err(in_chain)?;
                let base = e.settings(kind).map_err(|(_, e)| in_chain(e))?;
                let n = kind.params.len();
                defs.push(Def { kind, on: e.on, mix: e.mix(kind), base, units: vec![0.0; n], values: vec![0.0; n], mix_now: 0.0 });
            }
            let mut index = 0;
            let mut parts = Vec::new();
            let mut latency = 0;
            for part in &slot.chain.parts {
                let stems: [bool; NUM_STEMS] = uses[at];
                at += 1;
                let units = |assets: &mut Assets, list: &[super::chain::EffectDef], first: usize| -> Result<Vec<Unit>, String> {
                    list.iter()
                        .enumerate()
                        .map(|(i, e)| {
                            let kind = kind_of(&e.kind)?;
                            let fx = if kind.key.contains(':') {
                                super::external::create(kind.key)?
                            } else {
                                (kind.create)(&assets.load(kind, |key| e.asset(key))?)
                            };
                            let hold = Hold::new(fx.latency());
                            Ok(Unit { def: first + i, fx, dry: Ramp::new(1.0), wet: Ramp::new(0.0), unheard: 0, hold })
                        })
                        .collect()
                };
                let delay = |u: &[Unit]| u.iter().map(|u| u.hold.buffer.len()).sum::<usize>();
                let mut groups = Vec::new();
                let mut part_latency = 0;
                for stems in separate(stems, &uses[at..]) {
                    let mut next = index;
                    let before = units(assets, &part.effects, next).map_err(in_chain)?;
                    next += part.effects.len();
                    let mut bands = Vec::new();
                    for band in &part.bands {
                        bands.push(units(assets, band, next).map_err(in_chain)?);
                        next += band.len();
                    }
                    let after = units(assets, &part.after, next).map_err(in_chain)?;
                    let longest = bands.iter().map(|b| delay(b)).max().unwrap_or(0);
                    part_latency = delay(&before) + longest + delay(&after);
                    groups.push(Group {
                        first: stems.iter().position(|s| *s).unwrap_or(0),
                        stems,
                        band_holds: bands.iter().map(|b| Hold::new(longest - delay(b))).collect(),
                        split: (!part.split.is_empty()).then(|| Crossover::new(&part.split)),
                        before,
                        bands,
                        after,
                        dry: Hold::new(part_latency),
                    });
                }
                index += part.all().count();
                latency += part_latency;
                parts.push(Part { groups, others: std::array::from_fn(|_| Hold::new(part_latency)), touched: stems });
            }
            let routes = |right| slot.chain.moves(Source::half(right)).iter().map(|m| Route::new(&slot.chain, m).map_err(in_chain)).collect::<Result<Vec<_>, _>>();
            chains.push(Run {
                knob: slot.knob,
                neutral: slot.neutral,
                raw: if slot.neutral == Neutral::Middle { 0.5 } else { 0.0 },
                armed: false,
                beats: slot.beats.unwrap_or(slot.chain.beats),
                tails: slot.chain.tails,
                routes: [routes(false)?, routes(true)?],
                listener: Listener::new(&slot.chain, live.is_some()).map_err(in_chain)?,
                defs,
                parts,
                latency,
                gate: 0.0,
                tail: 1.0,
                quiet: 0,
                resting: false,
                asleep: true,
                tail_side: true,
                last: 0.0,
                silent_tail: 0,
                released: 0,
                without_input: 0,
            });
        }
        Ok(Self { chains, live })
    }

    /// For tests and tools: a single chain
    pub fn single(chain: &Chain, neutral: Neutral, library: &Path) -> Result<Self, String> {
        Self::build(&[Slot { knob: 0, chain: chain.clone(), neutral, beats: None }], &mut Assets::new(library), None)
    }

    /// Where the knobs are when the rack starts. A chain does nothing until
    /// its knob has been at neutral.
    pub fn adopt(&mut self, raw: &[f32]) {
        for c in &mut self.chains {
            if let Some(raw) = raw.get(c.knob) {
                c.raw = *raw;
                c.armed |= knob_amount(*raw, c.neutral) == 0.0;
            }
        }
    }

    /// Follow the knobs right away
    pub fn arm(&mut self) {
        self.chains.iter_mut().for_each(|c| c.armed = true);
    }

    pub fn turn(&mut self, knob: usize, raw: f32) {
        self.chains.iter_mut().filter(|c| c.knob == knob).for_each(|c| c.turn(raw));
    }

    pub fn edit(&mut self, knob: usize, edit: Edit) {
        self.chains.iter_mut().filter(|c| c.knob == knob).for_each(|c| c.edit(edit));
    }

    /// Delay in frames. Only external effects have one.
    pub fn latency(&self) -> usize {
        self.chains.iter().map(|c| c.latency).sum()
    }

    /// Whether nothing is heard from the chains
    pub fn is_idle(&self) -> bool {
        self.chains.iter().all(|c| c.asleep)
    }

    /// Whether the next buffer can be skipped when it is silent
    pub fn is_resting(&self) -> bool {
        self.chains.iter().all(|c| c.asleep || c.resting)
    }

    /// What the envelope follower of the first chain does now
    pub fn follower(&self) -> Option<super::follower::FollowerPoint> {
        self.chains.first()?.listener.as_ref().map(Listener::now)
    }

    /// Forget all audio
    pub fn reset(&mut self) {
        self.chains.iter_mut().for_each(Run::sleep);
    }

    /// Process the four stems of one buffer in place. Mixed stems end up in
    /// one of their buffers.
    pub fn process(&mut self, stems: &mut [StereoBuffer; NUM_STEMS], clock: &Clock) {
        let frames = stems[0].len();
        let rests = self.chains.iter().all(|c| c.asleep && c.amount() == 0.0 && c.latency == 0);
        if rests && self.chains.iter().all(|c| c.listener.is_none()) {
            return;
        }
        let input = stems.iter().any(|b| b.iter().any(|s| s.left != 0.0 || s.right != 0.0));
        if !input && self.is_resting() && self.latency() == 0 {
            return;
        }
        let _no_denormals = NoDenormals::new();
        let per_frame = clock.beats_per_frame();
        let ctx = Ctx { bpm: clock.bpm as f32, beat: clock.beat, beats_per_frame: per_frame, input, mix: 1.0, stems: None };
        for start in (0..frames).step_by(TICK) {
            let n = TICK.min(frames - start);
            let mut part = [EMPTY; NUM_STEMS];
            for (p, b) in part.iter_mut().zip(stems.iter()) {
                p[..n].copy_from_slice(&b.as_slice()[start..start + n]);
            }
            let came_in = part;
            let ctx = Ctx { beat: clock.beat + per_frame * start as f64, stems: Some(&came_in), ..ctx };
            for c in &mut self.chains {
                c.tick(&mut part, n, &ctx, &mut self.live);
            }
            for (p, b) in part.iter().zip(stems.iter_mut()) {
                b.as_mut_slice()[start..start + n].copy_from_slice(&p[..n]);
            }
        }
        if let Some(live) = self.live.as_mut().filter(|_| !rests) {
            live.pass();
        }
    }
}

/// Split the stems of a part so that every later part finds its stems
/// separate. Stems that all later parts treat alike stay together.
fn separate(stems: [bool; NUM_STEMS], later: &[[bool; NUM_STEMS]]) -> Vec<[bool; NUM_STEMS]> {
    let mut groups: Vec<[bool; NUM_STEMS]> = Vec::new();
    for s in (0..NUM_STEMS).filter(|s| stems[*s]) {
        let same = |g: &&mut [bool; NUM_STEMS]| {
            let other = g.iter().position(|x| *x).unwrap_or(s);
            later.iter().all(|l| l[s] == l[other])
        };
        match groups.iter_mut().find(same) {
            Some(g) => g[s] = true,
            None => groups.push(std::array::from_fn(|i| i == s)),
        }
    }
    groups
}

#[cfg(test)]
#[path = "rack_tests.rs"]
mod tests;
