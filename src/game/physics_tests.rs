//! The rules of the simulation, one by one: the signal never passes
//! through a brick at any speed, the shield's angles, the flattest angle,
//! the anti-stall, every kind of brick, every power-up and weapon, the
//! guardians, and that a run replays exactly.
use super::*;
use crate::game::boss::{self, Boss};
use crate::game::bot::Bot;
use crate::game::walls::{self, BossK};

/// An empty field with one far-away brick so it does not count as
/// cleared, on a stage where every weapon can drop.
fn blank() -> World {
    let mut w = World::new(21, Difficulty::Normal, 7);
    for r in 0..ROWS {
        for c in 0..COLS {
            w.cells[r][c] = Cell::EMPTY;
            w.orig[r][c] = false;
        }
    }
    w.row_vel = [0.0; ROWS];
    w.row_off = [0.0; ROWS];
    let mut keep = Cell::of(K::Hard, 250, 0);
    keep.flash = 0;
    w.cells[0][0] = keep;
    w.balls.clear();
    w.count();
    w
}

fn ball(x: f32, y: f32, dx: f32, dy: f32) -> Ball {
    let l = (dx * dx + dy * dy).sqrt();
    Ball {
        x,
        y,
        dx: dx / l,
        dy: dy / l,
        held: None,
        held_t: 0,
        cd: 0,
        trail: [(x, y); 5],
    }
}

/// The shield follows the first signal, like a perfect player.
fn follow(w: &World) -> Ctl {
    let x = w.balls.first().map(|b| b.x).unwrap_or(w.shield_x);
    Ctl {
        dx: x - w.shield_x,
        ..Ctl::default()
    }
}

fn centre(w: &World, r: usize, c: usize) -> (f32, f32) {
    let (x, y, _, _) = w.cell_rect(r, c);
    (x + 8.0, y + 4.0)
}

#[test]
fn the_signal_never_passes_a_wall_at_any_speed_or_angle() {
    for speed in [2.0f32, 4.0, 6.5] {
        for heavy in [false, true] {
            for k in 0..9 {
                let a = -0.9 + k as f32 * 0.225;
                let mut w = blank();
                for c in 0..COLS {
                    w.cells[8][c] = Cell::of(K::Wall, 1, 0);
                }
                w.speed = speed;
                w.max_speed = 9.0;
                if heavy {
                    w.timers[T::Heavy as usize] = 100_000;
                }
                w.balls.push(ball(128.0, 150.0, a.sin(), -a.cos()));
                let bottom = w.gy0() + 9.0 * CH;
                for _ in 0..900 {
                    let c = follow(&w);
                    w.step(&c);
                    for b in &w.balls {
                        assert!(
                            b.y - w.ball_r() >= bottom - 0.01,
                            "speed {speed} heavy {heavy} angle {a}: through the wall at {:?}",
                            (b.x, b.y)
                        );
                        assert!(w.cell_hit(b.x, b.y, w.ball_r()).is_none(), "inside a cell");
                    }
                    if w.balls.is_empty() {
                        break;
                    }
                }
            }
        }
    }
}

#[test]
fn the_signal_never_ends_a_frame_inside_a_brick() {
    for (n, seed) in [(0usize, 1u32), (3, 2), (12, 3), (26, 4), (33, 5)] {
        let mut w = World::new(n, Difficulty::Hard, seed);
        let mut bot = Bot::new(seed);
        w.speed = 6.0;
        w.max_speed = 6.5;
        for _ in 0..3000 {
            let c = bot.ctl(&w);
            w.step(&c);
            for b in &w.balls {
                if b.held.is_none() {
                    assert!(
                        w.cell_hit(b.x, b.y, w.ball_r()).is_none(),
                        "stage {n}: inside a brick at {:?}",
                        (b.x, b.y)
                    );
                }
            }
        }
    }
}

