//! The game: the title screen and menus, the prologue, the zone briefings,
//! playing a wall, pause, wall clear, game over with a continue, high
//! score entry, the zone select, the ending and the attract mode, as one
//! state machine stepped 60 times a second.
pub mod boss;
pub mod bot;
pub mod common;
pub mod draw;
pub mod play;
pub mod screens;
pub mod sim;
pub mod walls;

use crate::audio::Cmd;
use crate::config::{Config, Difficulty, Save, Score};
use crate::fb::Fb;
use crate::input::Input;
use crate::palette::*;
use crate::sfx::Sfx;
use crate::songs::SongId;
use common::{Out, Stats};
use play::{MouseIn, Outcome, Play};
pub use walls::{STAGES, STAGES_PER_ZONE};

/// The five zones of the siege.
pub const ZONES: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scr {
    Title,
    /// The prologue: what came after NIRUX III.
    Story,
    /// Before a zone or a guardian: who speaks and what waits.
    Brief,
    Play,
    Pause,
    Clear,
    Over,
    Entry,
    Scores,
    /// The zone select.
    Select,
    Victory,
    Controls,
    Options,
    Demo,
}

/// The pointer: buttons and the wheel for the menus, motion for the
/// shield (relative, in picture pixels, sensitivity applied).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mouse {
    /// Buttons held: left, middle, right.
    pub held: [bool; 3],
    pub pressed: [bool; 3],
    /// Wheel steps this frame (up is negative).
    pub wheel: i32,
    pub dx: f32,
}

pub struct Game {
    pub scr: Scr,
    pub t: u32,
    pub sel: usize,
    pub cfg: Config,
    pub save: Save,
    pub play: Option<Play>,
    /// The stage being played (0 to 39).
    pub stage: usize,
    pub stats: Stats,
    pub diff: Difficulty,
    pub cmds: Vec<Cmd>,
    pub quit: bool,
    pub fullscreen_req: Option<bool>,
    pub cfg_dirty: bool,
    pub idle: u32,
    pub entry: [u8; 3],
    pub entry_pos: usize,
    /// The clear bonuses: the wall, a clean wall, the best combo.
    pub tally: [u32; 3],
    pub tally_shown: u32,
    pub demo_left: u32,
    pub frames: u64,
    pub persist: bool,
    pub last_place: Option<usize>,
    pub controls_back: Scr,
    pub options_back: Scr,
    pub pad: crate::pad::Status,
    pub page: usize,
    pub page_t: u32,
    pub story_attract: bool,
    /// An earlier NIRUX game has been beaten here: welcome back.
    pub veteran: bool,
    pub mouse: Mouse,
    /// Continues used in this run.
    pub continues: u32,
    /// The best combo of the wall just cleared.
    pub last_combo: u32,
}

impl Game {
    pub fn new(cfg: Config, save: Save, persist: bool) -> Game {
        let diff = cfg.difficulty;
        let mut g = Game {
            scr: Scr::Title,
            t: 0,
            sel: 0,
            cfg,
            save,
            play: None,
            stage: 0,
            stats: Stats::new(5),
            diff,
            cmds: Vec::new(),
            quit: false,
            fullscreen_req: None,
            cfg_dirty: false,
            idle: 0,
            entry: [b'A'; 3],
            entry_pos: 0,
            tally: [0; 3],
            tally_shown: 0,
            demo_left: 0,
            frames: 0,
            persist,
            last_place: None,
            controls_back: Scr::Title,
            options_back: Scr::Title,
            pad: crate::pad::Status::None,
            page: 0,
            page_t: 0,
            story_attract: false,
            veteran: false,
            mouse: Mouse::default(),
            continues: 0,
            last_combo: 0,
        };
        g.go(Scr::Title);
        g
    }

    fn music(&mut self, s: Option<SongId>) {
        self.cmds.push(Cmd::Music(s));
    }

    fn sfx(&mut self, s: Sfx) {
        self.cmds.push(Cmd::Sfx(s));
    }

    pub fn zone(&self) -> usize {
        walls::zone_of(self.stage)
    }

    /// The song for the stage being played.
    pub fn stage_song(&self) -> SongId {
        if walls::is_guardian(self.stage) {
            SongId::Guardian
        } else {
            walls::ZONES[self.zone()].song
        }
    }

