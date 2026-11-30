//! The autoplay: a player made of rules that steers the shield like a
//! mouse would. It reads the world (never the future), works out where
//! the signal will come down, places the shield so the bounce sends the
//! signal at a brick that is left (or at a guardian's weak point), takes
//! good power-ups when there is time, stays out from under what guardians
//! throw, and fires whatever weapon it holds. The attract mode shows it,
//! and the self test makes it clear every wall and guardian.
use super::common::Rng;
use super::sim::{Ctl, State, World, FX0, FX1, SHIELD_Y, T};
use super::walls::{COLS, ROWS};

pub struct Bot {
    rng: Rng,
    aim: Option<(f32, f32)>,
    /// Frames until the aim is picked again.
    retarget: u32,
    held_wait: u32,
    pulse: u32,
    /// How fast it may move the shield (pixels a frame).
    pub max_speed: f32,
    /// A little hesitation for the attract mode, so it looks human.
    pub sloppy: bool,
}

impl Bot {
    pub fn new(seed: u32) -> Bot {
        Bot {
            rng: Rng::new(seed),
            aim: None,
            retarget: 0,
            held_wait: 0,
            pulse: 0,
            max_speed: 7.0,
            sloppy: false,
        }
    }

    /// A brick (or the weak point) to send the signal at.
    fn pick_aim(&mut self, w: &World, from: f32) -> Option<(f32, f32)> {
        if let Some(b) = &w.boss {
            if let Some(p) = b.weak_point() {
                return Some(p);
            }
        }
        // What the signal can reach in a straight line from the shield.
        let mut seen = w.visible_targets(from, SHIELD_Y - 4.0);
        if seen.is_empty() {
            seen = w.relay_targets(from, SHIELD_Y - 4.0);
        }
        if !seen.is_empty() {
            return Some(seen[self.rng.below(seen.len() as u32) as usize]);
        }
        let mut cells = Vec::new();
        for r in 0..ROWS {
            for c in 0..COLS {
                if w.cells[r][c].k.required() {
                    let (x, y, _, _) = w.cell_rect(r, c);
                    cells.push((x + 8.0, y + 4.0));
                }
            }
        }
        if cells.is_empty() {
            return None;
        }
        if self.rng.chance(0.55) {
            return w.nearest_target(from, SHIELD_Y);
        }
        Some(cells[self.rng.below(cells.len() as u32) as usize])
    }