#[test]
fn the_shield_sends_the_signal_by_where_it_lands() {
    for off in [0.0f32, 8.0, -8.0, 16.0, -16.5] {
        let mut w = blank();
        let sx = w.shield_x;
        w.balls.push(ball(sx + off, SHIELD_Y - 6.0, 0.0, 1.0));
        for _ in 0..4 {
            w.step(&Ctl::default());
        }
        let b = &w.balls[0];
        assert!(b.dy < 0.0, "it goes back up");
        let hw = w.half_w() + w.ball_r();
        let expect = (off / hw).clamp(-1.0, 1.0) * 1.047;
        let got = b.dx.atan2(-b.dy);
        assert!(
            (got - expect).abs() < 0.02,
            "offset {off}: {got} not {expect}"
        );
        // Never flatter than 60 degrees from straight up.
        assert!(-b.dy >= 0.49);
    }
}

#[test]
fn the_signal_is_never_flatter_than_the_least_angle() {
    let mut w = blank();
    w.balls.push(ball(30.0, 100.0, -1.0, 0.01));
    for _ in 0..200 {
        let c = follow(&w);
        w.step(&c);
        for b in &w.balls {
            if b.held.is_none() && w.t > 20 {
                assert!(b.dy.abs() >= MIN_DY - 1e-4, "too flat: {:?}", (b.dx, b.dy));
            }
        }
    }
}

#[test]
fn a_stalled_signal_is_nudged_and_then_steered_to_a_brick() {
    // A perfect player under a signal going straight up and down at a
    // firewall stone: without the anti-stall it would never end.
    let mut w = blank();
    w.cells[0][0] = Cell::EMPTY;
    w.cells[5][7] = Cell::of(K::Wall, 1, 0);
    w.cells[2][1] = Cell::of(K::Noise, 1, 0);
    w.count();
    let (x, _) = centre(&w, 5, 7);
    w.shield_x = x;
    w.balls.push(ball(x, 160.0, 0.0, -1.0));
    let mut frames = 0;
    while w.state != State::Cleared && frames < STALL * 8 {
        let c = follow(&w);
        w.step(&c);
        frames += 1;
    }
    assert_eq!(w.state, State::Cleared, "the last brick broke");
    assert!(w.nudges > 0);
    assert!(frames > STALL, "only after a while");
}

#[test]
fn noise_breaks_at_once_and_hardened_noise_cracks_first() {
    let mut w = blank();
    w.cells[3][3] = Cell::of(K::Noise, 1, 2);
    w.cells[3][5] = cell_of(b'3', Difficulty::Normal);
    w.damage(3, 3, 1, false);
    assert_eq!(w.cells[3][3].k, K::Empty);
    for hp in [2, 1] {
        w.damage(3, 5, 1, false);
        assert_eq!((w.cells[3][5].k, w.cells[3][5].hp), (K::Hard, hp));
    }
    w.damage(3, 5, 1, false);
    assert_eq!(w.cells[3][5].k, K::Empty);
    // The heavy signal does two at a time.
    w.cells[4][5] = cell_of(b'2', Difficulty::Normal);
    w.damage(4, 5, 2, false);
    assert_eq!(w.cells[4][5].k, K::Empty);
}

#[test]
fn the_firewall_and_deflectors_never_break_and_locks_need_a_weapon() {
    let mut w = blank();
    w.cells[3][3] = Cell::of(K::Wall, 1, 0);
    w.cells[3][4] = Cell::of(K::DeflA, 1, 0);
    w.cells[3][6] = Cell::of(K::Lock, 2, 0);
    for _ in 0..50 {
        w.damage(3, 3, 3, true);
        w.damage(3, 4, 3, true);
        w.damage(3, 6, 2, false);
    }
    assert_eq!(w.cells[3][3].k, K::Wall);
    assert_eq!(w.cells[3][4].k, K::DeflA);
    assert_eq!(
        w.cells[3][6].k,
        K::Lock,
        "the signal alone cannot open a lock"
    );
    w.damage(3, 6, 1, true);
    w.damage(3, 6, 1, true);
    assert_eq!(w.cells[3][6].k, K::Empty, "a weapon can");
    assert!(!K::Lock.required() && !K::Wall.required());
}

