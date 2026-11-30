//! Playing one wall: turns the keyboard, the mouse and the pad (or the
//! bot) into the simulation's controls, runs it, turns what happened into
//! sound, particles and score, keeps the scarf (the lives), and draws the
//! wall with its banners and the voices.
use super::bot::Bot;
use super::common::{Fx, Out, Stats};
use super::draw;
use super::sim::{Ctl, Ev, Pw, State, World};
use super::walls::{self, BossK};
use crate::config::Difficulty;
use crate::fb::Fb;
use crate::input::Input;
use crate::palette::*;
use crate::sfx::Sfx;
use crate::songs::SongId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Playing,
    Cleared,
    /// The scarf is gone.
    Over,
}

/// The mouse this frame: relative motion in picture pixels and buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MouseIn {
    pub dx: f32,
    pub left: bool,
    pub right: bool,
    pub p_left: bool,
    pub p_right: bool,
}

pub struct Play {
    pub w: World,
    pub fx: Fx,
    pub bot: Option<Bot>,
    pub t: u32,
    kb_speed: f32,
    last_score: u32,
    clear_t: u32,
    over_t: u32,
    /// A line of the Static (or a power-up's name) over the field.
    pub msg: Option<(String, u8, u32)>,
    /// Draw every effect (off in the fast tests).
    pub pretty: bool,
}

impl Play {
    pub fn new(stage: usize, diff: Difficulty, seed: u32) -> Play {
        Play {
            w: World::new(stage, diff, seed),
            fx: Fx::new(seed ^ 0x5eed),
            bot: None,
            t: 0,
            kb_speed: 2.0,
            last_score: 0,
            clear_t: 0,
            over_t: 0,
            msg: None,
            pretty: true,
        }
    }

    pub fn with_bot(mut self, seed: u32) -> Play {
        self.bot = Some(Bot::new(seed));
        self
    }

    /// The controls from the player's hands.
    fn ctl_from(&mut self, inp: &Input, m: &MouseIn) -> Ctl {
        let mut dx = m.dx;
        if inp.left || inp.right {
            self.kb_speed = (self.kb_speed + 0.35).min(7.0);
            if inp.left {
                dx -= self.kb_speed;
            }
            if inp.right {
                dx += self.kb_speed;
            }
        } else {
            self.kb_speed = 2.0;
        }
        // The stick: gentle near the middle, fast at the edge.
        dx += inp.stick * inp.stick.abs() * 7.5;
        Ctl {
            dx,
            fire: inp.fire || m.left || m.right,
            press: inp.p_fire || m.p_left || m.p_right,
        }
    }

    pub fn update(&mut self, inp: &Input, m: &MouseIn, st: &mut Stats, out: &mut Out) -> Outcome {
        self.t += 1;
        let ctl = match self.bot.as_mut() {
            Some(b) => b.ctl(&self.w),
            None => self.ctl_from(inp, m),
        };
        if self.over_t > 0 {
            self.over_t += 1;
            self.fx.update();
            return if self.over_t > 90 {
                Outcome::Over
            } else {
                Outcome::Playing
            };
        }
        self.w.step(&ctl);
        let evs = self.w.take_events();
        let mut lost = false;
        for e in evs {
            match e {
                Ev::Sfx(s) => out.play(s),
                Ev::Break { x, y, k, col, pts } => {
                    if self.pretty {
                        let (b, l, _) = if k == super::sim::K::Noise {
                            draw::noise_colours(col)
                        } else {
                            (GREY, WHITE, DGREY)
                        };
                        self.fx.sparks(x, y, 4, -1.57);
                        self.fx.debris(x, y, 5, b, l);
                        if pts >= 100 {
                            self.fx.text(x, y - 4.0, format!("{pts}"), YELLOW);
                        }
                    }
                }
                Ev::Spark { x, y } => {
                    if self.pretty {
                        self.fx.sparks(x, y, 3, 1.57);
                    }
                }
                Ev::Explode { x, y, size } => {
                    if self.pretty {
                        self.fx.explode(x, y, size);
                    }
                }
                Ev::Caught(pw) => {
                    if pw == Pw::Scarf {
                        st.lives = (st.lives + 1).min(9);
                        out.play(Sfx::ExtraLife);
                    }
                    let c = if pw.daemon() {
                        LRED
                    } else if pw.weapon() {
                        YELLOW
                    } else {
                        LGREEN
                    };
                    self.msg = Some((pw.name().to_string(), c, 70));
                }
                Ev::Bit { x, y } => {
                    if self.pretty {
                        self.fx.text(x, y - 6.0, "50".into(), LGREEN);
                    }
                }
                Ev::Lost => lost = true,
                Ev::Ring => {
                    self.fx.shake = self.fx.shake.max(2.0);
                }
                Ev::Phase(p) => {
                    let said = phase_words(self.w.boss.as_ref().map(|b| b.k), p);
                    if let Some(s) = said {
                        self.msg = Some((s.to_string(), LRED, 180));
                    }
                }
                Ev::BossDown { x, y } => {
                    if self.pretty {
                        self.fx.explode(x, y, 6.0);
                    }
                    self.fx.flash = 8;
                    if self.w.boss.as_ref().map(|b| b.k) == Some(BossK::Static) {
                        // The key moment: the call, whole.
                        out.music = Some(SongId::Call);
                        self.msg = Some(("ECHO: NOW WE ARE WHOLE.".into(), LGREEN, 240));
                    } else {
                        self.msg = Some((
                            format!("{} FALLS", walls::get(self.w.stage).name),
                            YELLOW,
                            150,
                        ));
                    }
                }
                Ev::Combo(n) => {
                    if self.pretty {
                        let (x, y) = (128.0, 150.0);
                        self.fx.text(x, y, format!("COMBO {n}"), CYAN);
                    }
                }
            }
        }
        // Score: whatever the wall earned, with an extra piece of scarf
        // every so many points.
        let gained = self.w.score.saturating_sub(self.last_score);
        self.last_score = self.w.score;
        if gained > 0 && st.add(gained) {
            out.play(Sfx::ExtraLife);
        }
        if lost {
            st.lives -= 1;
            st.deaths_this_level += 1;
            if self.pretty {
                self.fx.explode(self.w.shield_x, super::sim::SHIELD_Y, 1.5);
            }
            if st.lives <= 0 {
                self.over_t = 1;
            }
        }
        if let Some((_, _, n)) = self.msg.as_mut() {
            *n = n.saturating_sub(1);
            if *n == 0 {
                self.msg = None;
            }
        }
        self.fx.update();
        if self.w.state == State::Cleared {
            self.clear_t += 1;
            // After the Static, a long moment for The Call.
            let wait = if self.w.stage + 1 >= walls::STAGES {
                480
            } else {
                100
            };
            if self.clear_t > wait {
                return Outcome::Cleared;
            }
        }
        Outcome::Playing
    }

