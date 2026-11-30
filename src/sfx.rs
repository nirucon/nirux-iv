//! Sound effects for the same synthesiser: short programs of sweeps on the
//! two effect voices. Each segment glides its frequency smoothly (per
//! sample) and its volume per 5 ms step; a busy voice is taken over only by
//! an effect of the same or higher priority, so a laser never cuts off an
//! explosion.
use crate::synth::{Synth, Wave, MUSIC_VOICES};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    /// The signal off the shield.
    Shield,
    /// A brick of noise hit but not broken.
    Hit,
    /// A brick of noise broken.
    Break,
    /// The firewall, a lock or a deflector: nothing breaks.
    Wall,
    /// The signal off the field's edge.
    Edge,
    Launch,
    /// An explosive packet goes off.
    Explode,
    /// A guardian falls.
    ExplodeBig,
    /// A power-up caught.
    Power,
    /// A daemon icon caught.
    Daemon,
    /// A weapon caught.
    Arm,
    /// The visor beam's twin shots.
    Beam,
    /// The pulse charging.
    Charge,
    /// The charged pulse let go.
    Pulse,
    /// Homing bits away.
    Homing,
    /// The scythe's sweep.
    Scythe,
    /// A bit caught.
    Bit,
    /// Through a portal.
    Portal,
    /// A glass pane shatters.
    Glass,
    /// A mirror sends the signal back.
    Mirror,
    /// A fork brick splits.
    Split,
    /// A cron bell rings.
    Bell,
    /// A static seed regrows a brick.
    Regrow,
    /// The wall moves down a row.
    Descend,
    /// The safety net catches the signal.
    Net,
    /// A guardian hit where it hurts.
    BossHit,
    /// A guardian hit where it does not.
    BossClang,
    /// A guardian fires.
    BossShot,
    /// The shield is struck and stunned.
    Stun,
    /// ECHO's signal lost: the scarf burns.
    Lost,
    /// A wall cleared.
    Clear,
    ExtraLife,
    MenuMove,
    MenuSelect,
    Tally,
    Clang,
}

#[derive(Clone, Copy, Debug)]
pub struct Seg {
    pub wave: Wave,
    pub f0: f32,
    pub f1: f32,
    pub ms: f32,
    pub v0: f32,
    pub v1: f32,
    pub pw: f32,
}

const fn s(wave: Wave, f0: f32, f1: f32, ms: f32, v0: f32, v1: f32, pw: f32) -> Seg {
    Seg {
        wave,
        f0,
        f1,
        ms,
        v0,
        v1,
        pw,
    }
}

use Wave::{Noise as N, Pulse as P, Saw as W, Tri as T};

macro_rules! segs {
    ($($e:expr),* $(,)?) => {{
        const S: &[Seg] = &[$($e),*];
        S
    }};
}