#[test]
fn a_fork_splits_into_two_halves() {
    let mut w = blank();
    w.cells[4][4] = Cell::of(K::Fork, 1, 0);
    w.damage(4, 4, 1, false);
    assert_eq!((w.cells[4][4].k, w.cells[4][4].halves), (K::Half, 3));
    w.damage(4, 4, 1, false);
    assert_eq!(w.cells[4][4].halves, 2);
    w.damage(4, 4, 1, false);
    assert_eq!(w.cells[4][4].k, K::Empty);
}

#[test]
fn an_explosive_packet_clears_its_neighbours_and_sets_off_others() {
    let mut w = blank();
    w.cells[0][0] = Cell::EMPTY;
    w.cells[10][10] = Cell::of(K::Hard, 250, 0);
    for (r, c) in neighbours(5, 5) {
        w.cells[r][c] = Cell::of(K::Noise, 1, 0);
    }
    w.cells[5][6] = Cell::of(K::Bomb, 1, 0);
    w.cells[5][7] = Cell::of(K::Noise, 1, 0);
    w.cells[4][4] = Cell::of(K::Wall, 1, 0);
    w.cells[5][5] = Cell::of(K::Bomb, 1, 0);
    w.destroy(5, 5);
    for _ in 0..20 {
        w.step(&Ctl::default());
    }
    assert_eq!(w.cells[4][4].k, K::Wall, "the firewall holds");
    assert_eq!(w.cells[5][6].k, K::Empty);
    assert_eq!(w.cells[5][7].k, K::Empty, "the second packet went off too");
    assert_eq!(w.cells[6][6].k, K::Empty);
}

#[test]
fn a_static_seed_regrows_what_was_broken_until_it_dies() {
    let mut w = blank();
    w.cells[5][5] = Cell::of(K::Seed, 2, 8);
    w.orig[5][6] = true;
    let every = w.regrow_every;
    for _ in 0..every + 2 {
        w.step(&Ctl::default());
    }
    assert_eq!((w.cells[5][6].k, w.cells[5][6].col), (K::Noise, 8));
    // Only where bricks were.
    assert_eq!(w.cells[5][4].k, K::Empty);
    w.cells[5][6] = Cell::EMPTY;
    w.damage(5, 5, 2, false);
    assert_eq!(w.cells[5][5].k, K::Empty);
    for _ in 0..every * 2 {
        w.step(&Ctl::default());
    }
    assert_eq!(w.cells[5][6].k, K::Empty, "a dead seed grows nothing");
}

#[test]
fn a_mirror_sends_the_signal_back_the_way_it_came() {
    let mut w = blank();
    w.cells[6][7] = Cell::of(K::Mirror, 2, 0);
    let (x, y) = centre(&w, 6, 7);
    w.balls.push(ball(x - 6.0, y + 20.0, 0.3, -1.0));
    let (dx0, dy0) = (w.balls[0].dx, w.balls[0].dy);
    for _ in 0..12 {
        w.step(&Ctl::default());
    }
    let b = &w.balls[0];
    assert!(
        (b.dx + dx0).abs() < 0.02 && (b.dy + dy0).abs() < 0.02,
        "{:?}",
        (b.dx, b.dy)
    );
    assert_eq!(w.cells[6][7].hp, 1, "and it cracked");
}

#[test]
fn a_deflector_bends_the_signal() {
    for k in [K::DeflA, K::DeflB] {
        let mut w = blank();
        w.cells[6][7] = Cell::of(k, 1, 0);
        let (x, y) = centre(&w, 6, 7);
        w.balls.push(ball(x, y + 20.0, 0.0, -1.0));
        for _ in 0..12 {
            w.step(&Ctl::default());
        }
        let b = &w.balls[0];
        assert!(b.dy > 0.0);
        assert!(b.dx.abs() > 0.3, "{k:?} bent it: {:?}", (b.dx, b.dy));
        assert_eq!(w.cells[6][7].k, k);
    }
}