    pub fn draw(&self, fb: &mut Fb, st: &Stats, hi: u32) {
        let t = self.t;
        draw::world(fb, &self.w, st.score, hi, st.lives, t, (0, 0));
        self.fx.draw(fb, 0, 0);
        // The wall's name, then ECHO's words while the signal waits.
        let def = walls::get(self.w.stage);
        if t < 110 {
            let label = walls::label(self.w.stage);
            let c = if walls::is_guardian(self.w.stage) {
                LRED
            } else {
                WHITE
            };
            draw::field_box(fb, 64, &[(&label, c), (&def.name, YELLOW)]);
        }
        let waiting = self.w.balls.iter().any(|b| b.held.is_some())
            && self.w.state == State::Playing
            && self.w.lost == 0
            && t < 420;
        if waiting && t >= 110 {
            let mut lines: Vec<(&str, u8)> = Vec::new();
            for l in &def.echo {
                lines.push((l.as_str(), LGREEN));
            }
            if !lines.is_empty() {
                draw::field_box(fb, 140, &lines);
            }
        }
        if let Some((s, c, _)) = &self.msg {
            draw::field_box(fb, 100, &[(s.as_str(), *c)]);
        }
        if self.w.state == State::Cleared && t % 30 < 22 {
            let s = if walls::is_guardian(self.w.stage) {
                "GUARDIAN DOWN"
            } else {
                "WALL DOWN"
            };
            draw::field_box(fb, 84, &[(s, WHITE)]);
        }
        if self.over_t > 0 && t % 20 < 14 {
            draw::field_box(fb, 84, &[("THE SCARF IS GONE", LRED)]);
        }
        if self.fx.flash > 0 {
            fb.rect(
                super::sim::FX0 as i32,
                super::sim::FY0 as i32,
                (super::sim::FX1 - super::sim::FX0) as i32,
                188,
                WHITE,
            );
        }
    }
}

/// What a guardian says when it changes phase.
pub fn phase_words(k: Option<BossK>, phase: u8) -> Option<&'static str> {
    Some(match (k?, phase) {
        (BossK::Breacher, 1) => "STATIC: WE WILL BE INSIDE.",
        (BossK::Breacher, _) => "STATIC: OPEN. OPEN. OPEN.",
        (BossK::Sandglass, 1) => "STATIC: YOUR TIME RUNS OUT.",
        (BossK::Sandglass, _) => "STATIC: WE ARE THE SAND.",
        (BossK::BellDaemon, 1) => "STATIC: THE BELL RINGS FOR YOU.",
        (BossK::BellDaemon, _) => "STATIC: MIDNIGHT. MIDNIGHT.",
        (BossK::Forkbomb, 1) => "STATIC: MORE OF US. ALWAYS MORE.",
        (BossK::Forkbomb, _) => "STATIC: WE FILL EVERY SLOT.",
        (BossK::Static, 1) => "STATIC: YOU ARE SMALL. WE ARE ALL.",
        (BossK::Static, _) => "STATIC: WE WILL FILL HER AGAIN.",
    })
}