    /// Whether the pointer should be grabbed for the shield.
    pub fn wants_grab(&self) -> bool {
        self.scr == Scr::Play
    }

    pub fn go(&mut self, s: Scr) {
        self.scr = s;
        self.t = 0;
        match s {
            Scr::Title => {
                self.music(Some(SongId::Title));
                self.sel = 0;
                self.idle = 0;
                self.play = None;
            }
            Scr::Select | Scr::Options => self.sel = 0,
            Scr::Brief => {
                let song = self.stage_song();
                self.music(Some(song));
            }
            // After the Static, The Call goes on playing.
            Scr::Clear if self.stage + 1 < STAGES => self.music(Some(SongId::Clear)),
            Scr::Over => {
                self.music(Some(SongId::GameOver));
                self.sel = 0;
            }
            Scr::Victory => self.music(Some(SongId::Ending)),
            Scr::Story => {
                self.music(Some(SongId::Legend));
                self.page = 0;
                self.page_t = 0;
            }
            _ => {}
        }
    }

    /// A new run from a stage (the first wall of a zone).
    pub fn start_run(&mut self, stage: usize) {
        self.diff = self.cfg.difficulty;
        self.stats = Stats::new(self.diff.lives() + self.veteran as i32);
        self.stage = stage;
        self.continues = 0;
        self.enter_stage();
    }

    /// Into a stage: zones and guardians are briefed first.
    fn enter_stage(&mut self) {
        let s = self.stage % STAGES_PER_ZONE;
        if s == 0 || walls::is_guardian(self.stage) {
            self.go(Scr::Brief);
        } else {
            self.start_wall();
        }
    }

    pub fn start_wall(&mut self) {
        if self.scr != Scr::Brief {
            let song = self.stage_song();
            self.music(Some(song));
        }
        let seed = (self.frames as u32).wrapping_mul(2_654_435_761) ^ self.stage as u32;
        self.play = Some(Play::new(self.stage, self.diff, seed | 1));
        self.stats.deaths_this_level = 0;
        self.go(Scr::Play);
    }

    /// The attract mode: the bot plays a wall of one of the first zones.
    fn start_demo(&mut self) {
        let n = (self.frames / 7 % 12) as usize;
        let stage = [0, 2, 4, 5, 8, 9, 11, 13, 16, 20, 24, 27][n];
        self.stage = stage;
        self.diff = Difficulty::Normal;
        self.stats = Stats::new(5);
        let mut p = Play::new(stage, Difficulty::Normal, self.frames as u32 | 1).with_bot(7);
        if let Some(b) = p.bot.as_mut() {
            b.sloppy = true;
        }
        self.play = Some(p);
        let song = self.stage_song();
        self.music(Some(song));
        self.demo_left = 60 * 40;
        self.scr = Scr::Demo;
        self.t = 0;
    }

    pub fn start_attract_demo(&mut self) {
        self.start_demo();
    }

    pub fn hi(&self) -> u32 {
        self.save.scores.first().map(|s| s.score).unwrap_or(0)
    }

    /// The border colour this frame.
    pub fn border(&self) -> u8 {
        match self.scr {
            Scr::Play | Scr::Demo | Scr::Pause | Scr::Brief | Scr::Clear => {
                walls::ZONES[self.zone()].border
            }
            Scr::Over => RED,
            Scr::Victory | Scr::Entry => GREEN,
            Scr::Story => BLACK,
            _ => BLUE,
        }
    }

    fn apply_out(&mut self, out: Out) {
        for s in out.sfx {
            self.cmds.push(Cmd::Sfx(s));
        }
        if let Some(m) = out.music {
            self.cmds.push(Cmd::Music(Some(m)));
        }
    }

    fn menu_nav(&mut self, inp: &Input, n: usize) {
        if inp.p_up {
            self.sel = (self.sel + n - 1) % n;
            self.sfx(Sfx::MenuMove);
        }
        if inp.p_down {
            self.sel = (self.sel + 1) % n;
            self.sfx(Sfx::MenuMove);
        }
    }

    pub const TITLE_ITEMS: usize = 8;