#[test]
fn bits_fall_from_a_bit_brick_and_are_caught_for_points() {
    let mut w = blank();
    w.cells[12][7] = Cell::of(K::Bits, 1, 3);
    w.destroy(12, 7);
    assert_eq!(w.bits.len(), 4);
    let before = w.score;
    for _ in 0..200 {
        let x = w.bits.first().map(|b| b.x).unwrap_or(w.shield_x);
        w.step(&Ctl {
            dx: x - w.shield_x,
            ..Ctl::default()
        });
    }
    assert!(w.score >= before + 50, "at least one bit caught");
}

#[test]
fn portals_carry_the_signal_to_their_partner() {
    let mut w = blank();
    w.cells[12][3] = Cell::of(K::Portal, 1, 0);
    w.cells[2][11] = Cell::of(K::Portal, 1, 0);
    let (x, y) = centre(&w, 12, 3);
    w.balls.push(ball(x, y + 12.0, 0.0, -1.0));
    let (px, py) = centre(&w, 2, 11);
    let mut went = false;
    for _ in 0..20 {
        w.step(&Ctl::default());
        let b = &w.balls[0];
        if (b.x - px).abs() < 12.0 && (b.y - py).abs() < 12.0 {
            went = true;
        }
    }
    assert!(went, "it came out of the other portal");
}

#[test]
fn glass_bends_the_signal_and_shatters() {
    let mut w = blank();
    w.cells[10][7] = Cell::of(K::Glass, 1, 0);
    let (x, y) = centre(&w, 10, 7);
    w.balls.push(ball(x, y + 12.0, 0.2, -1.0));
    let dx0 = w.balls[0].dx;
    for _ in 0..12 {
        w.step(&Ctl::default());
    }
    assert_eq!(w.cells[10][7].k, K::Empty);
    assert!(w.balls[0].dx > dx0 + 0.2, "bent further the way it flew");
    assert!(w.balls[0].dy < 0.0, "and it went on through");
}

#[test]
fn cron_bells_quicken_the_signal_or_shift_the_rows() {
    let find = |name: &str| walls::all().iter().position(|d| d.name == name).unwrap();
    let mut w = World::new(find("CRON"), Difficulty::Normal, 3);
    let (r, c) = (1, 7);
    assert_eq!(w.cells[r][c].k, K::Bell);
    let v = w.ball_speed();
    w.damage(r, c, 1, false);
    assert!(w.timer(T::Tempo) > 0 && w.ball_speed() > v * 1.2);
    let mut w = World::new(find("BELL TOWER"), Difficulty::Normal, 3);
    let row2: Vec<K> = w.cells[2].iter().map(|c| c.k).collect();
    w.damage(1, 3, 1, false);
    let after: Vec<K> = w.cells[2].iter().map(|c| c.k).collect();
    assert_ne!(row2, after, "the rows moved");
    let mut rot = row2.clone();
    rot.rotate_right(1);
    let mut rot2 = row2.clone();
    rot2.rotate_left(1);
    assert!(after == rot || after == rot2, "by one cell");
    let mut w = World::new(find("BLACKOUT"), Difficulty::Normal, 3);
    let (r, c) = (7, 7);
    assert_eq!(w.cells[r][c].k, K::Bell);
    let v = w.ball_speed();
    w.damage(r, c, 1, false);
    assert!(w.ball_speed() < v, "the kind bell slows it");
}