pub fn def(x: Sfx) -> (u8, &'static [Seg]) {
    match x {
        Sfx::Shield => (
            2,
            segs![
                s(P, 523.0, 520.0, 20.0, 0.5, 0.4, 0.3),
                s(T, 1046.0, 1040.0, 60.0, 0.4, 0.0, 0.5),
            ],
        ),
        Sfx::Hit => (1, segs![s(P, 1318.0, 1300.0, 40.0, 0.4, 0.0, 0.2)]),
        Sfx::Break => (
            2,
            segs![
                s(P, 1760.0, 1740.0, 25.0, 0.45, 0.4, 0.25),
                s(N, 3000.0, 1200.0, 70.0, 0.35, 0.0, 0.5),
            ],
        ),
        Sfx::Wall => (
            1,
            segs![
                s(P, 220.0, 210.0, 25.0, 0.45, 0.3, 0.1),
                s(T, 110.0, 100.0, 50.0, 0.35, 0.0, 0.5),
            ],
        ),
        Sfx::Edge => (1, segs![s(T, 880.0, 870.0, 30.0, 0.25, 0.0, 0.5)]),
        Sfx::Launch => (
            2,
            segs![
                s(P, 587.0, 1175.0, 80.0, 0.5, 0.4, 0.3),
                s(P, 1175.0, 1760.0, 60.0, 0.4, 0.0, 0.3),
            ],
        ),
        Sfx::Explode => (
            4,
            segs![
                s(N, 3000.0, 1200.0, 40.0, 1.0, 0.8, 0.5),
                s(N, 1200.0, 150.0, 340.0, 0.8, 0.0, 0.5),
            ],
        ),
        Sfx::ExplodeBig => (
            5,
            segs![
                s(N, 4000.0, 900.0, 60.0, 1.0, 1.0, 0.5),
                s(N, 900.0, 50.0, 1100.0, 1.0, 0.0, 0.5),
            ],
        ),
        Sfx::Power => (
            3,
            segs![
                s(P, 784.0, 784.0, 40.0, 0.5, 0.5, 0.25),
                s(P, 1175.0, 1175.0, 40.0, 0.5, 0.5, 0.25),
                s(P, 1568.0, 1568.0, 120.0, 0.5, 0.0, 0.25),
            ],
        ),
        Sfx::Daemon => (
            3,
            segs![
                s(W, 400.0, 300.0, 80.0, 0.5, 0.5, 0.5),
                s(W, 300.0, 140.0, 200.0, 0.5, 0.0, 0.5),
            ],
        ),
        Sfx::Arm => (
            3,
            segs![
                s(P, 392.0, 392.0, 50.0, 0.5, 0.5, 0.15),
                s(P, 587.0, 587.0, 50.0, 0.5, 0.5, 0.15),
                s(W, 784.0, 790.0, 160.0, 0.5, 0.0, 0.5),
            ],
        ),
        Sfx::Beam => (1, segs![s(P, 2400.0, 900.0, 60.0, 0.35, 0.0, 0.15)]),
        Sfx::Charge => (1, segs![s(T, 300.0, 1200.0, 300.0, 0.3, 0.35, 0.5)]),
        Sfx::Pulse => (3, segs![s(W, 1600.0, 200.0, 220.0, 0.7, 0.0, 0.5),]),
        Sfx::Homing => (1, segs![s(P, 1800.0, 2600.0, 90.0, 0.3, 0.0, 0.3)]),
        Sfx::Scythe => (
            3,
            segs![
                s(N, 1500.0, 6000.0, 120.0, 0.6, 0.5, 0.5),
                s(N, 6000.0, 2000.0, 180.0, 0.5, 0.0, 0.5),
            ],
        ),
        Sfx::Bit => (
            1,
            segs![
                s(P, 2093.0, 2093.0, 30.0, 0.35, 0.35, 0.25),
                s(P, 3136.0, 3136.0, 60.0, 0.3, 0.0, 0.25),
            ],
        ),
        Sfx::Portal => (
            2,
            segs![
                s(T, 200.0, 1600.0, 100.0, 0.6, 0.5, 0.5),
                s(P, 1600.0, 400.0, 100.0, 0.5, 0.0, 0.3),
            ],
        ),
        Sfx::Glass => (
            2,
            segs![
                s(N, 8000.0, 8000.0, 30.0, 0.6, 0.3, 0.5),
                s(T, 3520.0, 3400.0, 160.0, 0.4, 0.0, 0.5),
            ],
        ),
        Sfx::Mirror => (2, segs![s(T, 2637.0, 1318.0, 120.0, 0.45, 0.0, 0.5)]),
        Sfx::Split => (2, segs![s(P, 300.0, 900.0, 90.0, 0.45, 0.0, 0.15)]),
        // A bell: a bright strike that rings out low.
        Sfx::Bell => (
            5,
            segs![
                s(P, 1568.0, 1560.0, 30.0, 0.8, 0.6, 0.12),
                s(T, 392.0, 390.0, 1400.0, 0.9, 0.0, 0.5),
            ],
        ),
        Sfx::Regrow => (
            2,
            segs![
                s(N, 5000.0, 5000.0, 60.0, 0.35, 0.2, 0.5),
                s(P, 220.0, 440.0, 120.0, 0.3, 0.0, 0.2),
            ],
        ),
        Sfx::Descend => (
            3,
            segs![
                s(P, 98.0, 90.0, 160.0, 0.6, 0.5, 0.2),
                s(N, 400.0, 150.0, 200.0, 0.4, 0.0, 0.5),
            ],
        ),
        Sfx::Net => (
            3,
            segs![
                s(T, 330.0, 660.0, 80.0, 0.6, 0.5, 0.5),
                s(P, 660.0, 990.0, 120.0, 0.5, 0.0, 0.3),
            ],
        ),
        Sfx::BossHit => (
            4,
            segs![
                s(P, 220.0, 110.0, 60.0, 0.8, 0.6, 0.1),
                s(N, 1500.0, 300.0, 160.0, 0.6, 0.0, 0.5),
            ],
        ),
        Sfx::BossClang => (
            2,
            segs![
                s(P, 1500.0, 1400.0, 20.0, 0.5, 0.4, 0.1),
                s(T, 700.0, 650.0, 90.0, 0.4, 0.0, 0.5),
            ],
        ),
        Sfx::BossShot => (2, segs![s(W, 600.0, 200.0, 140.0, 0.4, 0.0, 0.5)]),
        Sfx::Stun => (
            4,
            segs![
                s(N, 2000.0, 2000.0, 60.0, 0.8, 0.6, 0.5),
                s(P, 150.0, 80.0, 300.0, 0.6, 0.0, 0.4),
            ],
        ),
        Sfx::Lost => (
            6,
            segs![
                s(W, 900.0, 600.0, 80.0, 0.8, 0.8, 0.5),
                s(T, 600.0, 80.0, 700.0, 0.9, 0.0, 0.5),
            ],
        ),
        Sfx::Clear => (
            6,
            segs![
                s(P, 587.0, 587.0, 80.0, 0.6, 0.6, 0.5),
                s(P, 880.0, 880.0, 80.0, 0.6, 0.6, 0.5),
                s(P, 1175.0, 1175.0, 160.0, 0.6, 0.6, 0.4),
                s(P, 1397.0, 1397.0, 80.0, 0.6, 0.6, 0.4),
                s(P, 1175.0, 1175.0, 80.0, 0.6, 0.6, 0.4),
                s(P, 932.0, 932.0, 400.0, 0.6, 0.0, 0.3),
            ],
        ),
        Sfx::ExtraLife => (
            4,
            segs![
                s(P, 587.0, 587.0, 70.0, 0.6, 0.6, 0.5),
                s(P, 880.0, 880.0, 70.0, 0.6, 0.6, 0.5),
                s(P, 1175.0, 1175.0, 70.0, 0.6, 0.6, 0.5),
                s(P, 1760.0, 1760.0, 300.0, 0.6, 0.0, 0.5),
            ],
        ),
        Sfx::MenuMove => (1, segs![s(T, 1400.0, 1300.0, 35.0, 0.6, 0.0, 0.5)]),
        Sfx::MenuSelect => (
            2,
            segs![
                s(P, 587.0, 587.0, 60.0, 0.6, 0.6, 0.5),
                s(P, 1175.0, 1175.0, 150.0, 0.6, 0.0, 0.5),
            ],
        ),
        Sfx::Tally => (1, segs![s(P, 2200.0, 2200.0, 25.0, 0.4, 0.0, 0.3)]),
        Sfx::Clang => (
            2,
            segs![
                s(P, 1500.0, 1400.0, 20.0, 0.5, 0.4, 0.1),
                s(T, 700.0, 650.0, 90.0, 0.4, 0.0, 0.5),
            ],
        ),
    }
}