    pub fn ctl(&mut self, w: &World) -> Ctl {
        let mut c = Ctl::default();
        if w.state == State::Cleared {
            return c;
        }
        let hw = w.half_w();
        let rad = w.ball_r();
        let v = w.ball_speed();
        self.retarget = self.retarget.saturating_sub(1);
        // The aim can go stale: the brick broke or the weak point moved.
        if w.boss.is_some() || self.retarget == 0 {
            self.aim = None;
        }
        // The most urgent signal: the one that reaches the shield first.
        let mut best: Option<(f32, f32)> = None; // (frames, landing x)
        let mut lowest: Option<f32> = None;
        let mut any_free = false;
        for b in &w.balls {
            if b.held.is_some() {
                continue;
            }
            any_free = true;
            if b.dy > 0.05 {
                let dist = SHIELD_Y - rad - b.y;
                let frames = dist / (b.dy * v).max(0.05);
                let land = fold(b.x + b.dx / b.dy * dist, FX0 + rad, FX1 - rad);
                if best.is_none_or(|x| frames < x.0) {
                    best = Some((frames, land));
                }
            } else if lowest.is_none_or(|l| b.x > l) {
                lowest = Some(b.x);
            }
        }
        let mut want = w.shield_x;
        let mut free_time = 999.0;
        if let Some((frames, land)) = best {
            if self.aim.is_none() {
                self.aim = self.pick_aim(w, land);
                self.retarget = 240;
            }
            let u = match self.aim {
                Some((tx, ty)) => {
                    let a = (tx - land).atan2((SHIELD_Y - ty).max(10.0));
                    (a.clamp(-0.95, 0.95) / 1.047).clamp(-0.9, 0.9)
                }
                None => 0.3,
            };
            want = land - u * (hw + rad);
            free_time = frames - (want - w.shield_x).abs() / self.max_speed;
        } else if let Some(x) = lowest {
            want = x;
        }
        // Spare time: take a good power-up, or keep out of the way of what
        // a guardian throws.
        if free_time > 60.0 || !any_free {
            let mut target: Option<f32> = None;
            for it in &w.items {
                if it.pw.daemon() || it.y < 110.0 {
                    continue;
                }
                let t_item = (SHIELD_Y - it.y) / 0.9;
                if t_item < free_time - 20.0 && (it.x - w.shield_x).abs() < self.max_speed * t_item
                {
                    target = Some(it.x);
                    break;
                }
            }
            if let Some(x) = target {
                if any_free {
                    want = x;
                }
            }
        }
        // Keep out from under what a guardian throws, as long as the
        // signal can still be caught.
        let (lo, hi) = match best {
            Some((_, land)) => (land - hw + 2.0, land + hw - 2.0),
            None => (FX0, FX1),
        };
        let mut threats: Vec<f32> = w
            .bolts
            .iter()
            .filter(|b| b.y > 100.0 && b.vy > 0.0)
            .map(|b| {
                let t = (SHIELD_Y - b.y) / b.vy;
                fold(b.x + b.vx * t, FX0 + 2.0, FX1 - 2.0)
            })
            .collect();
        if let Some(bm) = w.boss.as_ref() {
            threats.extend(bm.beams.iter().map(|b| b.0));
        }
        for m in &w.minions {
            if m.y > 110.0 {
                threats.push(m.x);
            }
        }
        for tx in threats {
            if (tx - want).abs() < hw + 6.0 {
                let left = tx - hw - 7.0;
                let right = tx + hw + 7.0;
                let ok = |x: f32| (lo..=hi).contains(&x) || free_time > 90.0;
                let pick = match (ok(left), ok(right)) {
                    (true, true) => {
                        if (left - want).abs() < (right - want).abs() {
                            Some(left)
                        } else {
                            Some(right)
                        }
                    }
                    (true, false) => Some(left),
                    (false, true) => Some(right),
                    _ => None,
                };
                if let Some(x) = pick {
                    want = x.clamp(FX0 + hw, FX1 - hw);
                }
            }
        }
        // A signal riding the shield: line it up, then let go.
        let held = w.balls.iter().find(|b| b.held.is_some());
        if let Some(b) = held {
            if self.aim.is_none() {
                self.aim = self.pick_aim(w, w.shield_x);
                self.retarget = 240;
            }
            if !any_free {
                // The launch goes almost straight up: move under the aim.
                if let Some((tx, _)) = self.aim {
                    want = tx - (b.x - w.shield_x);
                }
            }
            self.held_wait += 1;
            let wait = if self.sloppy { 50 } else { 12 };
            if self.held_wait > wait && (want - w.shield_x).abs() < 6.0 || self.held_wait > 90 {
                c.press = true;
                self.held_wait = 0;
                self.aim = None;
            }
        } else {
            self.held_wait = 0;
        }
        let mut dx = (want - w.shield_x).clamp(-self.max_speed, self.max_speed);
        if self.sloppy {
            dx *= 0.8;
        }
        if w.timer(T::Reverse) > 0 {
            dx = -dx;
        }
        c.dx = dx;
        // Weapons: keep firing; a pulse is charged full first.
        if let Some(wp) = w.weapon {
            use super::sim::Pw;
            match wp {
                Pw::Pulse => {
                    self.pulse += 1;
                    c.fire = self.pulse % 50 < 45;
                }
                _ => c.fire = true,
            }
        } else {
            self.pulse = 0;
        }
        c
    }
}

/// Bounce a straight line's x off the field's walls.
fn fold(x: f32, lo: f32, hi: f32) -> f32 {
    let span = hi - lo;
    if span <= 0.0 {
        return lo;
    }
    let mut t = (x - lo).rem_euclid(2.0 * span);
    if t > span {
        t = 2.0 * span - t;
    }
    lo + t
}

#[cfg(test)]
mod tests {
    #[test]
    fn folding_off_the_walls() {
        assert_eq!(super::fold(50.0, 10.0, 100.0), 50.0);
        assert_eq!(super::fold(110.0, 10.0, 100.0), 90.0);
        assert_eq!(super::fold(0.0, 10.0, 100.0), 20.0);
    }
}