#[test]
fn the_held_signal_rolls_along_the_shield_to_aim() {
    let mut w = blank();
    w.balls.clear();
    w.spawn_held();
    let off0 = w.balls[0].held.unwrap();
    for _ in 0..4 {
        w.step(&Ctl {
            dx: 6.0,
            ..Ctl::default()
        });
    }
    let off1 = w.balls[0].held.unwrap();
    assert!(
        off1 < off0 - 3.0,
        "rolled back as the shield moved: {off0} -> {off1}"
    );
    w.step(&Ctl {
        press: true,
        ..Ctl::default()
    });
    assert!(w.balls[0].dx < -0.1, "and it goes the way it was aimed");
}

#[test]
fn carriers_drop_a_power_up_or_a_weapon() {
    let mut w = blank();
    w.cells[5][5] = cell_of(b'?', Difficulty::Normal);
    w.cells[5][7] = cell_of(b'!', Difficulty::Normal);
    w.destroy(5, 5);
    assert_eq!(w.items.len(), 1);
    assert!(!w.items[0].pw.weapon() && !w.items[0].pw.daemon());
    w.destroy(5, 7);
    assert_eq!(w.items.len(), 2);
    assert!(w.items[1].pw.weapon());
}

#[test]
fn the_reaper_lends_the_scythe_in_its_field() {
    assert_eq!(walls::get(REAPERS_FIELD).name, "REAPERS FIELD");
    assert!(!walls::get(REAPERS_FIELD).reaper.is_empty());
    let mut w = World::new(REAPERS_FIELD, Difficulty::Normal, 1);
    let (r, c) = (0..ROWS)
        .flat_map(|r| (0..COLS).map(move |c| (r, c)))
        .find(|&(r, c)| w.cells[r][c].drop == 2)
        .unwrap();
    w.destroy(r, c);
    assert_eq!(w.items.last().map(|i| i.pw), Some(Pw::Scythe));
    let early = World::new(REAPERS_FIELD - 1, Difficulty::Normal, 1);
    assert!(!early.weapons_open().contains(&Pw::Scythe));
}

#[test]
fn power_ups_fall_onto_the_shield_and_take_effect() {
    let mut w = blank();
    w.balls.push(ball(100.0, 60.0, 0.4, -1.0));
    w.items.push(Item {
        pw: Pw::Wide,
        x: w.shield_x,
        y: 120.0,
    });
    let hw = w.half_w();
    for _ in 0..100 {
        w.step(&Ctl::default());
    }
    assert!(w.items.is_empty());
    assert!(w.half_w() > hw);
    let evs = w.take_events();
    assert!(evs.contains(&Ev::Caught(Pw::Wide)));
}

#[test]
fn every_power_up_does_what_it_says() {
    let fresh = || {
        let mut w = blank();
        w.balls.push(ball(128.0, 100.0, 0.3, -1.0));
        w
    };
    // Fork: three signals.
    let mut w = fresh();
    w.apply(Pw::Fork);
    assert_eq!(w.balls.len(), 3);
    // Wide and shrink.
    let mut w = fresh();
    let hw = w.half_w();
    w.apply(Pw::Wide);
    assert!(w.half_w() > hw);
    w.apply(Pw::Shrink);
    assert!(w.half_w() < hw && w.timer(T::Wide) == 0);
    // Slow and fast.
    let mut w = fresh();
    let v = w.ball_speed();
    w.apply(Pw::Slow);
    assert!(w.ball_speed() < v);
    w.apply(Pw::Fast);
    assert!(w.ball_speed() > v && w.timer(T::Slow) == 0);
    // Heavy: bigger.
    let mut w = fresh();
    w.apply(Pw::Heavy);
    assert_eq!(w.ball_r(), 3.0);
    // Fog: darkness.
    let mut w = fresh();
    assert!(!w.dark());
    w.apply(Pw::Fog);
    assert!(w.dark());
    // Reverse: the controls turn round.
    let mut w = fresh();
    let x = w.shield_x;
    w.apply(Pw::Reverse);
    w.step(&Ctl {
        dx: 5.0,
        ..Ctl::default()
    });
    assert!(w.shield_x < x);
    // Scarf: an extra life is the play layer's; it is reported.
    let mut w = fresh();
    w.apply(Pw::Scarf);
    assert!(w.take_events().contains(&Ev::Caught(Pw::Scarf)));
    // Weapons arm with their ammunition.
    for pw in [Pw::Beam, Pw::Pulse, Pw::Homing, Pw::Scythe] {
        let mut w = fresh();
        w.apply(pw);
        assert_eq!((w.weapon, w.ammo), (Some(pw), pw.ammo()));
    }
}