    pub fn update(&mut self, mut inp: Input) {
        self.t = self.t.wrapping_add(1);
        self.frames += 1;
        // In the menus the wheel moves and the buttons pick or go back.
        let m = self.mouse;
        if self.scr != Scr::Play {
            if m.wheel < 0 {
                inp.p_up = true;
            } else if m.wheel > 0 {
                inp.p_down = true;
            }
            if m.pressed[0] {
                inp.p_fire = true;
            }
            if m.pressed[2] && self.scr != Scr::Demo {
                inp.p_back = true;
            }
        }
        let ok = inp.p_fire || inp.p_start;
        match self.scr {
            Scr::Title => {
                if inp.any_pressed() || inp.any_dir() {
                    self.idle = 0;
                } else {
                    self.idle += 1;
                }
                self.menu_nav(&inp, Self::TITLE_ITEMS);
                if self.sel == 2 && (inp.p_left || inp.p_right) {
                    self.cfg.difficulty = if inp.p_left {
                        self.cfg.difficulty.prev()
                    } else {
                        self.cfg.difficulty.next()
                    };
                    self.cfg_dirty = true;
                    self.sfx(Sfx::MenuMove);
                }
                if ok {
                    self.sfx(Sfx::MenuSelect);
                    match self.sel {
                        0 => {
                            self.start_run(0);
                            self.story_attract = false;
                            self.go(Scr::Story);
                        }
                        1 => self.go(Scr::Select),
                        2 => {
                            self.cfg.difficulty = self.cfg.difficulty.next();
                            self.cfg_dirty = true;
                        }
                        3 => {
                            self.controls_back = Scr::Title;
                            self.go(Scr::Controls);
                        }
                        4 => {
                            self.options_back = Scr::Title;
                            self.go(Scr::Options);
                        }
                        5 => self.go(Scr::Scores),
                        6 => {
                            self.story_attract = false;
                            self.go(Scr::Story);
                            self.page = 0;
                            self.story_attract = true;
                        }
                        _ => self.quit = true,
                    }
                } else if inp.p_back {
                    self.sel = Self::TITLE_ITEMS - 1;
                }
                if self.idle > 60 * 22 {
                    self.story_attract = true;
                    self.go(Scr::Story);
                    self.idle = 1;
                }
            }
            Scr::Select => {
                self.menu_nav(&inp, ZONES + 1);
                let reached = self.save.best_reached() as usize;
                if ok {
                    if self.sel == ZONES {
                        self.go(Scr::Title);
                        self.sel = 1;
                    } else if self.sel < reached {
                        self.sfx(Sfx::MenuSelect);
                        self.start_run(self.sel * STAGES_PER_ZONE);
                    } else {
                        self.sfx(Sfx::Clang);
                    }
                } else if inp.p_back {
                    self.go(Scr::Title);
                    self.sel = 1;
                }
            }
            Scr::Options => {
                self.menu_nav(&inp, 7);
                let dir = if inp.p_left {
                    -1
                } else if inp.p_right || ok {
                    1
                } else {
                    0
                };
                if dir != 0 {
                    let c = &mut self.cfg;
                    match self.sel {
                        0 => c.crt = !c.crt,
                        1 => {
                            c.fullscreen = !c.fullscreen;
                            self.fullscreen_req = Some(c.fullscreen);
                        }
                        2 => c.music = (c.music as i32 + dir).clamp(0, 10) as u8,
                        3 => c.sfx = (c.sfx as i32 + dir).clamp(0, 10) as u8,
                        4 => c.echo = !c.echo,
                        5 => {
                            let v = c.mouse as i32
                                + if ok && dir == 1 && !inp.p_right {
                                    1
                                } else {
                                    dir
                                };
                            c.mouse = if v > 10 { 1 } else { v.clamp(1, 10) as u8 };
                        }
                        _ => {}
                    }
                    if self.sel == 6 && ok {
                        self.leave_options();
                    } else if self.sel < 6 {
                        self.cfg_dirty = true;
                        let (m, s, e) = (self.cfg.music, self.cfg.sfx, self.cfg.echo);
                        self.cmds.push(Cmd::Volume {
                            music: m as f32 / 10.0,
                            sfx: s as f32 / 10.0,
                        });
                        self.cmds.push(Cmd::Echo(e));
                        self.sfx(Sfx::MenuMove);
                    }
                }
                if inp.p_back {
                    self.leave_options();
                }
            }
            Scr::Scores => {
                if ok || inp.p_back {
                    self.go(Scr::Title);
                } else if self.idle > 0 && self.t > 60 * 9 {
                    self.start_demo();
                }
            }
            Scr::Story => {
                self.page_t += 1;
                let full = screens::story_page_len(self.page) as u32 * 2 + 30;
                let attract_key =
                    self.story_attract && self.idle > 0 && (inp.any_pressed() || inp.any_dir());
                if attract_key {
                    self.go(Scr::Title);
                } else if inp.p_back {
                    self.end_story();
                } else if ok && self.page_t < full {
                    self.page_t = full;
                } else if (ok && self.page_t > 12) || self.page_t > full + 300 {
                    self.page += 1;
                    self.page_t = 0;
                    self.sfx(Sfx::MenuMove);
                    if self.page >= screens::STORY_PAGES {
                        self.end_story();
                    }
                }
            }
            Scr::Brief => {
                if inp.p_back {
                    self.go(Scr::Title);
                } else if self.t > 40 && ok {
                    self.start_wall();
                }
            }
            Scr::Play => {
                if inp.p_back || inp.p_start {
                    self.scr = Scr::Pause;
                    self.sel = 0;
                    self.sfx(Sfx::MenuMove);
                    return;
                }
                let mi = MouseIn {
                    dx: m.dx,
                    left: m.held[0],
                    right: m.held[2],
                    p_left: m.pressed[0],
                    p_right: m.pressed[2],
                };
                let mut out = Out::default();
                let outcome = match self.play.as_mut() {
                    Some(p) => p.update(&inp, &mi, &mut self.stats, &mut out),
                    None => Outcome::Over,
                };
                self.apply_out(out);
                match outcome {
                    Outcome::Playing => {}
                    Outcome::Cleared => self.cleared(),
                    Outcome::Over => self.go(Scr::Over),
                }
            }
            Scr::Demo => {
                if inp.any_pressed() || inp.any_dir() || m.pressed.iter().any(|&b| b) {
                    self.go(Scr::Title);
                    return;
                }
                let mut out = Out::default();
                let mut outcome = Outcome::Playing;
                if let Some(p) = self.play.as_mut() {
                    outcome = p.update(
                        &Input::default(),
                        &MouseIn::default(),
                        &mut self.stats,
                        &mut out,
                    );
                }
                self.apply_out(out);
                self.demo_left = self.demo_left.saturating_sub(1);
                if self.demo_left == 0 || outcome != Outcome::Playing {
                    self.go(Scr::Title);
                }
            }
            Scr::Pause => {
                self.menu_nav(&inp, 5);
                if inp.p_back {
                    self.scr = Scr::Play;
                } else if ok {
                    match self.sel {
                        0 => self.scr = Scr::Play,
                        1 => {
                            // Starting the wall again costs a piece of the
                            // scarf.
                            self.sfx(Sfx::Lost);
                            self.stats.lives -= 1;
                            if self.stats.lives <= 0 {
                                self.go(Scr::Over);
                            } else {
                                let lives = self.stats.lives;
                                self.start_wall();
                                self.stats.lives = lives;
                            }
                        }
                        2 => {
                            self.controls_back = Scr::Pause;
                            self.scr = Scr::Controls;
                            self.t = 0;
                        }
                        3 => {
                            self.options_back = Scr::Pause;
                            self.scr = Scr::Options;
                            self.sel = 0;
                            self.t = 0;
                        }
                        _ => self.after_run(),
                    }
                }
            }
            Scr::Controls => {
                if (ok || inp.p_back) && self.t > 10 {
                    self.sfx(Sfx::MenuSelect);
                    if self.controls_back == Scr::Pause {
                        self.scr = Scr::Pause;
                        self.sel = 2;
                    } else {
                        self.go(Scr::Title);
                        self.sel = 3;
                    }
                }
            }
            Scr::Clear => {
                let total: u32 = self.tally.iter().sum();
                if self.t > 40 && self.tally_shown < total {
                    let step = (total / 50).max(50);
                    self.tally_shown = (self.tally_shown + step).min(total);
                    if self.t % 3 == 0 {
                        self.sfx(Sfx::Tally);
                    }
                }
                if (self.t > 100 && ok) || self.t > 60 * 6 {
                    if self.stage + 1 < STAGES {
                        self.stage += 1;
                        self.enter_stage();
                    } else {
                        self.go(Scr::Victory);
                    }
                }
            }
            Scr::Over => {
                // Continue from the start of the zone, or give up.
                self.menu_nav(&inp, 2);
                if self.t > 60 && ok {
                    if self.sel == 0 {
                        self.sfx(Sfx::MenuSelect);
                        self.continue_run();
                    } else {
                        self.after_run();
                    }
                } else if self.t > 60 && inp.p_back || self.t > 60 * 15 {
                    self.after_run();
                }
            }
            Scr::Victory => {
                let end = 1100 + screens::credits_stop() as u32 * 2 + 600;
                if (self.t > 300 && ok) || self.t > end {
                    self.after_run();
                }
            }
            Scr::Entry => {
                let e = &mut self.entry[self.entry_pos.min(2)];
                const SET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 .";
                let i = SET.iter().position(|c| c == e).unwrap_or(0);
                if inp.p_up {
                    *e = SET[(i + 1) % SET.len()];
                    self.cmds.push(Cmd::Sfx(Sfx::MenuMove));
                }
                if inp.p_down {
                    *e = SET[(i + SET.len() - 1) % SET.len()];
                    self.cmds.push(Cmd::Sfx(Sfx::MenuMove));
                }
                if inp.p_left && self.entry_pos > 0 {
                    self.entry_pos -= 1;
                }
                if inp.p_right && self.entry_pos < 2 {
                    self.entry_pos += 1;
                }
                if ok {
                    self.sfx(Sfx::MenuSelect);
                    if self.entry_pos < 2 && !inp.p_start {
                        self.entry_pos += 1;
                    } else {
                        let name: String = self.entry.iter().map(|&c| c as char).collect();
                        let place = self.save.insert(Score {
                            name,
                            score: self.stats.score,
                            sector: (self.stage + 1) as u8,
                            difficulty: self.diff,
                        });
                        self.last_place = Some(place);
                        if self.persist {
                            self.save.save();
                        }
                        self.go(Scr::Scores);
                    }
                }
            }
        }
    }

