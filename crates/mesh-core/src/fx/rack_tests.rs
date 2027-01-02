use super::*;
use crate::fx::Chain;

const BPM: f64 = 120.0;

fn chain(body: &str) -> Chain {
    Chain::parse(&format!("name: Test\n{body}")).unwrap_or_else(|e| panic!("{e}"))
}

fn rack(body: &str, neutral: Neutral) -> Rack {
    Rack::single(&chain(body), neutral, Path::new("")).unwrap()
}

/// Run constant levels per stem, returns the last buffer
fn run(rack: &mut Rack, levels: [f32; NUM_STEMS], buffers: usize) -> [StereoBuffer; NUM_STEMS] {
    let mut out = None;
    for _ in 0..buffers {
        let mut stems: [StereoBuffer; NUM_STEMS] = std::array::from_fn(|i| StereoBuffer::from_vec(vec![StereoSample::mono(levels[i]); 256]));
        rack.process(&mut stems, &Clock { bpm: BPM, beat: 0.0 });
        out = Some(stems);
    }
    out.unwrap()
}

fn sum(stems: &[StereoBuffer; NUM_STEMS]) -> f32 {
    stems.iter().map(|s| s[255].left).sum()
}

const GAIN: &str = "parts:\n- stems: [drums]\n  effects:\n  - use: utility\nknob:\n  left:\n  - set: utility.gain\n    to: -60\n  right:\n  - set: utility.gain\n    to: 20\n    range: [0, 0.5]\n";

#[test]
fn halves_ranges_and_other_stems() {
    let mut r = rack(GAIN, Neutral::Middle);
    r.turn(0, 0.5);
    let at = |r: &mut Rack, raw: f32| {
        r.turn(0, raw);
        let out = run(r, [0.1, 0.01, 0.1, 0.1], 100);
        assert_eq!(out[0][255].left, 0.1);
        out[1][255].left
    };
    assert_eq!(at(&mut r, 0.51), 0.01);
    assert!((at(&mut r, 1.0) - 0.1).abs() < 1e-3);
    assert!((at(&mut r, 0.76) - 0.1).abs() < 1e-3, "the range ends in the middle");
    assert!(at(&mut r, 0.0) < 1e-4);
    assert_eq!(at(&mut r, 0.5), 0.01);
}

#[test]
fn a_new_chain_waits_for_neutral() {
    for (neutral, rest) in [(Neutral::Middle, 0.5), (Neutral::Zero, 0.0)] {
        let mut r = rack(GAIN, neutral);
        r.adopt(&[0.9; 4]);
        r.turn(0, 0.95);
        assert_eq!(run(&mut r, [0.01; 4], 50)[1][255].left, 0.01);
        r.turn(0, rest);
        r.turn(0, 1.0);
        assert!(run(&mut r, [0.01; 4], 50)[1][255].left > 0.09);
    }
    // A fast turn over the middle counts too
    let mut r = rack(GAIN, Neutral::Middle);
    r.adopt(&[0.1; 4]);
    r.turn(0, 1.0);
    assert!(run(&mut r, [0.01; 4], 50)[1][255].left > 0.09);
}

#[test]
fn bands_add_up_to_the_input() {
    let body = "parts:\n- split: [150, 2000]\n  bands:\n  - []\n  - [{use: utility, id: a}]\n  - [{use: utility, id: b}]\nknob:\n  right:\n  - set: a.gain\n    to: 0\n";
    let mut r = rack(body, Neutral::Zero);
    r.arm();
    r.turn(0, 1.0);
    let hz = |f: f32| {
        let (mut r_in, mut r_out) = (0.0, 0.0);
        let mut r = rack(body, Neutral::Zero);
        r.arm();
        r.turn(0, 1.0);
        for b in 0..100 {
            let x: Vec<_> = (0..256).map(|i| StereoSample::mono((std::f32::consts::TAU * f * (b * 256 + i) as f32 / RATE).sin())).collect();
            let mut stems: [StereoBuffer; NUM_STEMS] = std::array::from_fn(|i| if i == 0 { StereoBuffer::from_vec(x.clone()) } else { StereoBuffer::silence(256) });
            r.process(&mut stems, &Clock { bpm: BPM, beat: 0.0 });
            if b > 20 {
                r_in += x.iter().map(|s| s.left * s.left).sum::<f32>();
                r_out += stems[0].iter().map(|s| s.left * s.left).sum::<f32>();
            }
        }
        10.0 * (r_out / r_in).log10()
    };
    for f in [60.0, 150.0, 700.0, 2_000.0, 8_000.0] {
        assert!(hz(f).abs() < 0.1, "{f}: {}", hz(f));
    }
}