#[test]
fn hold_catches_the_signal_and_a_click_lets_it_go() {
    let mut w = blank();
    w.apply(Pw::Hold);
    let sx = w.shield_x;
    w.balls.push(ball(sx + 6.0, SHIELD_Y - 10.0, 0.0, 1.0));
    for _ in 0..10 {
        w.step(&Ctl::default());
    }
    assert!(w.balls[0].held.is_some(), "caught");
    w.step(&Ctl {
        dx: 20.0,
        ..Ctl::default()
    });
    let off = w.balls[0].held.expect("still held");
    assert!(
        (w.balls[0].x - (w.shield_x + off)).abs() < 0.01,
        "it rides along"
    );
    w.step(&Ctl {
        press: true,
        ..Ctl::default()
    });
    assert!(w.balls[0].held.is_none() && w.balls[0].dy < 0.0);
}

#[test]
fn pierce_cuts_through_and_heavy_hits_twice() {
    let mut w = blank();
    for r in 6..10 {
        w.cells[r][7] = Cell::of(K::Noise, 1, 0);
    }
    w.apply(Pw::Pierce);
    let (x, _) = centre(&w, 9, 7);
    w.balls.push(ball(x, 120.0, 0.0, -1.0));
    for _ in 0..40 {
        w.step(&Ctl::default());
    }
    assert!(
        (6..10).all(|r| w.cells[r][7].k == K::Empty),
        "all four in one pass"
    );
    let mut w = blank();
    w.cells[8][7] = cell_of(b'2', Difficulty::Normal);
    w.apply(Pw::Heavy);
    let (x, _) = centre(&w, 8, 7);
    w.balls.push(ball(x, 120.0, 0.0, -1.0));
    for _ in 0..30 {
        w.step(&Ctl::default());
    }
    assert_eq!(w.cells[8][7].k, K::Empty, "two hits in one");
}

#[test]
fn magnet_draws_falling_power_ups_and_the_net_saves_once() {
    let mut w = blank();
    w.apply(Pw::Magnet);
    w.items.push(Item {
        pw: Pw::Slow,
        x: 30.0,
        y: 80.0,
    });
    for _ in 0..140 {
        w.step(&Ctl::default());
    }
    assert!(w.timer(T::Slow) > 0, "pulled onto the shield");
    let mut w = blank();
    w.apply(Pw::Net);
    w.shield_x = 220.0;
    w.balls.push(ball(40.0, 170.0, 0.0, 1.0));
    for _ in 0..30 {
        w.step(&Ctl::default());
    }
    assert!(!w.net, "used up");
    assert_eq!(w.balls.len(), 1, "saved");
    assert!(w.balls[0].dy < 0.0);
}

#[test]
fn losing_the_signal_burns_a_life_and_brings_it_back() {
    let mut w = blank();
    w.shield_x = 220.0;
    w.weapon = Some(Pw::Beam);
    w.ammo = 3;
    w.balls.push(ball(40.0, 190.0, 0.0, 1.0));
    let mut lost = false;
    for _ in 0..120 {
        w.step(&Ctl::default());
        lost |= w.take_events().contains(&Ev::Lost);
    }
    assert!(lost);
    assert_eq!(w.lost, 1);
    assert_eq!(w.weapon, None, "the weapon is lost with it");
    assert_eq!(w.balls.len(), 1);
    assert!(
        w.balls[0].held.is_some(),
        "a new signal waits on the shield"
    );
}