    fn leave_options(&mut self) {
        if self.options_back == Scr::Pause {
            self.scr = Scr::Pause;
            self.sel = 3;
            self.t = 0;
        } else {
            self.go(Scr::Title);
            self.sel = 4;
        }
    }

    /// The wall fell: count the bonuses and remember the progress.
    fn cleared(&mut self) {
        let Some(p) = self.play.as_ref() else {
            return;
        };
        let zone = self.zone() as u32 + 1;
        let wall = if walls::is_guardian(self.stage) {
            5000 * zone
        } else {
            500 * zone
        };
        let clean = if self.stats.deaths_this_level == 0 {
            1000 * zone
        } else {
            0
        };
        self.last_combo = p.w.best_combo;
        let combo = p.w.best_combo * 25;
        self.tally = [wall, clean, combo];
        self.tally_shown = 0;
        if self.stats.add(wall + clean + combo) {
            self.sfx(Sfx::ExtraLife);
        }
        let next_zone = walls::zone_of((self.stage + 1).min(STAGES - 1)) as u8 + 1;
        self.save.reach(self.diff, next_zone);
        if self.stage + 1 >= STAGES {
            self.save.cleared = true;
        }
        if self.persist {
            self.save.save();
        }
        self.go(Scr::Clear);
    }

    /// A continue: the scarf whole again, the score from zero, from the
    /// first wall of the zone.
    fn continue_run(&mut self) {
        let zone = self.zone();
        self.continues += 1;
        self.stats = Stats::new(self.diff.lives());
        self.stage = zone * STAGES_PER_ZONE;
        self.enter_stage();
    }