#[test]
fn stems_stay_apart_for_later_chains() {
    assert_eq!(separate([true; 4], &[]), vec![[true; 4]]);
    assert_eq!(separate([true, false, true, true], &[[true, true, false, false]]), vec![[true, false, false, false], [false, false, true, true]]);
    // Two chains that overlap: each stem gets exactly its own gains
    let gain = |stems: &str, db: f32| chain(&format!("parts:\n- stems: {stems}\n  effects:\n  - use: utility\nknob:\n  right:\n  - set: utility.gain\n    to: {db}\n"));
    let slot = |knob, chain| Slot { knob, chain, neutral: Neutral::Zero, beats: None };
    let mut r = Rack::build(&[slot(0, gain("[drums, bass, other]", 20.0)), slot(1, gain("[vocals, drums]", -60.0))], &mut Assets::new(Path::new("")), None).unwrap();
    r.arm();
    r.turn(0, 1.0);
    r.turn(1, 1.0);
    let out = run(&mut r, [0.1, 0.1, 0.001, 0.002], 100);
    assert!((sum(&out) - 0.03).abs() < 1e-3, "{}", sum(&out));
}

const ECHO: &str = "parts:\n- effects:\n  - use: echo\n    time: 200ms\n    feedback: 0.6\nknob:\n  right:\n  - set: echo.mix\n    from: 0.4\n    to: 0.5\n";

/// Loudest sample of `ms` milliseconds with this input level
fn listen(r: &mut Rack, level: f32, ms: usize) -> f32 {
    (0..ms * 48 / 256).map(|i| {
        let x = if i % 2 == 0 { level } else { -level };
        run(r, [x, 0.0, 0.0, 0.0], 1).iter().map(|b| b.iter().fold(0.0f32, |m, s| m.max(s.peak()))).fold(0.0, f32::max)
    }).fold(0.0, f32::max)
}

#[test]
fn tails_ring_or_are_cut() {
    for (tails, rings) in [("ring", true), ("cut", false)] {
        let mut r = rack(&format!("tails: {tails}\n{ECHO}"), Neutral::Middle);
        r.turn(0, 0.5);
        r.turn(0, 1.0);
        listen(&mut r, 0.5, 1_000);
        r.turn(0, 0.5);
        listen(&mut r, 0.0, 100);
        assert_eq!(listen(&mut r, 0.0, 500) > 0.02, rings);
        listen(&mut r, 0.0, 8_000);
        assert!(r.is_idle());
        // Nothing old comes back
        r.turn(0, 1.0);
        assert!(listen(&mut r, 0.0, 500) == 0.0);
    }
}

#[test]
fn changes_while_it_plays() {
    let mut r = rack(ECHO, Neutral::Zero);
    r.arm();
    r.turn(0, 1.0);
    let effect = 0;
    let param = kind_of("echo").unwrap().param("feedback").unwrap();
    r.edit(0, Edit::Param { effect, param, value: Setting::Plain(0.0) });
    listen(&mut r, 0.5, 1_000);
    listen(&mut r, 0.0, 300);
    assert!(listen(&mut r, 0.0, 300) < 1e-3, "no second repeat without feedback");
    // Wrong places are ignored
    r.edit(0, Edit::On { effect: 9, on: false });
    r.edit(3, Edit::Beats(2.0));
}

/// Chain of everything, with the knob turned back and forth: finite, bounded
#[test]
fn default_chains_survive_a_wild_knob() {
    for text in [include_str!("chains/reverb-wash.yaml"), include_str!("chains/drum-suspend.yaml"), include_str!("chains/mid-band.yaml"), include_str!("chains/build-up.yaml")] {
        let chain = Chain::parse(text).unwrap();
        let material = crate::fx::analyse::Material::example(174.0, 16);
        let out = crate::fx::analyse::render(&chain, Path::new(""), &material, 2.0, |beat| (beat * 2.3).sin() as f32 * 1.2).unwrap().audio;
        let peak = out.iter().fold(0.0f32, |m, s| if s.peak().is_finite() { m.max(s.peak()) } else { f32::INFINITY });
        assert!(peak < 4.0, "{}: {peak}", chain.name);
    }
}