#[test]
fn the_visor_beam_fires_twin_shots_that_open_locks() {
    let mut w = blank();
    let hw = w.half_w();
    let sx = w.shield_x;
    let c0 = ((sx - hw + 3.0 - FX0) / CW) as usize;
    w.cells[6][c0] = Cell::of(K::Lock, 2, 0);
    w.apply(Pw::Beam);
    for _ in 0..80 {
        w.step(&Ctl {
            fire: true,
            ..Ctl::default()
        });
    }
    assert_eq!(w.cells[6][c0].k, K::Empty);
    assert!(w.ammo < Pw::Beam.ammo());
}

#[test]
fn a_charged_pulse_cuts_a_column_and_a_quick_one_only_a_brick() {
    let mut w = blank();
    let c = ((w.shield_x - FX0) / CW) as usize;
    for r in 3..8 {
        w.cells[r][c] = Cell::of(K::Noise, 1, 0);
    }
    w.apply(Pw::Pulse);
    for _ in 0..45 {
        w.step(&Ctl {
            fire: true,
            ..Ctl::default()
        });
    }
    for _ in 0..60 {
        w.step(&Ctl::default());
    }
    assert!(
        (3..8).all(|r| w.cells[r][c].k == K::Empty),
        "charged: the whole column"
    );
    for r in 3..8 {
        w.cells[r][c] = Cell::of(K::Noise, 1, 0);
    }
    for _ in 0..5 {
        w.step(&Ctl {
            fire: true,
            ..Ctl::default()
        });
    }
    for _ in 0..60 {
        w.step(&Ctl::default());
    }
    let left = (3..8).filter(|&r| w.cells[r][c].k != K::Empty).count();
    assert_eq!(left, 4, "quick: one brick");
}

#[test]
fn homing_bits_find_a_brick_off_to_the_side_and_the_scythe_cuts_through() {
    let mut w = blank();
    w.cells[0][0] = Cell::EMPTY;
    w.cells[0][14] = Cell::of(K::Hard, 250, 0);
    w.cells[4][1] = Cell::of(K::Noise, 1, 0);
    w.apply(Pw::Homing);
    for _ in 0..200 {
        w.step(&Ctl {
            fire: w.t < 2,
            ..Ctl::default()
        });
    }
    assert_eq!(w.cells[4][1].k, K::Empty);
    let mut w = blank();
    let c = ((w.shield_x - FX0) / CW) as usize;
    for r in 4..12 {
        for cc in c - 1..=c + 1 {
            w.cells[r][cc] = Cell::of(K::Noise, 1, 0);
        }
    }
    w.apply(Pw::Scythe);
    w.step(&Ctl {
        fire: true,
        ..Ctl::default()
    });
    for _ in 0..120 {
        w.step(&Ctl::default());
    }
    let cut = (4..12)
        .flat_map(|r| (c - 1..=c + 1).map(move |cc| (r, cc)))
        .filter(|&(r, cc)| w.cells[r][cc].k == K::Empty)
        .count();
    assert!(cut >= 6, "one sweep cut {cut}");
}