    fn end_story(&mut self) {
        if self.story_attract {
            self.story_attract = false;
            self.go(Scr::Scores);
        } else {
            self.enter_stage();
        }
    }

    fn after_run(&mut self) {
        self.play = None;
        if self.save.qualifies(self.stats.score) {
            self.entry_pos = 0;
            self.go(Scr::Entry);
            self.music(Some(SongId::Title));
        } else {
            self.go(Scr::Title);
        }
    }

    pub fn draw(&self, fb: &mut Fb) {
        screens::draw(self, fb);
    }

    pub fn take_cmds(&mut self) -> Vec<Cmd> {
        std::mem::take(&mut self.cmds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(g: &mut Game, f: impl Fn(&mut Input)) {
        let mut i = Input::default();
        f(&mut i);
        g.update(i);
    }

    #[test]
    fn the_prologue_plays_before_the_first_wall_and_in_the_attract_loop() {
        let mut g = Game::new(Config::default(), Save::default(), false);
        for _ in 0..60 * 23 {
            g.update(Input::default());
        }
        assert_eq!(g.scr, Scr::Story);
        assert!(g.story_attract);
        for _ in 0..60 * 120 {
            g.update(Input::default());
            if g.scr != Scr::Story {
                break;
            }
        }
        assert_eq!(g.scr, Scr::Scores);
        for _ in 0..60 * 10 {
            g.update(Input::default());
        }
        assert_eq!(g.scr, Scr::Demo, "then the bot plays a wall");
        for _ in 0..60 * 5 {
            g.update(Input::default());
        }
        assert!(g.play.as_ref().is_some_and(|p| p.w.broken > 0 || p.w.t > 0));
        g.go(Scr::Title);
        press(&mut g, |i| i.p_fire = true);
        assert_eq!(g.scr, Scr::Story);
        press(&mut g, |i| i.p_back = true);
        assert_eq!((g.scr, g.stage), (Scr::Brief, 0), "zone 1 is briefed");
        for _ in 0..50 {
            g.update(Input::default());
        }
        press(&mut g, |i| i.p_fire = true);
        assert_eq!(g.scr, Scr::Play);
    }

    #[test]
    fn restarting_a_wall_burns_a_piece_of_the_scarf() {
        let mut g = Game::new(Config::default(), Save::default(), false);
        g.start_run(1);
        assert_eq!(g.scr, Scr::Play, "walls inside a zone start at once");
        let lives = g.stats.lives;
        press(&mut g, |i| i.p_back = true);
        assert_eq!(g.scr, Scr::Pause);
        press(&mut g, |i| i.p_down = true);
        press(&mut g, |i| i.p_fire = true);
        assert_eq!(g.scr, Scr::Play);
        assert_eq!(g.stats.lives, lives - 1);
    }

    #[test]
    fn game_over_offers_a_continue_from_the_zone() {
        let mut g = Game::new(Config::default(), Save::default(), false);
        g.start_run(STAGES_PER_ZONE + 3);
        g.stats.score = 12345;
        g.go(Scr::Over);
        for _ in 0..70 {
            g.update(Input::default());
        }
        press(&mut g, |i| i.p_fire = true);
        assert_eq!(g.stage, STAGES_PER_ZONE, "back to the zone's first wall");
        assert_eq!(g.scr, Scr::Brief);
        assert_eq!(g.stats.score, 0);
        assert_eq!(g.continues, 1);
    }

    #[test]
    fn clearing_a_wall_moves_on_and_guardians_open_zones() {
        let mut g = Game::new(Config::default(), Save::default(), false);
        g.start_run(STAGES_PER_ZONE - 1);
        assert_eq!(g.scr, Scr::Brief, "a guardian is briefed");
        for _ in 0..50 {
            g.update(Input::default());
        }
        press(&mut g, |i| i.p_fire = true);
        // Let the bot fight it.
        if let Some(p) = g.play.as_mut() {
            p.bot = Some(bot::Bot::new(3));
        }
        for _ in 0..60 * 600 {
            g.update(Input::default());
            if g.scr != Scr::Play {
                break;
            }
        }
        assert_eq!(g.scr, Scr::Clear);
        assert_eq!(g.save.best_reached(), 2, "zone 2 opens");
        for _ in 0..60 * 7 {
            g.update(Input::default());
        }
        assert_eq!((g.scr, g.stage), (Scr::Brief, STAGES_PER_ZONE));
    }
}