/// Every effect, for the tests.
pub const ALL: &[Sfx] = &[
    Sfx::Shield,
    Sfx::Hit,
    Sfx::Break,
    Sfx::Wall,
    Sfx::Edge,
    Sfx::Launch,
    Sfx::Explode,
    Sfx::ExplodeBig,
    Sfx::Power,
    Sfx::Daemon,
    Sfx::Arm,
    Sfx::Beam,
    Sfx::Charge,
    Sfx::Pulse,
    Sfx::Homing,
    Sfx::Scythe,
    Sfx::Bit,
    Sfx::Portal,
    Sfx::Glass,
    Sfx::Mirror,
    Sfx::Split,
    Sfx::Bell,
    Sfx::Regrow,
    Sfx::Descend,
    Sfx::Net,
    Sfx::BossHit,
    Sfx::BossClang,
    Sfx::BossShot,
    Sfx::Stun,
    Sfx::Lost,
    Sfx::Clear,
    Sfx::ExtraLife,
    Sfx::MenuMove,
    Sfx::MenuSelect,
    Sfx::Tally,
    Sfx::Clang,
];

#[derive(Clone, Debug, Default)]
pub struct Slot {
    segs: Option<&'static [Seg]>,
    seg: usize,
    t: f32,
    prio: u8,
}

/// 5 ms steps.
pub const STEP_MS: f32 = 5.0;

pub fn start(slots: &mut [Slot; 2], synth: &mut Synth, x: Sfx) {
    let (prio, segs) = def(x);
    // A free voice, else the lower priority one, else nothing.
    let pick = (0..2).find(|&i| slots[i].segs.is_none()).or_else(|| {
        let i = if slots[0].prio <= slots[1].prio { 0 } else { 1 };
        (slots[i].prio <= prio).then_some(i)
    });
    let Some(i) = pick else {
        return;
    };
    slots[i] = Slot {
        segs: Some(segs),
        seg: 0,
        t: 0.0,
        prio,
    };
    let v = &mut synth.v[MUSIC_VOICES + i];
    v.env.set(0, 0, 15, 3);
    v.retrigger();
    apply(&slots[i], v, true);
}

fn apply(slot: &Slot, v: &mut crate::synth::Voice, new_seg: bool) {
    let Some(segs) = slot.segs else {
        return;
    };
    let g = segs[slot.seg];
    let k = (slot.t / g.ms.max(1.0)).min(1.0);
    v.vol = g.v0 + (g.v1 - g.v0) * k;
    if new_seg {
        v.wave = g.wave;
        v.pw = g.pw;
        v.freq = g.f0;
        let samples = (g.ms / 1000.0 * crate::synth::RATE as f32).max(1.0);
        v.fmul = (g.f1 / g.f0).powf(1.0 / samples);
    }
}

/// Advance every effect by one 5 ms step.
pub fn step(slots: &mut [Slot; 2], synth: &mut Synth) {
    for (i, slot) in slots.iter_mut().enumerate() {
        let v = &mut synth.v[MUSIC_VOICES + i];
        let Some(segs) = slot.segs else {
            continue;
        };
        slot.t += STEP_MS;
        let mut new_seg = false;
        if slot.t >= segs[slot.seg].ms {
            slot.t = 0.0;
            slot.seg += 1;
            new_seg = true;
            if slot.seg >= segs.len() {
                slot.segs = None;
                slot.prio = 0;
                v.set_gate(false);
                v.fmul = 1.0;
                continue;
            }
        }
        apply(slot, v, new_seg);
    }
}