#[test]
fn guardians_are_hurt_only_at_their_weak_points() {
    for k in [BossK::Breacher, BossK::BellDaemon, BossK::Static] {
        let mut w = blank();
        w.boss = Some(Boss::new(k, Difficulty::Normal));
        let b = w.boss.as_ref().unwrap();
        let parts = b.parts();
        let hull = parts.iter().find(|p| !p.weak).unwrap();
        let hp = b.hp;
        let hit = boss::ball_hit(&w, hull.x + 2.0, hull.y + 2.0, 2.0).unwrap();
        boss::damage_from_ball(&mut w, hit, 1);
        assert_eq!(w.boss.as_ref().unwrap().hp, hp, "{k:?}: the hull holds");
        let weak = parts.iter().find(|p| p.weak).unwrap();
        let hit = boss::ball_hit(&w, weak.x + weak.w / 2.0, weak.y + weak.h / 2.0, 2.0).unwrap();
        assert!(hit.weak);
        boss::damage_from_ball(&mut w, hit, 1);
        assert!(
            w.boss.as_ref().unwrap().hp < hp,
            "{k:?}: the weak point hurts"
        );
    }
    // The Static's eye only when open; the Sandglass only on the lit bulb.
    let mut b = Boss::new(BossK::Static, Difficulty::Normal);
    b.open = false;
    assert!(b.parts().iter().all(|p| !p.weak));
    let mut b = Boss::new(BossK::Sandglass, Difficulty::Normal);
    b.flip = 10;
    assert!(
        b.parts().iter().all(|p| !p.weak),
        "turning: nothing to hurt"
    );
}

#[test]
fn the_forkbomb_splits_into_two_then_four() {
    let mut w = blank();
    w.boss = Some(Boss::new(BossK::Forkbomb, Difficulty::Normal));
    let total = w.boss.as_ref().unwrap().hp;
    let mut seen = vec![1];
    for _ in 0..200 {
        let b = w.boss.as_ref().unwrap();
        if b.dead() {
            break;
        }
        let p = b.parts()[0];
        let hit = boss::ball_hit(&w, p.x + p.w / 2.0, p.y + p.h / 2.0, 2.0).unwrap();
        w.boss.as_mut().unwrap().inv = 0;
        boss::damage_from_ball(&mut w, hit, 1);
        let n = w.boss.as_ref().unwrap().bodies.len();
        if *seen.last().unwrap() != n {
            seen.push(n);
        }
    }
    assert!(w.boss.as_ref().unwrap().dead());
    assert!(seen.contains(&2) && seen.contains(&4), "{seen:?}");
    assert!(total > 30);
}

#[test]
fn a_run_replays_exactly() {
    let run = |seed: u32| {
        let mut w = World::new(13, Difficulty::Normal, seed);
        let mut bot = Bot::new(seed);
        for _ in 0..4000 {
            let c = bot.ctl(&w);
            w.step(&c);
        }
        w.fingerprint()
    };
    assert_eq!(run(5), run(5));
    assert_ne!(run(5), run(6));
}

#[test]
fn walls_descend_but_stop_above_the_shield() {
    let find = |name: &str| walls::all().iter().position(|d| d.name == name).unwrap();
    let mut w = World::new(find("SINKING"), Difficulty::Hard, 3);
    w.balls.clear();
    w.balls.push(ball(20.0, 40.0, 0.0, -1.0));
    for _ in 0..60 * 200 {
        w.balls[0] = ball(16.0, 16.0, 0.0, -1.0);
        w.step(&Ctl::default());
    }
    assert!(w.descent > 3, "it came down {}", w.descent);
    let lowest = (0..ROWS)
        .rev()
        .find(|&r| w.cells[r].iter().any(|c| c.k != K::Empty))
        .unwrap();
    assert!(w.gy0() + (lowest + 1) as f32 * CH <= 140.0 + CH);
    assert!(!w.cleared());
}

#[test]
fn moving_rows_stay_in_the_field() {
    let find = |name: &str| walls::all().iter().position(|d| d.name == name).unwrap();
    let mut w = World::new(find("DRIFT"), Difficulty::Hard, 3);
    let mut moved = false;
    for _ in 0..3000 {
        w.step(&Ctl::default());
        for r in 0..ROWS {
            for c in 0..COLS {
                if w.cells[r][c].k != K::Empty {
                    let (x, _, cw, _) = w.cell_rect(r, c);
                    assert!(x >= FX0 - 0.01 && x + cw <= FX1 + 0.01);
                }
            }
            moved |= w.row_off[r].abs() > 16.0;
        }
    }
    assert!(moved);
}