#[test]
fn the_follower_adds_to_the_knob() {
    let body = "parts:\n- stems: [drums]\n  effects:\n  - use: utility\nknob:\n  right:\n  - set: utility.gain\n    to: -20\nfollower:\n  low_cut: 20\n  moves:\n  - set: utility.gain\n    to: -12\n";
    let mut r = rack(body, Neutral::Middle);
    let gain = |r: &mut Rack, loud: bool| {
        let level = if loud { 0.1 } else { 0.003 };
        let mut heard = 0.0;
        for b in 0..40 {
            let x: Vec<_> = (0..256).map(|i| StereoSample::mono(if (b * 256 + i) / 64 % 2 == 0 { level } else { -level })).collect();
            let mut stems: [StereoBuffer; NUM_STEMS] = std::array::from_fn(|i| if i == 1 { StereoBuffer::from_vec(x.clone()) } else { StereoBuffer::silence(256) });
            r.process(&mut stems, &Clock { bpm: BPM, beat: 0.0 });
            heard = crate::fx::dsp::db(stems[1].iter().map(|s| s.peak()).fold(0.0, f32::max) / level);
        }
        heard
    };
    // It learns at neutral, where nothing changes
    r.turn(0, 0.5);
    for i in 0..20 {
        assert_eq!(gain(&mut r, i % 2 == 0), 0.0);
    }
    r.turn(0, 1.0);
    let (loud, quiet) = (gain(&mut r, true), gain(&mut r, false));
    assert!((quiet + 20.0).abs() < 3.0 && loud < quiet - 7.0, "{loud} {quiet}");
}

#[test]
fn a_swing_keeps_its_way_at_the_ends() {
    let c = chain("parts:\n- effects:\n  - use: utility\nfollower:\n  moves:\n  - set: utility.width\n    to: 2\n");
    let route = Route::new(&c, &c.follower.moves[0]).unwrap();
    let at = |now: f32, out: f32| swing([&route].into_iter(), 0.5, now, out, 1.0, true, |_| 0.8);
    assert!((at(0.2, 0.0) - 0.2).abs() < 1e-6 && (at(0.2, 1.0) - 0.5).abs() < 1e-6);
    assert!((at(1.0, 0.0) - 0.7).abs() < 1e-6 && (at(1.0, 1.0) - 1.0).abs() < 1e-6);
}

/// Drums move an effect on the bass, also when a chain before it mixes all stems
#[test]
fn the_follower_hears_only_its_stems() {
    let wide = chain("parts:\n- effects:\n  - use: utility\nknob:\n  right:\n  - set: utility.gain\n    to: 0\n");
    let ducked = chain("parts:\n- stems: [bass]\n  effects:\n  - use: utility\nfollower:\n  stems: [drums]\n  low_cut: 20\n  moves:\n  - set: utility.gain\n    to: -40\n");
    let slot = |knob, chain| Slot { knob, chain, neutral: Neutral::Zero, beats: None };
    let mut r = Rack::build(&[slot(0, wide), slot(1, ducked)], &mut Assets::new(Path::new("")), None).unwrap();
    r.arm();
    r.turn(0, 1.0);
    r.turn(1, 1.0);
    let mut out = |drums: f32| {
        for b in 0..60 {
            let tone = |level: f32| StereoBuffer::from_vec((0..256).map(|i| StereoSample::mono(if (b * 256 + i) / 64 % 2 == 0 { level } else { -level })).collect());
            r.process(&mut [0.0, drums, 0.1, 0.0].map(tone), &Clock { bpm: BPM, beat: 0.0 });
        }
        r.chains.iter().find_map(|c| c.listener.as_ref()).unwrap().out()
    };
    for _ in 0..8 {
        out(0.2);
        out(0.01);
    }
    let (loud, quiet) = (out(0.2), out(0.01));
    assert!(loud > 0.75 && quiet < 0.25, "{loud} {quiet}");
}

/// The bass makes room for the drums, also when the drums are not in the chain's part
#[test]
fn sidechain_hears_other_stems() {
    let mut r = rack("parts:\n- stems: [bass]\n  effects:\n  - use: sidechain\n    amount: 12\n", Neutral::Middle);
    r.turn(0, 0.5);
    r.turn(0, 1.0);
    let alone = run(&mut r, [0.0, 0.0, 0.1, 0.0], 400);
    assert!((alone[2][255].left - 0.1).abs() < 1e-3);
    let pushed = run(&mut r, [0.0, 0.5, 0.1, 0.0], 400);
    assert!(pushed[2][255].left < 0.03, "{}", pushed[2][255].left);
    assert_eq!(pushed[1][255].left, 0.5);
}
