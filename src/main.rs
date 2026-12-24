//! Bet the Base: window, input, screen layout and effects. The rules live in `sim.rs`.

#![windows_subsystem = "windows"]

mod art;
mod audio;
mod casino;
mod pages;
mod phone;
mod save;

use art::{GOLD, RED};
use art::*;
use audio::Audio;
use macroquad::prelude::*;
use sim::cards::{baccarat_pays, is_red, Dealt, Finish, Pick, Rules, Spot, Stage, PICKS, ROLL, SPOTS, WHEEL};
use sim::gems::Vault;
use sim::stats::Fact;
use sim::*;

const W: f32 = 1280.0;
const H: f32 = 720.0;
/// Where the two bases stand, and how big they are drawn.
const BASE_FRONT: [f32; 2] = [122.0, 2.0 * map::MIDDLE - 122.0];
const BASE_FOOT: f32 = 296.0;
const BASE_SIZE: f32 = 0.76;
/// Heroes stand a little taller than everyone else.
const HERO: f32 = 0.9;
/// Troops and towers are drawn at this scale.
const FIGURE: f32 = 0.74;
/// Where the field ends and the control panel begins.
const PANEL: f32 = 466.0;
/// The casino is laid out for a bigger panel, then shrunk towards the bottom right corner.
const CASINO: f32 = 0.84;
const TOWER_KEYS: [(KeyCode, &str); 7] = [
    (KeyCode::Q, "Q"),
    (KeyCode::W, "W"),
    (KeyCode::E, "E"),
    (KeyCode::R, "R"),
    (KeyCode::Y, "Y"),
    (KeyCode::U, "U"),
    (KeyCode::I, "I"),
];
const SPEED: f32 = if cfg!(feature = "fast") { 8.0 } else { 1.0 };

fn conf() -> Conf {
    Conf {
        window_title: "Bet the Base".into(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        fullscreen: !cfg!(target_arch = "wasm32"),
        sample_count: 4,
        ..Default::default()
    }
}

/// Maps the 1280x720 layout onto any window. Spare room shows more sky and ground, never bars.
#[derive(Clone, Copy)]
struct Fit {
    k: f32,
    l: f32,
    r: f32,
    t: f32,
    b: f32,
    /// Everything is turned a quarter to the right.
    turn: bool,
}
impl Fit {
    /// `ground` puts all spare height above the layout, where the battlefield simply goes on.
    fn now(ground: bool, phone: bool) -> Fit {
        Fit::of(screen_width().max(1.0), screen_height().max(1.0), ground, phone)
    }
    fn of(sw: f32, sh: f32, ground: bool, phone: bool) -> Fit {
        // Held upright, a phone shows everything on its side.
        let turn = phone && sh > sw;
        let (sw, sh) = if turn { (sh, sw) } else { (sw, sh) };
        if phone && ground {
            // The strip of cards is lower there, so the land can be bigger.
            let b = PANEL + phone::STRIP;
            let k = (sw / 1400.0).min(sh / (b + 24.0));
            let half = sw / k / 2.0;
            return Fit { k, l: W / 2.0 - half, r: W / 2.0 + half, t: b - sh / k, b, turn };
        }
        let k = (sw / W).min(sh / H);
        let (mx, my) = ((sw / k - W) / 2.0, sh / k - H);
        Fit { k, l: -mx, r: W + mx, t: if ground { -my } else { -my * 0.65 }, b: if ground { H } else { H + my * 0.35 }, turn }
    }
    fn camera(&self, shake: Vec2) -> Camera2D {
        let zoom = vec2(2.0 / (self.r - self.l), 2.0 / (self.b - self.t));
        Camera2D {
            target: vec2((self.l + self.r) / 2.0, (self.t + self.b) / 2.0) + shake,
            rotation: if self.turn { 90.0 } else { 0.0 },
            zoom: if self.turn { vec2(zoom.y, zoom.x) } else { zoom },
            ..Default::default()
        }
    }
    /// The same window for things laid out at `s` times the size, with their edge `from` landing on `to`.
    fn shrunk(&self, s: f32, from: f32, to: f32) -> Fit {
        Fit { k: self.k * s, l: from - (to - self.l) / s, r: from + (self.r - to) / s, t: H - (H - self.t) / s, b: H + (self.b - H) / s, turn: self.turn }
    }
    /// The same window with everything `s` times as big, and `from` landing on `to`.
    fn grown(&self, s: f32, from: Vec2, to: Vec2) -> Fit {
        let (x, y) = (|v: f32| from.x + (v - to.x) / s, |v: f32| from.y + (v - to.y) / s);
        Fit { k: self.k * s, l: x(self.l), r: x(self.r), t: y(self.t), b: y(self.b), turn: self.turn }
    }
    fn mouse(&self) -> Vec2 {
        self.pixels() / self.k + vec2(self.l, self.t)
    }
    /// The mouse on the window, seen the way the game is turned.
    fn pixels(&self) -> Vec2 {
        let (x, y) = mouse_position();
        if self.turn { vec2(y, screen_width() - x) } else { vec2(x, y) }
    }
    /// Limits drawing to a box, until called with None.
    fn clip(&self, area: Option<Rect>) {
        let dpi = screen_dpi_scale();
        let px = area.map(|a| {
            let s = self.k * dpi;
            let (x, y, w, h) = ((a.x - self.l) * s, (a.y - self.t) * s, a.w * s, a.h * s);
            let (x, y, w, h) = if self.turn { (screen_width() * dpi - y - h, x, h, w) } else { (x, y, w, h) };
            (x as i32, y as i32, w as i32, h as i32)
        });
        unsafe { get_internal_gl().quad_gl.scissor(px) };
    }
}

#[derive(Copy, Clone, PartialEq)]
enum Cards {
    Troops,
    Towers,
    Heroes,
}
#[derive(Copy, Clone, PartialEq)]
enum Placing {
    Tower(TowerKind),
    Hero(Hero),
}

/// How the casino looks in each age: its frame, its inside, and what it is called.
const CASINOS: [(u32, u32, &str); AGES] = [
    (0x8a5a34, 0x4a2a1c, "Cave casino"),
    (0xb8732e, 0x5a2e1a, "Palace of luck"),
    (0xa92a2c, 0x7f1c26, "Royal casino"),
    (0x2f6b4c, 0x18402f, "Riverboat casino"),
    (0x9c2470, 0x4a123f, "Neon casino"),
    (0x3d4fa8, 0x171c4a, "Star casino"),
];

/// The games on the machine's tabs.
#[derive(PartialEq, Clone, Copy)]
enum Parlor {
    Slots,
    Blackjack,
    Baccarat,
    Roulette,
}
const PARLORS: [(Parlor, &str); 4] = [
    (Parlor::Slots, "Slots"),
    (Parlor::Blackjack, "Blackjack"),
    (Parlor::Baccarat, "Baccarat"),
    (Parlor::Roulette, "Roulette"),
];

struct Spark {
    at: Vec2,
    v: Vec2,
    life: f32,
    size: f32,
    c: Color,
    coin: bool,
    /// Came from the slot machine, not the battle.
    slots: bool,
}
struct Floater {
    at: Vec2,
    text: String,
    life: f32,
    c: Color,
}

#[derive(PartialEq, Clone, Copy)]
enum Screen {
    Home,
    Play,
    Paused,
    Odds,
    Tech,
    Help,
    Enemies,
    /// A new age has begun.
    Age,
    /// Diamonds and permanent upgrades.
    Vault,
    Settings,
}

/// Seconds between rounds when they start by themselves.
const AUTO_WAIT: f32 = 6.0;

/// The sizes letters are drawn in, in pixels. The nearest larger one is scaled down.
const LETTERS: [u16; 12] = [12, 16, 20, 24, 32, 40, 48, 64, 80, 96, 128, 160];

struct App {
    font: Font,
    fit: Fit,
    audio: Audio,
    game: Game,
    screen: Screen,
    /// Where to go when an open sheet closes.
    behind: Screen,
    /// The best round ever reached, and whether this game set it.
    best: u32,
    record: bool,
    /// Diamonds and the permanent upgrades they bought.
    vault: Vault,
    /// Rounds start by themselves, and how long this break has lasted.
    auto: bool,
    rested: f32,
    /// The casino is a pop-up that stops the battle, and whether it is open now.
    popup: bool,
    gambling: bool,
    /// Chips on the big roulette table, and those of the last spin.
    chips: Vec<(Spot, f32)>,
    before: Vec<(Spot, f32)>,
    /// The last pockets and the last slot results, newest first.
    pockets: Vec<u8>,
    spins: Vec<(String, i32)>,
    /// The run as it was last saved. Empty when there is none.
    saved: String,
    /// Seconds until the next look at whether something needs saving.
    save_in: f32,
    /// The open page of the tech tree.
    tech_page: usize,
    /// New game was clicked once while a run is saved.
    sure: bool,
    sparks: Vec<Spark>,
    floaters: Vec<Floater>,
    /// Last result: headline, seconds since, and how good it was (-1, 0, 1, 2).
    board: (String, f32, i32),
    reels: [Sym; 3],
    parlor: Parlor,
    /// Where the next baccarat bet goes.
    pick: Pick,
    /// Where the next roulette bet goes.
    spot: Spot,
    /// Which cards are on the table.
    shelf_tab: Cards,
    /// The game fills the whole screen.
    full: bool,
    /// A tower or hero chosen from the cards, waiting for a place on the map.
    placing: Option<Placing>,
    /// A tower on the map that was clicked.
    chosen: Option<usize>,
    /// The panel between rounds is folded away to show the map.
    folded: bool,
    /// The bet bar's knob is being dragged.
    dragging: bool,
    /// How long an arrow key has been held.
    held: f32,
    /// Health each base just lost and has not shown yet, and when it last showed some.
    lost: [(f32, f32); 2],
    /// Seconds since troops last hit each base.
    hit_ago: [f32; 2],
    health: [f32; 2],
    shake: f32,
    hurt: [f32; 2],
    era: f32,
    clock: f32,
    owed: f32,
    tick_at: f32,
    over: f32,
    click: bool,
    mouse: Vec2,
    /// Fingers are used, and on a small screen.
    touch: bool,
    phone: bool,
    finger: phone::Finger,
    /// How far the open page has slid up on a phone, and how fast it glides on.
    page: Screen,
    scroll: f32,
    glide: f32,
    banner: (String, f32),
}

/// Rows of a tower's menu: its upgrades, and selling it.
fn menu_row(menu: Rect, i: usize) -> Rect {
    let h = if i < TRACKS.len() { 40.0 } else { 32.0 };
    Rect::new(menu.x + 12.0, menu.y + 42.0 + i as f32 * 47.0, menu.w - 24.0, h)
}

impl App {
    fn text(&self, s: &str, x: f32, y: f32, size: f32, c: Color, align: f32) -> f32 {
        let short = self.touch.then(|| phone::keyless(s));
        let s = short.as_deref().unwrap_or(s);
        let px = self.fit.k * screen_dpi_scale();
        let font_size = LETTERS.into_iter().find(|s| *s as f32 >= size * px * 0.95).unwrap_or(LETTERS[LETTERS.len() - 1]);
        let font_scale = size / font_size as f32;
        let w = measure_text(s, Some(&self.font), font_size, font_scale).width;
        draw_text_ex(
            s,
            x - w * align,
            y,
            TextParams { font: Some(&self.font), font_size, font_scale, color: c, ..Default::default() },
        );
        w
    }
    /// Text with a dark edge, readable over the battlefield.
    fn loud(&self, s: &str, x: f32, y: f32, size: f32, c: Color, align: f32) {
        let o = (size * 0.06).max(1.5);
        for (dx, dy) in [(-o, 0.0), (o, 0.0), (0.0, -o), (0.0, o * 1.8), (-o, o), (o, o)] {
            self.text(s, x + dx, y + dy, size, fade(INK, c.a), align);
        }
        self.text(s, x, y, size, c, align);
    }

    fn over(&self, r: Rect) -> bool {
        r.contains(self.mouse)
    }

    /// A chunky button. Returns true when clicked while enabled.
    fn button(&self, r: Rect, c: Color, on: bool) -> (bool, f32) {
        let hot = on && self.over(r);
        let down = hot && is_mouse_button_down(MouseButton::Left);
        let c = if on { c } else { mix(c, rgb(0x6e5a55), 0.65) };
        let lift = if down { 4.0 } else { 0.0 };
        rrect(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 9.0, 15.0, INK);
        rrect(r.x, r.y + 5.0, r.w, r.h - 2.0, 12.0, mix(c, INK, 0.45));
        rrect(r.x, r.y + lift, r.w, r.h - 3.0, 12.0, if hot { mix(c, WHITE, 0.16) } else { c });
        (hot && self.click, lift)
    }

    /// Tells the page how a round ended. See `src/stats.rs`.
    fn tell_round(&mut self) {
        let facts = self.game.round_facts(&[("casino_popup", Fact::Yes(self.pops())), ("auto", Fact::Yes(self.auto)), ("best", Fact::Num(self.best as f32))]);
        save::tell("round_end", &facts);
    }
    fn new_game(&mut self) {
        self.begin(Game::with(miniquad::date::now().to_bits(), &self.vault.perks));
        self.keep();
    }
    /// The saved run, if there is a readable one.
    fn saved_game(&self) -> Option<Game> {
        Game::load_with(&self.saved, miniquad::date::now().to_bits(), &self.vault.perks)
    }
    fn begin(&mut self, game: Game) {
        self.game = game;
        self.sparks.clear();
        self.floaters.clear();
        self.board = ("Good luck!".into(), 9.0, 0);
        self.era = self.game.age() as f32;
        self.record = false;
        self.sure = false;
        self.owed = 0.0;
        self.rested = 0.0;
        self.gambling = false;
        self.chips.clear();
        self.before.clear();
        self.over = 0.0;
        self.hurt = [0.0; 2];
        self.banner = (String::new(), 9.0);
        self.placing = None;
        self.chosen = None;
        self.dragging = false;
        self.lost = [(0.0, 0.0); 2];
        self.hit_ago = [9.0; 2];
        self.health = [0, 1].map(|i| self.game.bases[i].hp);
        self.screen = Screen::Play;
        let facts = [("round", Fact::Num(self.game.round as f32)), ("best", Fact::Num(self.best as f32))];
        save::tell("run_start", &stats::Notes::default().json(&facts));
    }
    /// Saves the run. Only used between rounds, so a round always restarts from its beginning.
    fn keep(&mut self) {
        let text = self.game.save();
        if text != self.saved {
            save::put(save::Slot::Run, &text);
            self.saved = text;
        }
        if self.game.round > self.best {
            self.record = self.best > 0;
            self.best = self.game.round;
            save::put(save::Slot::Best, &self.best.to_string());
        }
    }
    /// Puts the diamonds of this round away. They are safe from here on, whatever happens to the run.
    fn bank(&mut self) {
        let gems = self.game.take_gems();
        if gems > 0 {
            self.vault.gems += gems;
            save::put(save::Slot::Vault, &self.vault.save());
        }
    }
    fn show(&mut self, page: Screen) {
        self.behind = self.screen;
        self.screen = page;
        self.click = false;
    }
    fn start_round(&mut self) {
        self.keep();
        self.folded = false;
        self.game.start_round();
    }

    fn burst(&mut self, x: f32, y: f32, n: usize, c: Color, power: f32, coin: bool) {
        for _ in 0..n {
            let a = rand::gen_range(-2.8f32, -0.34);
            let p = rand::gen_range(0.3, 1.0) * power;
            self.sparks.push(Spark {
                at: vec2(x, y),
                v: vec2(a.cos() * p, a.sin() * p),
                life: rand::gen_range(0.5, 1.0),
                size: rand::gen_range(2.5, 6.0),
                c,
                coin,
                slots: y > PANEL,
            });
        }
        // Keep long fights cheap to draw.
        let extra = self.sparks.len().saturating_sub(300);
        self.sparks.drain(..extra);
    }

    fn react(&mut self) {
        for e in std::mem::take(&mut self.game.events) {
            match e {
                Event::Hit { x, big, edge } => {
                    let p = place(x);
                    if edge > 1.0 {
                        // A hit on a type it beats. Not every one is called out, or nobody could see the fight.
                        self.burst(p.x, p.y - 24.0, 5, GOLD, 190.0, false);
                        if rand::gen_range(0, 4) == 0 {
                            self.floaters.push(Floater { at: p - vec2(0.0, 66.0), text: "Strong!".into(), life: 0.8, c: rgb(0xffd666) });
                        }
                    }
                    self.burst(p.x, p.y - 22.0, if big { 6 } else { 2 }, CREAM, 100.0, false);
                    self.audio.play(&self.audio.hit, if big { 0.35 } else { 0.16 });
                }
                Event::Death { x, side, big } => {
                    let p = place(x);
                    self.burst(p.x, p.y - 20.0, if big { 24 } else { 9 }, team(side), 180.0, false);
                }
                Event::Gold { x, amount } => {
                    self.floaters.push(Floater { at: place(x) - vec2(0.0, 52.0), text: format!("+{}", num(amount)), life: 1.1, c: GOLD });
                    self.audio.play(&self.audio.coin, 0.16);
                }
                Event::Boom { x } => {
                    let p = place(x);
                    self.burst(p.x, p.y, 14, rgb(0xf0802c), 300.0, false);
                    self.burst(p.x, p.y, 8, GOLD, 240.0, false);
                    self.shake = 1.0;
                    self.audio.play(&self.audio.boom, 0.5);
                }
                Event::BaseHit(side) => {
                    let i = side as usize;
                    if self.hurt[i] < 0.5 {
                        self.audio.play(&self.audio.hit, 0.3);
                    }
                    self.hurt[i] = 1.0;
                    self.hit_ago[i] = 0.0;
                    self.burst(BASE_FRONT[i] - side.dir() * 20.0, BASE_FOOT - 40.0, 4, rgb(0xa9a39a), 150.0, false);
                }
                Event::Diamond { x } => {
                    let p = place(x);
                    self.burst(p.x, p.y - 40.0, 40, rgb(0x8fe3ff), 420.0, false);
                    self.floaters.push(Floater { at: p - vec2(0.0, 110.0), text: "+1 diamond".into(), life: 2.6, c: rgb(0x9fe8ff) });
                    self.audio.play(&self.audio.jackpot, 0.5);
                }
                Event::Built(at) => {
                    self.burst(at.0, at.1, 14, CREAM, 170.0, false);
                    self.audio.play(&self.audio.stop, 0.5);
                }
                Event::Wrecked { at, gold } => {
                    self.burst(at.0, at.1 - 10.0, 26, rgb(0x9a6236), 260.0, false);
                    self.floaters.push(Floater { at: vec2(at.0, at.1 - 50.0), text: format!("Tower lost, +{}", num(gold)), life: 2.4, c: rgb(0xffb09f) });
                    self.audio.play(&self.audio.boom, 0.4);
                    // The towers after it moved up in the list.
                    self.chosen = None;
                }
                Event::Paid { at, gold } => {
                    self.floaters.push(Floater { at: vec2(at.0, at.1 - 52.0), text: format!("+{}", num(gold)), life: 2.2, c: GOLD });
                    self.burst(at.0, at.1 - 30.0, 6, GOLD, 160.0, true);
                }
                Event::Siege => {
                    self.banner = ("Storm their base!".into(), 0.0);
                    self.audio.play(&self.audio.fanfare, 0.4);
                }
                Event::HeroLevel(level) => {
                    if let Some(p) = &self.game.hero {
                        let new = level >= hero::POWER_AT && level - 2 < hero::POWER_AT;
                        let text = if new { format!("{} unlocked!", p.hero.about().power) } else { format!("Level {level}") };
                        self.floaters.push(Floater { at: vec2(p.at.0, p.at.1 - 70.0), text, life: if new { 3.0 } else { 1.6 }, c: rgb(0xffe28a) });
                    }
                }
                Event::Power(hero) => {
                    self.banner = (format!("{}!", hero.about().power.trim_end_matches('!')), 0.0);
                    self.shake = 1.0;
                    let s = if matches!(hero, Hero::Ramesses | Hero::Armstrong | Hero::Napoleon) { &self.audio.boom } else { &self.audio.fanfare };
                    self.audio.play(s, 0.6);
                    let ours = matches!(hero, Hero::Joan | Hero::Lincoln | Hero::Gilgamesh | Hero::Leonidas | Hero::Leonardo | Hero::Roosevelt);
                    let c = mix(shine(hero), WHITE, 0.25);
                    let at: Vec<f32> = self.game.units.iter().filter(|u| (u.side == Side::Player) == ours).map(|u| u.x).collect();
                    let lost = match hero {
                        Hero::Ramesses => hero::STORM,
                        Hero::Armstrong => hero::ROCKET,
                        _ => 0.0,
                    } * hero::strength(self.game.hero_level);
                    for x in at.into_iter().take(40) {
                        let p = place(x);
                        if lost > 0.0 {
                            self.floaters.push(Floater { at: p - vec2(0.0, 58.0), text: format!("-{}", num(lost.round())), life: 1.6, c: rgb(0xffb09f) });
                        }
                        self.burst(p.x, p.y - 20.0, 9, c, 220.0, false);
                    }
                }
                Event::Shoot => self.audio.play(&self.audio.shoot, 0.1),
                Event::Spawn => self.audio.play(&self.audio.spawn, 0.15),
                Event::SpinStart => {
                    self.board = ("Spinning...".into(), 0.0, 0);
                    self.tick_at = 0.0;
                }
                Event::ReelStop => self.audio.play_casino(&self.audio.stop, 0.6),
                Event::Heal { x } => {
                    let p = place(x) - vec2(0.0, 58.0);
                    self.floaters.push(Floater { at: p, text: "+".into(), life: 0.6, c: rgb(0x7df0a8) });
                }
                Event::Refund(gold) => {
                    self.banner = (format!("Insurance paid back {} gold", num(gold)), 0.0);
                    self.audio.play_casino(&self.audio.coin, 0.5);
                }
                Event::RoundStart => {
                    let round = self.game.round;
                    save::tell("round_start", &format!("{{\"round\":{round}}}"));
                    let new = ENEMIES.into_iter().find(|k| rounds::unlocks(*k) == round && round > 1);
                    let boss = round % 10 == 0;
                    let line = match new {
                        _ if boss => "The Warlord is coming!".into(),
                        Some(k) => format!("New enemy: {}", name(k, 0)),
                        None if round == rounds::ARMED[1] => "Their castle has a cannon now".into(),
                        None if round == rounds::ARMED[2] => "Their castle pours boiling oil now".into(),
                        None => format!("Round {round}"),
                    };
                    self.banner = (line, 0.0);
                    let s = if boss || new.is_some() { &self.audio.doom } else { &self.audio.spawn };
                    self.audio.play(s, 0.5);
                }
                Event::RoundEnd => {
                    self.tell_round();
                    self.audio.play(&self.audio.fanfare, 0.4);
                    self.health = [0, 1].map(|i| self.game.bases[i].hp);
                    self.lost = [(0.0, 0.0); 2];
                    self.hit_ago = [9.0; 2];
                    self.banner.1 = 9.0;
                    let smashed = self.game.report.is_some_and(|r| r.smashed);
                    let (n, c) = if smashed { (60, rgb(0xf0802c)) } else { (24, GOLD) };
                    self.burst(BASE_FRONT[1] + 40.0, BASE_FOOT - 50.0, n, c, 420.0, false);
                    if smashed {
                        self.shake = 1.0;
                        self.audio.play(&self.audio.boom, 0.6);
                    }
                    self.bank();
                    self.rested = 0.0;
                    self.keep();
                }
                Event::Researched(t) => {
                    let age = tech::TREE[t as usize].form.is_some();
                    self.audio.play(if age { &self.audio.fanfare } else { &self.audio.win }, 0.4);
                    if age {
                        self.burst(BASE_FRONT[0] - 40.0, BASE_FOOT - 50.0, 40, GOLD, 380.0, false);
                    }
                }
                Event::NewAge(_) => {
                    self.audio.play(&self.audio.jackpot, 0.5);
                    self.behind = Screen::Play;
                    self.screen = Screen::Age;
                    self.health[0] = self.game.bases[0].hp;
                }
                Event::Won { outcome, bet, age } => self.show_win(outcome, bet, age),
                Event::Card => self.audio.play_casino(&self.audio.card, 0.6),
                Event::HandOver => self.show_hand(),
            }
        }
    }

    fn show_win(&mut self, o: Outcome, bet: f32, age: usize) {
        let gold = prize(o, age, bet).gold;
        let (text, mood) = (prize_text(o, age, bet), mood(o));
        let (x, y) = self.casino_middle();
        self.spins.insert(0, (text.clone(), mood));
        self.spins.truncate(9);
        self.board = (text, 0.0, mood);
        let s = match mood {
            2 if o == Outcome::Jackpot => &self.audio.jackpot,
            2 => &self.audio.win,
            1 => &self.audio.coin,
            0 => &self.audio.lose,
            _ => &self.audio.doom,
        };
        self.audio.play_casino(s, if mood == 0 { 0.2 } else { 0.5 });
        if gold > 0.0 {
            let n = if o == Outcome::Jackpot { 70 } else { 14 };
            self.burst(x, y, n, GOLD, 620.0, true);
        } else if mood == 2 {
            self.burst(x, y, 40, rgb(0xffe28a), 520.0, false);
        }
        match o {
            Outcome::Jackpot => self.banner = (format!("Jackpot! +{} gold", num(gold)), 0.0),
            Outcome::ThreeSkull => self.banner = ("Ambush! Free troops for the enemy".into(), 0.0),
            Outcome::ThreeMeteor => {
                self.banner = {
                let waits = self.game.phase == Phase::Break;
                let line = if waits { "The strike lands when the round starts" } else { ["Meteor shower!", "Bolts from the gods!", "Fire from the sky!", "Cannon fire!", "Air strike!", "Orbital strike!"][age] };
                (line.into(), 0.0)
            }
            }
            _ => {}
        }
    }

    fn show_hand(&mut self) {
        let Some((t, end)) = self.game.table.as_ref().and_then(|t| Some((t, t.finish?))) else { return };
        let net = t.back - t.bet;
        if let Finish::Pocket(n) = end {
            self.pockets.insert(0, n);
            self.pockets.truncate(14);
        }
        let head = match end {
            Finish::Blackjack => "Blackjack!",
            Finish::Win => "You win",
            Finish::HouseBust => "Dealer busts",
            Finish::Push => "Push, bet returned",
            Finish::Lose => "Dealer wins",
            Finish::Bust => "Bust",
            Finish::Split(_) => "",
            Finish::Side(Pick::Player) => "Player wins",
            Finish::Side(Pick::Banker) => "Banker wins",
            Finish::Side(Pick::Tie) => "Tie",
            Finish::Pocket(n) if n == 0 => "Green 0",
            Finish::Pocket(n) if is_red(n) => "Red",
            Finish::Pocket(_) => "Black",
        };
        let head = match end {
            Finish::Pocket(n) if n > 0 => format!("{head} {n}"),
            Finish::Split(n) => format!("Won {n} of {} hands", t.played.len() + 1),
            _ => head.to_string(),
        };
        let big = net >= t.bet * 1.5;
        let (text, mood) = if net > 0.0 {
            (format!("{head}: +{} gold", num(net)), if big { 2 } else { 1 })
        } else if net < 0.0 {
            (format!("{head}: -{} gold", num(-net)), -1)
        } else if end == Finish::Push {
            (head, 0)
        } else {
            (format!("{head}: bet returned"), 0)
        };
        self.board = (text, 0.0, mood);
        let s = match mood {
            2 => &self.audio.jackpot,
            1 => &self.audio.win,
            0 => &self.audio.coin,
            _ => &self.audio.lose,
        };
        self.audio.play_casino(s, if mood > 0 { 0.5 } else { 0.25 });
        if net > 0.0 {
            let (x, y) = self.casino_middle();
            self.burst(x, y, if big { 60 } else { 22 }, GOLD, 620.0, true);
        }
    }

    /// Where wins burst out.
    fn casino_middle(&self) -> (f32, f32) {
        if self.gambling { (W / 2.0, 330.0) } else { (884.0, 530.0) }
    }
    fn nudge(&mut self, by: f32) {
        if !self.game.betting() {
            self.game.bet = (self.game.stake() + by).clamp(1.0, self.game.gold.floor().max(1.0));
            self.game.all_in = false;
        }
    }

    /// Places a bet on whichever game is open.
    fn bet(&mut self) {
        let placed = match self.parlor {
            Parlor::Roulette if self.gambling => self.spin_wheel(),
            Parlor::Slots => self.game.start_spin(),
            Parlor::Blackjack => self.game.start_hand(Rules::Blackjack),
            Parlor::Baccarat => self.game.start_hand(Rules::Baccarat(self.pick)),
            Parlor::Roulette => self.game.start_hand(Rules::Roulette(self.spot)),
        };
        self.tick_at = 0.0;
        if placed && self.parlor != Parlor::Slots {
            let line = if self.parlor == Parlor::Roulette { "No more bets" } else { "Dealing..." };
            self.board = (line.into(), 0.0, 0);
        }
    }
    fn open(&mut self, p: Parlor) {
        if !self.game.betting() && self.parlor != p {
            self.parlor = p;
            let hello = ["Good luck!", "Get close to 21, not over", "Pick a side, closest to 9 wins", "Pick a colour or numbers"];
            self.board = (hello[p as usize].into(), 9.0, 0);
            // Old hands do not wait on a table you walked away from.
            self.game.table = None;
        }
    }

    /// Picks up a tower to place, or puts it back.
    fn pick_tower(&mut self, kind: TowerKind) {
        self.chosen = None;
        let what = Placing::Tower(kind);
        self.placing = (self.placing != Some(what) && self.game.can_tower(kind)).then_some(what);
    }
    fn pick_hero(&mut self, hero: Hero) {
        self.chosen = None;
        let what = Placing::Hero(hero);
        self.placing = (self.placing != Some(what) && self.game.can_hero(hero)).then_some(what);
    }

    /// Clicks on the battlefield: place, select, upgrade or sell towers.
    fn map_clicks(&mut self) {
        if is_mouse_button_pressed(MouseButton::Right) {
            self.placing = None;
            self.chosen = None;
        }
        // A finger may slide to the right place before it lets go.
        let go = if self.touch && self.placing.is_some() { self.finger.up } else { self.click };
        if !go || self.mouse.y > PANEL - 18.0 || self.over_hud() {
            return;
        }
        let m = (self.aim().x, self.aim().y);
        if let Some(what) = self.placing {
            let done = match what {
                Placing::Tower(kind) => self.game.build(kind, m),
                Placing::Hero(hero) => self.game.place_hero(hero, m),
            };
            if done {
                self.placing = None;
            } else {
                self.audio.play(&self.audio.lose, 0.2);
            }
            self.click = false;
            return;
        }
        if let Some(i) = self.chosen {
            let menu = self.tower_menu(i);
            let m = self.point(&self.menu_fit());
            if menu.contains(m) {
                self.click = false;
                if let Some(track) = TRACKS.into_iter().find(|t| menu_row(menu, *t as usize).contains(m)) {
                    if !self.game.upgrade(i, track) {
                        self.audio.play(&self.audio.lose, 0.2);
                    }
                } else if menu_row(menu, TRACKS.len()).contains(m) {
                    self.game.sell(i);
                    self.chosen = None;
                }
                return;
            }
        }
        self.chosen = self
            .game
            .towers
            .iter()
            .position(|t| (self.mouse - vec2(t.at.0, t.at.1 - 14.0)).length() < if self.phone { 34.0 } else { 26.0 });
    }
    /// Whether the mouse is on the bars and buttons along the top.
    fn over_hud(&self) -> bool {
        let f = self.hud_fit();
        let (y, m) = (f.t + 12.0, self.point(&f));
        let hero = self.game.hero.is_some() && self.power_pill().contains(m);
        let stop = self.touch && self.placing.is_some() && self.stop_button().contains(m);
        hero || stop
            || [Rect::new(f.l + 14.0, y, 274.0, 64.0), Rect::new(f.r - 288.0, y, 274.0, if self.phone { 80.0 } else { 40.0 }), Rect::new(W / 2.0 - 187.0, y, 374.0, if self.phone { 92.0 } else { 76.0 })]
                .into_iter()
                .any(|r| r.contains(m))
    }
    /// Puts back what is waiting for a place, where there is no right mouse button.
    fn stop_button(&self) -> Rect {
        let f = self.hud_fit();
        let land = self.land();
        let low = f.t + (PANEL - land.t) * land.k / f.k;
        Rect::new(W / 2.0 - 80.0, low - 92.0, 160.0, 44.0)
    }
    /// Where the hero's power is used.
    fn power_pill(&self) -> Rect {
        let f = self.hud_fit();
        Rect::new(f.l + 20.0, f.t + 82.0, 196.0, 44.0)
    }
    /// The upgrade menu of a chosen tower, beside it and inside the window.
    fn tower_menu(&self, i: usize) -> Rect {
        let f = self.menu_fit();
        let s = f.k / self.land().k;
        let at = self.game.towers[i].at;
        let at = (at.0 / s, at.1 / s);
        let (w, h) = (292.0, 274.0);
        let x = if at.0 + 34.0 + w < f.r - 8.0 { at.0 + 34.0 } else { at.0 - 34.0 - w };
        let top = f.t + if self.phone { 102.0 } else { 84.0 };
        Rect::new(x, (at.1 - h / 2.0 - 10.0).clamp(top, (PANEL / s - 12.0 - h).max(top)), w, h)
    }

    fn keys(&mut self) {
        use KeyCode::*;
        if is_key_pressed(F11) {
            self.fill();
        }
        if is_key_pressed(M) {
            let on = !(self.audio.battle || self.audio.casino);
            (self.audio.battle, self.audio.casino) = (on, on);
            self.keep_settings();
        }
        match self.screen {
            Screen::Home => {
                if is_key_pressed(Enter) || is_key_pressed(Space) {
                    match self.saved_game() {
                        Some(g) => self.begin(g),
                        None => self.new_game(),
                    }
                }
            }
            Screen::Odds | Screen::Settings | Screen::Vault | Screen::Tech | Screen::Help | Screen::Enemies | Screen::Age => {
                let again = [(O, Screen::Odds), (T, Screen::Tech), (Enter, Screen::Age)].iter().any(|(k, s)| is_key_pressed(*k) && self.screen == *s);
                if self.screen == Screen::Tech {
                    for (i, k) in [Key1, Key2, Key3, Key4, Key5].into_iter().enumerate().take(tech::PAGES.len()) {
                        if is_key_pressed(k) {
                            self.tech_page = i;
                        }
                    }
                }
                if again || is_key_pressed(Escape) {
                    self.screen = self.behind;
                }
            }
            Screen::Paused => {
                if is_key_pressed(P) || is_key_pressed(Escape) {
                    self.screen = Screen::Play;
                }
            }
            Screen::Play if self.game.phase == Phase::Over => {
                if self.over > 1.0 && is_key_pressed(Enter) {
                    self.new_game();
                }
            }
            Screen::Play if self.gambling && [Escape, Enter, P].into_iter().any(is_key_pressed) => self.visit(false),
            Screen::Play if self.pops() && !self.gambling && [C, Space].into_iter().any(is_key_pressed) => self.visit(true),
            Screen::Play if self.gambling => self.casino_keys(),
            Screen::Play => {
                let keys = [Key1, Key2, Key3, Key4, Key5, Key6, Key7, Key8, Key9];
                for (key, kind) in keys.into_iter().zip(SQUADS.concat()) {
                    if is_key_pressed(key) {
                        self.shelf_tab = Cards::Troops;
                        self.game.buy(kind);
                    }
                }
                for ((key, _), kind) in TOWER_KEYS.into_iter().zip(TOWERS) {
                    if is_key_pressed(key) {
                        self.shelf_tab = Cards::Towers;
                        self.pick_tower(kind);
                    }
                }
                if is_key_pressed(T) {
                    self.show(Screen::Tech);
                }
                if is_key_pressed(F) {
                    self.faster();
                }
                if is_key_pressed(G) {
                    self.switch_auto();
                }
                if is_key_pressed(Enter) && self.game.phase == Phase::Break {
                    self.start_round();
                }
                if is_key_pressed(Backspace) && !self.game.queue.is_empty() {
                    self.cancel(self.game.queue.len() - 1);
                }
                if is_key_pressed(Z) {
                    self.game.pull_back();
                }
                if is_key_pressed(X) {
                    self.game.use_power();
                }
                self.casino_keys();
                if is_key_pressed(Escape) && (self.placing.is_some() || self.chosen.is_some()) {
                    self.placing = None;
                    self.chosen = None;
                } else if is_key_pressed(P) || is_key_pressed(Escape) {
                    self.screen = Screen::Paused;
                }
            }
        }
    }

    /// Keys for the games in the casino.
    fn casino_keys(&mut self) {
        use KeyCode::*;
        if is_key_pressed(Space) {
            self.bet();
        }
        if is_key_pressed(V) {
            self.game.split();
        }
        if is_key_pressed(H) {
            self.game.hit();
        }
        if is_key_pressed(S) {
            self.game.stand();
        }
        if is_key_pressed(D) {
            self.game.double();
        }
        if is_key_pressed(C) {
            self.open(PARLORS[(self.parlor as usize + 1) % PARLORS.len()].0);
        }
        if is_key_pressed(A) && self.parlor == Parlor::Baccarat && !self.game.betting() {
            self.pick = PICKS[(self.pick as usize + 1) % 3];
        }
        if is_key_pressed(A) && self.parlor == Parlor::Roulette && self.gambling {
            self.same_again();
        } else if is_key_pressed(A) && self.parlor == Parlor::Roulette && !self.game.betting() {
            let i = SPOTS.iter().position(|s| *s == self.spot).unwrap_or(0);
            self.spot = SPOTS[(i + 1) % SPOTS.len()];
        }
        for (key, by) in [(Left, -1.0), (Right, 1.0), (Down, -10.0), (Up, 10.0)] {
            // One step per press, then a steady run while held.
            if is_key_pressed(key) || (is_key_down(key) && self.held > 0.4) {
                self.nudge(by);
            }
        }
        let held = [Left, Right, Down, Up].iter().any(|k| is_key_down(*k));
        self.held = if held { self.held + get_frame_time() } else { 0.0 };
        if is_key_pressed(B) && !self.game.betting() {
            self.game.all_in = !self.game.all_in;
        }
        if is_key_pressed(O) {
            self.show(Screen::Odds);
        }
    }

    /// Switches between full screen and a window.
    fn fill(&mut self) {
        // Pages that sit inside another page may not be allowed to.
        let Some(now) = save::full_screen(self.full) else { return };
        self.full = !now;
        set_fullscreen(self.full);
        if !self.full && cfg!(not(target_arch = "wasm32")) {
            request_new_screen_size(W, H);
        }
    }

    /// Steps the battle speed through 1x, 2x and 3x.
    fn switch_auto(&mut self) {
        self.auto = !self.auto;
        self.rested = 0.0;
        self.keep_settings();
    }
    fn keep_settings(&self) {
        let all = [("battle", self.audio.battle), ("casino", self.audio.casino), ("popup", self.popup), ("auto", self.auto)];
        save::put(save::Slot::Settings, &all.map(|(name, on)| format!("{name} {}", on as u8)).join("\n"));
    }
    /// Reads what `keep_settings` wrote. Whatever is missing stays as it is.
    fn load_settings(&mut self) {
        let text = save::get(save::Slot::Settings).unwrap_or_default();
        for (name, value) in text.lines().filter_map(|l| l.split_once(' ')) {
            let on = value.trim() == "1";
            match name {
                "battle" => self.audio.battle = on,
                "casino" => self.audio.casino = on,
                "popup" => self.popup = on,
                "auto" => self.auto = on,
                _ => {}
            }
        }
    }
    /// Whether the casino is a room of its own. A phone has no space beside the battle.
    fn pops(&self) -> bool {
        self.popup || self.phone
    }
    /// Opens the pop-up casino, or leaves it. A bet has to end first.
    fn visit(&mut self, inside: bool) {
        if !self.game.betting() {
            self.gambling = inside && self.pops();
            self.placing = None;
            self.chosen = None;
            self.dragging = false;
        }
    }
    fn faster(&mut self) {
        self.game.speed = self.game.speed % 3.0 + 1.0;
    }

    fn update(&mut self, dt: f32) {
        self.clock += dt;
        self.keys();
        self.react();
        if self.screen == Screen::Play {
            self.owed += dt * SPEED;
            while self.owed >= STEP {
                self.owed -= STEP;
                if self.gambling { self.game.casino_step() } else { self.game.step() }
                self.react();
            }
            if self.game.phase == Phase::Over {
                if self.over == 0.0 {
                    self.tell_round();
                    self.bank();
                    save::put(save::Slot::Run, "");
                    self.saved.clear();
                }
                self.over += dt;
            }
            // With auto on, the next round waits just long enough to look around, and for whoever is busy placing or betting.
            let busy = self.placing.is_some() || self.chosen.is_some() || self.dragging || self.game.betting();
            if self.auto && self.game.phase == Phase::Break && !busy && !self.gambling {
                self.rested += dt;
                if self.rested > AUTO_WAIT {
                    self.start_round();
                }
            }
            self.save_in -= dt;
            if self.save_in < 0.0 && self.game.phase == Phase::Break && !self.game.betting() {
                self.save_in = 2.0;
                self.keep();
            }
            // Show lost health in lumps, so each number can be read.
            for i in 0..2 {
                self.hit_ago[i] += dt;
                let hp = self.game.bases[i].hp;
                self.lost[i].0 += (self.health[i] - hp).max(0.0);
                self.health[i] = hp;
                self.lost[i].1 += dt;
                if self.lost[i].0 >= 1.0 && self.lost[i].1 > 0.9 {
                    let x = BASE_FRONT[i] - [34.0, -34.0][i];
                    let text = format!("-{:.0}", self.lost[i].0);
                    self.floaters.push(Floater { at: vec2(x, BASE_FOOT - 108.0), text, life: 1.1, c: rgb(0xff8a78) });
                    self.lost[i] = (0.0, 0.0);
                }
            }
            self.board.1 += dt;
            self.banner.1 += dt;
            if let Some(t) = self.game.table.as_ref().filter(|t| matches!(t.rules, Rules::Roulette(_)) && t.stage != Stage::Done) {
                // The ball clicks past the pockets, slower and slower.
                if t.clock >= self.tick_at {
                    self.tick_at = t.clock + 0.06 + 0.22 * (t.clock / ROLL).powi(2);
                    self.audio.play_casino(&self.audio.tick, 0.16);
                }
            }
            if let Some(s) = &self.game.spin {
                self.reels = s.reels;
                if s.t >= self.tick_at && s.t < s.stops[2] {
                    self.tick_at = s.t + 0.09;
                    self.audio.play_casino(&self.audio.tick, 0.14);
                }
            }
        }
        self.era += (self.game.age() as f32 - self.era) * (dt * 2.0).min(1.0);
        self.shake = (self.shake - dt * 3.0).max(0.0);
        self.hurt.iter_mut().for_each(|h| *h = (*h - dt * 5.0).max(0.0));
        if self.screen != Screen::Paused {
            for s in &mut self.sparks {
                s.v.y += 900.0 * dt;
                s.at += s.v * dt;
                s.life -= dt;
            }
            self.sparks.retain(|s| s.life > 0.0);
            for f in &mut self.floaters {
                f.at.y -= 38.0 * dt;
                f.life -= dt;
            }
            self.floaters.retain(|f| f.life > 0.0);
        }
    }

    // ---- Drawing ----

    /// The casino sign of an age, with its middle at `x`, `y`.
    fn sign(&self, age: usize, x: f32, y: f32, k: f32, wild: bool) {
        art::sign(age, x, y, k, self.clock, wild);
        let word = |dx: f32, dy: f32, c: Color| {
            self.text("Casino", x + dx * k, y + (6.8 + dy) * k, 19.0 * k, c, 0.5);
        };
        match age {
            0 => {
                word(0.8, 0.9, rgb(0xe0d5c4));
                word(0.0, 0.0, rgb(0x7a2a1c));
            }
            1 => word(0.0, 0.0, rgb(0xffe28a)),
            3 => word(0.0, 0.0, rgb(0x8a2320)),
            4 | 5 => {
                let c = rgb([0x4fe0ff, 0x7ff0ff][age - 4]);
                for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                    word(dx, dy, fade(c, 0.4));
                }
                word(0.0, 0.0, mix(c, WHITE, 0.75));
            }
            _ => word(0.0, 0.0, CREAM),
        }
    }

    fn draw_battle(&self) {
        let (f, g, t) = (self.fit, &self.game, self.clock);
        field(f.l, f.r, f.t, PANEL + 10.0, self.era, t);
        for side in [Side::Player, Side::Enemy] {
            let i = side as usize;
            let front = BASE_FRONT[i];
            let age = if i == 0 { g.age() } else { rounds::look(g.round) };
            base(side, age, front, BASE_FOOT, BASE_SIZE, self.hurt[i], t);
        }
        self.draw_guns();
        // The casino sign over the player's door.
        self.sign(g.age(), BASE_FRONT[0] - 46.0, BASE_FOOT - 76.0, 0.95, g.betting());

        // Reach of the tower being placed or looked at
        let reach = |at: Vec2, r: f32, c: Color| {
            draw_poly(at.x, at.y, 60, r, 0.0, fade(c, 0.2));
            draw_poly_lines(at.x, at.y, 60, r, 0.0, 2.5, fade(c, 0.9));
        };
        // A power colours the whole land for as long as it works.
        if let Some((hero, left)) = g.spell {
            let c = shine(hero);
            draw_rectangle(f.l, f.t, f.r - f.l, PANEL - f.t, fade(c, 0.34 * (left * 1.5).min(1.0)));
        }
        if let Some(h) = g.hero.as_ref().filter(|h| self.placing.is_none() && self.mouse.distance(vec2(h.at.0, h.at.1 - 14.0)) < 26.0) {
            reach(vec2(h.at.0, h.at.1), hero::stats(g.hero_level).range, GOLD);
        }
        if let Some(tw) = self.chosen.and_then(|i| g.towers.get(i)) {
            reach(vec2(tw.at.0, tw.at.1), tw.stats().range, CREAM);
        }

        // Everything that stands on the ground, back to front.
        enum Thing<'a> {
            Prop(map::Prop, f32),
            Tower(&'a Tower),
            Hero(&'a Post),
            Unit(&'a Unit, f32),
        }
        let mut things: Vec<(Vec2, Thing)> = vec![];
        things.extend(map::PROPS.iter().chain(map::WILD.iter()).map(|p| (vec2(p.1, p.2), Thing::Prop(p.0, p.3))));
        // On windows of another shape the land goes on past the edges of the map.
        for i in 0..160 {
            let hash = |k: f32| ((i as f32 * 12.9898 + k).sin() * 43758.547).fract().abs();
            let (x, y) = (-560.0 + hash(1.0) * 2400.0, -420.0 + hash(5.0) * 860.0);
            let beside = (x < -6.0 || x > W + 6.0) && !(120.0..330.0).contains(&y);
            let above = y < 20.0 && !(400.0..880.0).contains(&x);
            if (beside || above) && x > f.l - 40.0 && x < f.r + 40.0 && y > f.t - 10.0 {
                things.push((vec2(x, y), Thing::Prop(map::Prop::Tree, 14.0 + hash(9.0) * 9.0)));
            }
        }
        // Whatever grows where a tower was built has been cleared away.
        things.retain(|(p, thing)| match thing {
            Thing::Prop(kind, size) if *kind != map::Prop::Pond => {
                let hides = |at| map::hides((p.x, p.y), *size, at);
                !g.towers.iter().any(|t| hides(t.at)) && !g.hero.iter().any(|h| hides(h.at))
            }
            _ => true,
        });
        things.extend(g.towers.iter().map(|w| (vec2(w.at.0, w.at.1 + 8.0), Thing::Tower(w))));
        things.extend(g.hero.iter().map(|h| (vec2(h.at.0, h.at.1 + 8.0), Thing::Hero(h))));
        for u in &g.units {
            // Look a little ahead to see which way the path turns.
            let (a, b) = (place(u.x - 6.0), place(u.x + 6.0));
            let turn = (b.x - a.x) * u.side.dir();
            let face = if turn.abs() < 1.5 { u.side.dir() } else { turn.signum() };
            // Troops fan out a little across the path so crowds stay readable.
            let across = vec2(a.y - b.y, b.x - a.x).normalize_or_zero() * ((u.id % 3) as f32 - 1.0) * 5.0;
            things.push((place(u.x) + across, Thing::Unit(u, face)));
        }
        things.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
        for (p, thing) in &things {
            match thing {
                Thing::Prop(map::Prop::Tree, size) => tree(p.x, p.y, *size, self.era),
                Thing::Prop(map::Prop::Bush, size) => bush(p.x, p.y, *size, self.era),
                Thing::Prop(map::Prop::Flowers, size) => flowers(p.x, p.y, *size),
                Thing::Prop(map::Prop::Rock, size) => rock(p.x, p.y, *size),
                Thing::Prop(map::Prop::Pond, size) => pond(p.x, p.y, *size, t),
                Thing::Hero(h) => {
                    draw_ellipse(p.x, p.y, 21.0, 8.0, 0.0, fade(GOLD, 0.75));
                    draw_ellipse(p.x, p.y, 17.0, 6.0, 0.0, fade(INK, 0.35));
                    let act = ((h.cooldown - 0.45) / 0.25).clamp(0.0, 1.0);
                    Fig::new(p.x, p.y, h.dir, HERO).hero(h.hero, team(Side::Player), act).draw(0.0, false);
                }
                Thing::Tower(w) => {
                    draw_ellipse(p.x, p.y, 19.0, 7.0, 0.0, fade(INK, 0.28));
                    let every = w.stats().every;
                    let kick = ((w.cooldown - every + 0.25) / 0.25).clamp(0.0, 1.0);
                    Fig::new(p.x, p.y, w.dir, FIGURE).tower(w.kind, w.form(), team(Side::Player), kick).draw(0.0, false);
                    if g.spell.is_some_and(|s| s.0 == Hero::Leonardo) && !helps(w.kind) {
                        draw_ellipse_lines(p.x, p.y, 24.0, 9.0, 0.0, 3.0, GOLD);
                    }
                    if w.wreck > 0.0 {
                        // Half apart already
                        let top = p.y - 66.0;
                        draw_rectangle(p.x - 22.0, top, 44.0, 8.0, INK);
                        draw_rectangle(p.x - 21.0, top + 1.0, 42.0 * w.wreck.min(1.0), 6.0, rgb(0xf0802c));
                        self.loud("Wrecker!", p.x, top - 6.0, 14.0, rgb(0xffb09f), 0.5);
                    }
                }
                Thing::Unit(u, face) => {
                    let half = enemy_stats(u.kind).half;
                    let size = FIGURE * if u.giant { 1.4 } else { 1.0 };
                    draw_ellipse(p.x, p.y, half + 4.0, 4.5, 0.0, fade(INK, 0.28));
                    if u.slow > 0.0 {
                        draw_ellipse(p.x, p.y + 1.0, half + 7.0, 6.0, 0.0, if g.age() < 2 { rgb(0x3b2a35) } else { rgb(0xd98a22) });
                    }
                    Fig::new(p.x, p.y, *face, size)
                        .unit(u.kind, u.age, team(u.side), u.walk * 0.8, u.swing)
                        .draw(u.flash, false);
                    // What a hero's power is doing to them
                    let (foe, high) = (u.side == Side::Enemy, tall(u.kind) * size);
                    match g.spell.map(|s| s.0) {
                        Some(Hero::Otzi) if foe => {
                            let w = half + 9.0;
                            rrect(p.x - w, p.y - high - 3.0, w * 2.0, high + 9.0, 7.0, fade(rgb(0xe8fbff), 0.9));
                            rrect(p.x - w + 2.0, p.y - high - 1.0, w * 2.0 - 4.0, high + 5.0, 6.0, rgb(0x9bdcf5));
                            Fig::new(p.x, p.y, *face, size).unit(u.kind, u.age, team(u.side), u.walk * 0.8, 0.0).draw(0.0, false);
                            rrect(p.x - w + 2.0, p.y - high - 1.0, w * 2.0 - 4.0, high + 5.0, 6.0, fade(rgb(0xbfeeff), 0.45));
                            draw_line(p.x - w * 0.5, p.y - high * 0.75, p.x - w * 0.1, p.y - high * 0.95, 2.5, fade(WHITE, 0.8));
                        }
                        Some(Hero::Turing) if foe => {
                            let at = *p - vec2(0.0, high + 32.0);
                            self.loud("Back!", at.x, at.y, 14.0, rgb(0x8ff0a8), 0.5);
                        }
                        Some(Hero::Joan | Hero::Leonidas | Hero::Roosevelt) if !foe => {
                            draw_ellipse_lines(p.x, p.y, half + 9.0, 7.0, 0.0, 3.0, GOLD);
                        }
                        _ => {}
                    }
                    if let Some(c) = u.class.filter(|_| u.side == Side::Enemy) {
                        badge(c, p.x, p.y - tall(u.kind) * size - 15.0, if u.kind == Kind::Boss { 11.0 } else { 7.0 });
                    }
                    if u.hp < u.max_hp {
                        let top = p.y - tall(u.kind) * size - 6.0;
                        let w = if u.kind == Kind::Boss { 64.0 } else { 28.0 };
                        draw_rectangle(p.x - w / 2.0, top, w, 6.0, INK);
                        draw_rectangle(p.x - w / 2.0 + 1.0, top + 1.0, (w - 2.0) * (u.hp / u.max_hp).max(0.0), 4.0, team(u.side));
                    }
                }
            }
        }

        for s in g.shots.iter().filter(|s| !s.unseen) {
            let up = match s.target {
                Target::Unit(id) if g.units.iter().any(|u| u.id == id && flies(u.kind)) => 62.0,
                _ => 18.0,
            };
            let (from, to) = (vec2(s.from.0, s.from.1), place(s.to_x) - vec2(0.0, up));
            if s.tower == Some(TowerKind::Storm) {
                let from = from - vec2(0.0, 14.0);
                let side = (to - from).perp().normalize_or_zero();
                for (w, c) in [(7.0, INK), (3.5, rgb(0x8fe3ff)), (1.5, WHITE)] {
                    let mut last = from;
                    for i in 1..=5 {
                        let bend = if i == 5 { 0.0 } else { ((s.to_x + i as f32 * 2.7) * 3.1).sin() * 11.0 };
                        let next = from.lerp(to, i as f32 / 5.0) + side * bend;
                        draw_line(last.x, last.y, next.x, next.y, w, c);
                        last = next;
                    }
                }
                continue;
            }
            let lob = match s.tower {
                Some(TowerKind::Spear) => 0.0,
                Some(_) => 46.0,
                None => 20.0,
            };
            let at = |t: f32| from.lerp(to, t) - vec2(0.0, lob * 4.0 * t * (1.0 - t));
            let (p, q) = (at(s.t), at((s.t - 0.12).max(0.0)));
            let ball = |r: f32, c: Color| {
                draw_poly(p.x, p.y, 16, r + 1.8, 0.0, INK);
                draw_poly(p.x, p.y, 16, r, 0.0, c);
            };
            match s.tower {
                Some(TowerKind::Boulder) => ball(6.5, [rgb(0xa89a90), rgb(0xa89a90), rgb(0x4a4650), INK, rgb(0x4a4650), rgb(0x8ff0ff)][s.age]),
                Some(TowerKind::Tar) => ball(5.0, [rgb(0x5a4350), rgb(0x5a4350), rgb(0xf0a02c), rgb(0xe8eef0), rgb(0xf0802c), rgb(0xbfeaff)][s.age]),
                None if s.splash > 0.0 => {
                    draw_poly(q.x, q.y, 14, 5.0, 0.0, fade(rgb(0xf0802c), 0.8));
                    ball(5.0, [rgb(0xb5703a), BRASS, rgb(0x3a3844), INK, RED, rgb(0x8ff0ff)][s.age]);
                }
                None if s.age == 0 => ball(3.2, rgb(0xa89a90)),
                _ if s.age == AGES - 1 => {
                    // Lasers
                    let q = at((s.t - 0.3).max(0.0));
                    draw_line(q.x, q.y, p.x, p.y, 7.0, fade(rgb(0x5fe0ff), 0.45));
                    draw_line(q.x, q.y, p.x, p.y, 2.6, WHITE);
                }
                _ => {
                    draw_line(q.x, q.y, p.x, p.y, 4.5, INK);
                    draw_line(q.x, q.y, p.x, p.y, 2.0, CREAM);
                }
            }
        }
        for m in g.meteors.iter().filter(|m| m.delay < 0.55 && g.phase != Phase::Break) {
            let p = place(m.x) - vec2(m.delay * 420.0, m.delay * 800.0);
            for (d, r, c) in [(48.0, 7.0, rgb(0xd8392f)), (28.0, 11.0, rgb(0xf0802c)), (12.0, 14.0, GOLD)] {
                draw_poly(p.x - d * 0.46, p.y - d * 0.88, 16, r, 0.0, fade(c, 0.85));
            }
            draw_poly(p.x, p.y, 16, 13.0, 0.0, INK);
            draw_poly(p.x, p.y, 16, 11.0, 0.0, rgb(0x8d8078));
        }

        if let Some(what) = self.placing.filter(|_| self.mouse.y < PANEL && self.mouse.y > f.t) {
            let mouse = self.aim();
            let at = (mouse.x, mouse.y);
            let (free, range) = match what {
                Placing::Tower(kind) => (g.can_tower(kind) && g.free_spot(at), tower_stats(kind, 0).range),
                Placing::Hero(hero) => (g.hero_fits(hero, at), hero::stats(g.hero_level).range),
            };
            let ok = free && !self.over_hud();
            reach(mouse, range, if ok { CREAM } else { RED });
            let cloth = if ok { team(Side::Player) } else { RED };
            let fig = |s| Fig::new(mouse.x, mouse.y + 8.0, 1.0, s);
            match what {
                Placing::Tower(kind) => fig(FIGURE).tower(kind, 0, cloth, 0.0),
                Placing::Hero(hero) => fig(HERO).hero(hero, cloth, 0.0),
            }
            .draw(0.0, !ok);
        }
    }

    /// The weapons of both castles, up on the wall.
    fn draw_guns(&self) {
        self.draw_armed(Side::Player);
        self.draw_armed(Side::Enemy);
    }
    fn draw_armed(&self, side: Side) {
        let (g, cloth, mine) = (&self.game, team(side), side == Side::Player);
        let age = if mine { g.age() } else { rounds::look(g.round) };
        let gun = |i: usize| if mine { g.gun(i) } else { g.enemy_gun(i) };
        let flip = |x: f32| if mine { x } else { W - x };
        let dir = side.dir();
        // How high the roof is at the two places, in each age
        let (left, right) = [(192.0, 214.0), (194.0, 223.0), (200.0, 200.0), (199.0, 199.0), (199.0, 199.0), (214.0, 214.0)][age];
        let kick = |i: usize| gun(i).map_or(0.0, |s| ((g.guns[side.idx()][i] - s.every) / 0.3 + 1.0).clamp(0.0, 1.0));
        let archers = if mine { g.techs.level(GUNS[0].1).min(3) } else { (1 + g.round / 20).min(3) };
        for n in 0..archers {
            let x = 52.0 + n as f32 * 17.0;
            Fig::new(flip(x), left, dir, 0.56).unit(Kind::Ranged, age, cloth, 0.0, kick(0)).draw(0.0, false);
        }
        if gun(1).is_some() {
            Fig::new(flip(107.0), right, dir, 0.66).tower(TowerKind::Boulder, age.max(1), cloth, kick(1)).draw(0.0, false);
        }
        if gun(2).is_some() {
            // The pot hangs from a beam beside the gate.
            let mut f = Fig::beam(flip(120.0), 246.0, dir);
            f = f.tower(TowerKind::Tar, age.min(2), cloth, kick(2));
            f.draw(0.0, false);
        }
    }

    /// Everything that can be bought for the chosen tower. Clicks are handled in `map_clicks`.
    fn draw_tower_menu(&self) {
        let Some(i) = self.chosen.filter(|i| *i < self.game.towers.len()) else { return };
        let (g, m) = (&self.game, self.tower_menu(i));
        let t = &g.towers[i];
        rrect(m.x - 4.0, m.y - 4.0, m.w + 8.0, m.h + 8.0, 17.0, INK);
        rrect(m.x, m.y, m.w, m.h, 14.0, CREAM);
        self.text(tower_stats(t.kind, t.form()).name, m.x + 16.0, m.y + 29.0, 24.0, rgb(0xa92a2c), 0.0);
        let s = t.stats();
        let line = match t.kind {
            TowerKind::Mint => format!("Pays {} a round", num(g.mint_pay(i))),
            TowerKind::Forge | TowerKind::Drum => format!("+{:.0}% damage", s.boost * 100.0),
            _ => format!("{} damage, {:.2} s", num(s.dmg), s.every),
        };
        self.text(&line, m.x + m.w - 14.0, m.y + 28.0, 14.0, rgb(0x7d5a50), 1.0);
        let skill = match t.kind {
            TowerKind::Spear => ("Quick hands", "+10% speed"),
            TowerKind::Boulder => ("Big blast", "+10% width"),
            TowerKind::Tar => ("Burning", "1% health a second"),
            TowerKind::Storm => ("Chain lightning", "+10% width"),
            TowerKind::Forge => ("Sharp tools", "Towers fire 3% faster"),
            TowerKind::Drum => ("Field kitchen", "Troops heal 1% a second"),
            TowerKind::Mint => ("Tax post", "+10% kill gold nearby"),
        };
        let next = (t.form() + 1).min(AGES - 1);
        for track in TRACKS {
            let n = t.ups[track as usize];
            let (name, gives) = match track {
                Track::Form if n as usize == next => ("Newest form", "Nothing better is known"),
                Track::Form => (tower_stats(t.kind, next).name, if helps(t.kind) { "+10% to what it gives" } else { "+10% damage and speed" }),
                Track::Power => ("Power", if helps(t.kind) { "+10% to what it gives" } else { "+10% damage" }),
                Track::Skill => skill,
                Track::Reach => ("Long reach", "+8% range"),
            };
            let r = menu_row(m, track as usize);
            let cost = g.upgrade_cost(i, track);
            let on = cost.is_some_and(|c| g.gold >= c);
            let (_, lift) = self.button(r, if track == Track::Form { GOLD } else { rgb(0xf0d6a2) }, on);
            self.text(name, r.x + 12.0, r.y + 18.0 + lift, 18.0, INK, 0.0);
            self.text(gives, r.x + 12.0, r.y + 33.0 + lift, 13.5, INK, 0.0);
            let right = r.x + r.w - 10.0;
            match cost {
                Some(c) => {
                    let w = self.text(&num(c), right, r.y + 25.0 + lift, 20.0, INK, 1.0);
                    coin(right - w - 13.0, r.y + 18.0 + lift, 8.0);
                    // Levels it already has
                    if track != Track::Form && n > 0 {
                        self.text(&format!("Level {n}"), r.x + 160.0, r.y + 33.0 + lift, 13.5, rgb(0x1c6b52), 0.5);
                    }
                }
                None if g.track_full(i, track) => {
                    self.text("Full", right, r.y + 25.0, 18.0, INK, 1.0);
                }
                None => {
                    self.text(&format!("In {}", THE_AGE[next]), right, r.y + 25.0, 14.5, INK, 1.0);
                }
            }
        }
        let r = menu_row(m, TRACKS.len());
        let (_, lift) = self.button(r, rgb(0xe8a08c), true);
        self.text(&format!("Sell for {}", num(g.sell_price(i))), r.x + r.w / 2.0, r.y + 21.0 + lift, 18.0, INK, 0.5);
    }

    /// Battle effects sit behind the control panel, slot machine effects in front of it.
    fn draw_sparks(&self, slots: bool) {
        for s in self.sparks.iter().filter(|s| s.slots == slots) {
            if s.coin {
                coin(s.at.x, s.at.y, s.size * 1.7);
            } else {
                draw_poly(s.at.x, s.at.y, 8, s.size, 0.0, fade(s.c, (s.life * 2.5).min(1.0)));
            }
        }
        for f in self.floaters.iter().filter(|_| !slots) {
            self.loud(&f.text, f.at.x, f.at.y, 24.0, fade(f.c, (f.life * 2.0).min(1.0)), 0.5);
        }
    }

    fn draw_hud(&mut self) {
        // Short enough to leave the top of the path free
        const BAR: f32 = 262.0;
        let g = &self.game;
        for (i, name) in ["Your base", "Enemy base"].iter().enumerate() {
            let a = &g.bases[i];
            let (x, align) = if i == 0 { (self.fit.l + 20.0, 0.0) } else { (self.fit.r - 20.0 - BAR, 1.0) };
            let y = self.fit.t + 18.0;
            let k = (a.hp / a.max_hp).clamp(0.0, 1.0);
            rrect(x - 3.0, y - 3.0, BAR + 6.0, 34.0, 12.0, INK);
            rrect(x, y, BAR, 28.0, 10.0, rgb(0x5d4038));
            if k > 0.07 {
                let w = BAR * k;
                let c = mix(team([Side::Player, Side::Enemy][i]), WHITE, self.hurt[i] * 0.6);
                rrect(if i == 0 { x } else { x + BAR - w }, y, w, 28.0, 10.0, c);
            }
            self.loud(name, x + 10.0 + (BAR - 20.0) * align, y + 21.0, 20.0, CREAM, align);
            self.loud(&format!("{} health", num(a.hp.max(0.0).ceil())), x + BAR - 10.0 - (BAR - 20.0) * align, y + 21.0, 20.0, CREAM, 1.0 - align);
            // Say why the bar is going down.
            if g.phase == Phase::Battle && self.hit_ago[i] < 1.5 {
                let why = if i == 0 { "Enemies are hitting your base" } else { "Your troops are hitting the base" };
                self.loud(why, x + BAR * align, y + if i == 1 { if self.phone { 94.0 } else { 82.0 } } else if g.hero.is_some() { 126.0 } else { 76.0 }, 18.0, rgb(0xffb09f), align);
            }
        }
        // Diamonds, which open the page of permanent upgrades
        let r = Rect::new(self.fit.r - 20.0 - 176.0, self.fit.t + 52.0, 176.0, if self.phone { 36.0 } else { 26.0 });
        let hot = self.over(r) && self.screen == Screen::Play;
        rrect(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0, 10.0, INK);
        rrect(r.x, r.y, r.w, r.h, 8.0, if hot { rgb(0x3f7fa3) } else { rgb(0x2f5f7d) });
        let mid = r.y + r.h / 2.0;
        gem(r.x + 18.0, mid, 8.5);
        let n = self.vault.gems + g.gems;
        let w = self.text(&format!("{n}"), r.x + 34.0, mid + 6.5, 18.0, CREAM, 0.0);
        self.text("Upgrades", r.x + 44.0 + w, mid + 6.0, 15.0, CREAM, 0.0);
        if hot && self.click {
            self.click = false;
            return self.show(Screen::Vault);
        }
        // How far it is to the next age
        let (x, y) = (self.fit.l + 20.0, self.fit.t + 52.0);
        rrect(x - 3.0, y - 3.0, BAR + 6.0, 24.0, 9.0, INK);
        rrect(x, y, BAR, 18.0, 7.0, rgb(0x5d4038));
        let line = match g.progress() {
            Some((have, need)) => {
                let from = AGE_POINTS[g.age()] as f32;
                let k = ((have as f32 - from) / (need as f32 - from)).clamp(0.0, 1.0);
                rrect(x, y, 14.0 + (BAR - 14.0) * k, 18.0, 7.0, BRASS);
                format!("{}: {have} of {need} to {}", AGE_NAMES[g.age()], AGE_NAMES[g.age() + 1])
            }
            None => {
                rrect(x, y, BAR, 18.0, 7.0, BRASS);
                format!("{}: the last age", AGE_NAMES[g.age()])
            }
        };
        self.text(&line, x + BAR / 2.0, y + 14.0, 14.0, CREAM, 0.5);
        let left = match (g.phase, g.enemies_left()) {
            (Phase::Break, _) => "get ready".to_string(),
            (_, 0) => "storm their base!".to_string(),
            (_, 1) => "1 enemy left".to_string(),
            (_, n) => format!("{n} enemies left"),
        };
        self.loud(&format!("Round {}: {left}", g.round), W / 2.0, self.fit.t + 42.0, 28.0, CREAM, 0.5);

        if self.placing.is_some() {
            if self.touch {
                let r = self.stop_button();
                self.loud("Tap or slide to a place beside the path", W / 2.0, r.y + 74.0, 21.0, CREAM, 0.5);
                let (hit, lift) = self.button(r, CREAM, true);
                self.text("Cancel", r.x + 80.0, r.y + 30.0 + lift, 23.0, INK, 0.5);
                if hit && self.screen == Screen::Play {
                    self.placing = None;
                    self.click = false;
                    self.finger.up = false;
                }
            } else {
                self.loud("Click anywhere beside the path. Right click to cancel", W / 2.0, PANEL - 18.0, 21.0, CREAM, 0.5);
            }
        } else if g.betting() && g.phase == Phase::Battle && self.banner.1 >= 2.8 && self.screen == Screen::Play {
            self.loud("Battle slowed while your bet runs", W / 2.0, 112.0, 21.0, CREAM, 0.5);
        }
        if self.banner.1 < 2.8 && g.phase != Phase::Over {
            let b = self.banner.1;
            let a = (b * 6.0).min(1.0) * ((2.8 - b) * 2.5).min(1.0);
            self.loud(&self.banner.0, W / 2.0, 176.0 - (1.0 - (b * 6.0).min(1.0)) * 20.0, 44.0, fade(rgb(0xffe28a), a), 0.5);
        }

        if let Some(left) = g.siege.filter(|_| g.enemies_left() == 0) {
            let r = Rect::new(W / 2.0 - 132.0, self.fit.t + if self.phone { 112.0 } else { 98.0 }, 264.0, 38.0);
            let (hit, lift) = self.button(r, CREAM, true);
            self.text(&format!("Pull back (Z), {:.0} s left", left.ceil()), r.x + 132.0, r.y + 25.0 + lift, 18.0, INK, 0.5);
            if hit && self.screen == Screen::Play {
                self.game.pull_back();
                self.click = false;
            }
        }
        let g = &self.game;

        // The hero's power fills up from the left
        if let Some(p) = &g.hero {
            let (r, a) = (self.power_pill(), p.hero.about());
            let known = g.hero_level >= hero::POWER_AT;
            let ready = g.power_ready();
            let working = g.spell.map(|s| s.1);
            let glow = if ready { 0.5 + 0.5 * (self.clock * 5.0).sin() } else { 0.0 };
            rrect(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0, 14.0, mix(INK, GOLD, glow));
            rrect(r.x, r.y, r.w, r.h, 11.0, rgb(0x5d4038));
            let k = if known && g.phase == Phase::Battle { 1.0 - g.rest / hero::REST } else { 0.0 };
            if k > 0.12 {
                rrect(r.x, r.y, r.w * k, r.h, 11.0, if ready { RED } else { rgb(0x8a5a3c) });
            }
            Fig::new(r.x + 23.0, r.y + 39.0, 1.0, 0.52).hero(p.hero, team(Side::Player), 0.0).draw(0.0, false);
            let line = match () {
                _ if !known => format!("Level {}, power at {}", g.hero_level, hero::POWER_AT),
                _ if ready => format!("Level {}: {}", g.hero_level, if self.touch { "tap to use" } else { "press X" }),
                _ if working.is_some() => format!("Working: {:.1} s left", working.unwrap_or(0.0)),
                _ if g.phase == Phase::Battle => format!("Level {}: in {:.0} s", g.hero_level, g.rest.ceil()),
                _ => format!("Level {}", g.hero_level),
            };
            self.text(a.power, r.x + 48.0, r.y + 19.0, 18.0, CREAM, 0.0);
            self.text(&line, r.x + 48.0, r.y + 36.0, 14.0, CREAM, 0.0);
            if self.over(r) && self.screen == Screen::Play {
                if !self.touch || self.finger.held > 0.3 {
                    self.hero_sheet(p.hero, r.x, r.y + r.h + 10.0);
                }
                if self.click {
                    self.game.use_power();
                    self.click = false;
                }
            }
        }
        let g = &self.game;

        // Small round buttons under the clock
        let speed = format!("Speed {}x (F)", g.speed);
        let auto = if self.auto { "Auto on (G)" } else { "Auto off (G)" };
        for (i, label) in ["Pause", &speed, auto, "Tech (T)"].iter().enumerate() {
            let r = if self.phone {
                Rect::new(W / 2.0 - 183.0 + i as f32 * 92.0, self.fit.t + 56.0, 88.0, 42.0)
            } else {
                Rect::new(W / 2.0 - 245.0 + i as f32 * 124.0, self.fit.t + 56.0, 118.0, 28.0)
            };
            let hot = self.over(r);
            rrect(r.x, r.y, r.w, r.h, 12.0, fade(INK, if hot { 0.9 } else { 0.72 }));
            self.text(label, r.x + r.w / 2.0, r.y + r.h / 2.0 + 6.0, 18.0, CREAM, 0.5);
            if hot && self.click && self.screen == Screen::Play {
                match i {
                    0 => self.screen = Screen::Paused,
                    1 => self.faster(),
                    2 => self.switch_auto(),
                    _ => self.show(Screen::Tech),
                }
                self.click = false;
            }
        }
    }

    /// Everything about a hero, with the numbers at the present level.
    fn hero_sheet(&self, h: Hero, x: f32, y: f32) {
        let (a, now) = (h.about(), self.game.hero_level);
        let (w, high) = (424.0, 152.0);
        rrect(x - 3.0, y - 3.0, w + 6.0, high + 6.0, 13.0, INK);
        rrect(x, y, w, high, 10.0, CREAM);
        let red = rgb(0xa3261e);
        let (l, r) = (x + 14.0, x + w - 14.0);
        let n = self.text(a.name, l, y + 26.0, 21.0, red, 0.0);
        self.text(a.who, l + n + 9.0, y + 26.0, 14.5, rgb(0x7d3a35), 0.0);
        self.text(&format!("Level {now}"), r, y + 26.0, 17.0, rgb(0x1c6b52), 1.0);
        self.text(&format!("Always: {}", a.bonus.to_lowercase()), l, y + 48.0, 16.0, INK, 0.0);
        draw_line(l, y + 57.0, r, y + 57.0, 1.5, rgb(0xe3c48c));
        let level = now.max(hero::POWER_AT);
        self.text(&format!("Power: {}", a.power), l, y + 78.0, 18.0, red, 0.0);
        for (i, line) in h.power(level).iter().enumerate() {
            self.text(line, l, y + 98.0 + i as f32 * 18.0, 16.0, INK, 0.0);
        }
        let when = if now < hero::POWER_AT {
            format!("Learned at level {}. A level comes every {} rounds.", hero::POWER_AT, hero::LEARNS)
        } else {
            format!("Ready {:.0} s into each round, then again after {:.0} s.", hero::WARM_UP, hero::REST)
        };
        self.text(&when, l, y + 139.0, 14.5, rgb(0x1c6b52), 0.0);
    }

    fn draw_panel(&mut self) {
        if self.phone {
            return self.draw_strip();
        }
        let f = self.fit;
        draw_rectangle(f.l, PANEL, f.r - f.l, f.b - PANEL, FELT);
        draw_rectangle(f.l, PANEL - 5.0, f.r - f.l, 12.0, INK);
        draw_rectangle(f.l, PANEL - 2.0, f.r - f.l, 6.0, BRASS);

        // Purse, the two sets of cards, and army size
        let (left, right) = self.shelf();
        coin(left + 14.0, 486.0, 11.5);
        self.text(&num(self.game.gold.floor()), left + 31.0, 496.0, 28.0, rgb(0xffd666), 0.0);
        self.text(&format!("Army {} of {}", self.game.army(), self.game.army_max()), left + 3.0, 511.0, 14.5, CREAM, 0.0);
        for (i, (label, tab)) in [("Troops", Cards::Troops), ("Towers", Cards::Towers), ("Heroes", Cards::Heroes)].into_iter().enumerate() {
            let r = Rect::new(left + 134.0 + i as f32 * 89.0, 479.0, 82.0, 30.0);
            let open = self.shelf_tab == tab;
            let hot = !open && self.over(r);
            rrect(r.x - 2.5, r.y - 2.5, r.w + 5.0, r.h + 5.0, 12.0, INK);
            rrect(r.x, r.y, r.w, r.h, 10.0, if open { GOLD } else if hot { rgb(0xb8443c) } else { rgb(0x8a2a38) });
            self.text(label, r.x + r.w / 2.0, r.y + 21.5, 18.0, if open { INK } else { CREAM }, 0.5);
            if hot && self.click && self.screen == Screen::Play {
                self.shelf_tab = tab;
                self.placing = None;
                self.click = false;
            }
        }
        match self.shelf_tab {
            Cards::Troops => self.troop_cards(),
            Cards::Towers => (0..TOWERS.len()).for_each(|i| self.tower_card(i)),
            Cards::Heroes => self.hero_cards(),
        }
        self.draw_queue(left + 404.0, right);

        // The casino, with its own scale
        let mouse = self.mouse;
        self.fit = f.shrunk(CASINO, W - 14.0, f.r - 14.0);
        self.mouse = self.point(&self.fit);
        set_camera(&self.fit.camera(Vec2::ZERO));
        if self.popup {
            self.draw_door();
        } else {
            self.draw_machine();
            self.draw_sparks(true);
        }
        self.fit = f;
        self.mouse = mouse;
        set_camera(&self.fit.camera(Vec2::ZERO));
    }

    /// What stands in the corner while the casino is a pop-up.
    fn draw_door(&mut self) {
        let (x, top) = (704.0, 398.0);
        let (frame, inside, name) = CASINOS[self.game.age()];
        rrect(x - 4.0, top - 4.0, 564.0, 318.0, 26.0, INK);
        rrect(x, top, 556.0, 310.0, 22.0, rgb(frame));
        rrect(x + 18.0, top + 18.0, 520.0, 274.0, 14.0, rgb(inside));
        bulbs(x + 9.0, top + 9.0, 538.0, 292.0, 25.0, self.clock, false);
        let mid = x + 278.0;
        self.text(name, mid, top + 74.0, 40.0, rgb(0xffd666), 0.5);
        for (i, s) in [Sym::Coin, Sym::Beast, Sym::Coin].into_iter().enumerate() {
            symbol(s, mid + (i as f32 - 1.0) * 92.0, top + 124.0, 0.8, self.game.age());
        }
        let r = Rect::new(mid - 190.0, top + 176.0, 380.0, 62.0);
        let (hit, lift) = self.button(r, RED, true);
        self.text("Open the casino (C)", mid, r.y + 41.0 + lift, 31.0, CREAM, 0.5);
        self.text("The battle waits while you gamble.", mid, top + 272.0, 20.0, CREAM, 0.5);
        if hit && self.screen == Screen::Play {
            self.click = false;
            self.visit(true);
        }
    }
    /// Where the cards start and end: from the edge of the window to the casino.
    fn shelf(&self) -> (f32, f32) {
        (self.fit.l + 20.0, self.fit.r - 500.0)
    }
    /// The troops in training, the first one on the left. A click takes one out again.
    fn draw_queue(&mut self, left: f32, right: f32) {
        let (top, high) = (474.0, 37.0);
        let gap = 4.0;
        // The first place is wider, with room for a name and a bar.
        let small = ((right - left - 98.0) / (QUEUE_MAX - 1) as f32 - gap).min(44.0);
        let first = right - left - (small + gap) * (QUEUE_MAX - 1) as f32;
        let mut away = None;
        for i in 0..QUEUE_MAX {
            let x = if i == 0 { left } else { left + first + gap + (i - 1) as f32 * (small + gap) };
            let r = Rect::new(x, top, if i == 0 { first } else { small }, high);
            let g = &self.game;
            let Some(order) = g.queue.get(i) else {
                rrect(r.x, r.y, r.w, r.h, 8.0, rgb(0x3f0d1c));
                if i == 0 {
                    self.text("Training", r.x + r.w / 2.0, r.y + 16.0, 13.5, fade(CREAM, 0.6), 0.5);
                    self.text("queue", r.x + r.w / 2.0, r.y + 30.0, 13.5, fade(CREAM, 0.6), 0.5);
                }
                continue;
            };
            let (kind, age) = (order.kind, g.troop_age(order.kind));
            let hot = self.over(r) && self.screen == Screen::Play;
            rrect(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0, 9.0, INK);
            rrect(r.x, r.y, r.w, r.h, 7.0, if hot { rgb(0xf3b8a4) } else if i == 0 { CREAM } else { rgb(0xe6d3b3) });
            let long = if places(kind) > 1 && kind != Kind::Strong { 0.7 } else { 1.0 };
            let size = (30.0 / tall(kind)).min(0.5) * long * slim(kind, age);
            let foot = if i == 0 { r.x + 18.0 } else { r.x + r.w / 2.0 - 1.0 };
            Fig::new(foot, r.y + 34.0, 1.0, size).unit(kind, age, team(Side::Player), 0.0, 0.0).draw(0.0, false);
            if i == 0 {
                let label = name(kind, age);
                let (x, w) = (r.x + 36.0, r.w - 41.0);
                let word = label.split(' ').next_back().unwrap_or(label);
                self.text(word, x, r.y + 18.0, if word.len() > 8 { 10.0 } else if word.len() > 7 { 11.0 } else { 12.5 }, INK, 0.0);
                rrect(x, r.y + 24.0, w, 8.0, 4.0, rgb(0xcbb48f));
                rrect(x, r.y + 24.0, (w * g.trained()).max(8.0), 8.0, 4.0, rgb(0x2f8f6b));
            }
            // A small cross says it can be taken out.
            let (cx, cy) = (r.x + r.w - 3.0, r.y + 2.0);
            draw_poly(cx, cy, 20, 7.0, 0.0, INK);
            draw_poly(cx, cy, 20, 5.5, 0.0, if hot { RED } else { rgb(0x8a5a50) });
            for d in [-1.0, 1.0] {
                draw_line(cx - 2.4, cy - 2.4 * d, cx + 2.4, cy + 2.4 * d, 1.6, CREAM);
            }
            if hot {
                away = Some((i, r, format!("Cancel {}: get {} of {} gold back", name(kind, age).to_lowercase(), num(g.cancel_price(i)), num(order.paid))));
            }
        }
        if let Some((i, r, line)) = away {
            let w = line.len() as f32 * 7.6 + 24.0;
            let x = (r.x + r.w / 2.0 - w / 2.0).min(right - w);
            rrect(x - 2.5, 429.5, w + 5.0, 33.0, 11.0, INK);
            rrect(x, 432.0, w, 28.0, 9.0, CREAM);
            self.text(&line, x + w / 2.0, 451.5, 16.0, INK, 0.5);
            if self.click {
                self.cancel(i);
                self.click = false;
            }
        }
    }
    fn cancel(&mut self, i: usize) {
        if self.game.cancel(i) {
            self.audio.play(&self.audio.coin, 0.3);
        }
    }

    /// Nine troops in three groups, one for each type.
    fn troop_cards(&mut self) {
        let mut tip = None;
        let (left, right) = self.shelf();
        let pitch = (right - left + 12.5) / 3.0;
        let wide = (pitch - 20.5) / 3.0;
        for (s, squad) in SQUADS.iter().enumerate() {
            let x = left + s as f32 * pitch;
            for (n, kind) in squad.iter().enumerate() {
                let r = Rect::new(x + n as f32 * (wide + 4.0), 547.0, wide, 155.0);
                if self.troop_card(*kind, s * 3 + n + 1, r) {
                    tip = Some((*kind, r));
                }
            }
        }
        // Above the cards: what beats what, or all about the troop under the mouse
        if let Some((kind, r)) = tip.filter(|_| self.screen == Screen::Play) {
            return self.troop_tip(kind, r);
        }
        let plural = ["Fighters", "Shooters", "Heavies"];
        for (s, c) in CLASSES.into_iter().enumerate() {
            let x = left + s as f32 * pitch;
            rrect(x, 516.0, pitch - 12.5, 21.0, 8.0, rgb(0x3f0d1c));
            badge(c, x + 13.0, 526.5, 7.5);
            let line = format!("{} beat {}", plural[s], plural[c.beats() as usize].to_lowercase());
            let w = self.text(&line, x + 26.0, 532.0, 15.5, CREAM, 0.0);
            badge(c.beats(), x + w + 38.0, 526.5, 7.5);
        }
    }

    /// Returns whether the mouse is on it.
    fn troop_card(&mut self, kind: Kind, key: usize, r: Rect) -> bool {
        let g = &self.game;
        let (age, joined, on) = (g.troop_age(kind), g.joined(kind), g.can_buy(kind));
        let (cloth, mid) = (team(Side::Player), r.x + r.w / 2.0);
        let brown = rgb(0x7d3a35);
        // Between rounds, waiting troops can be sent home from the corner of their card.
        let waiting = if g.phase == Phase::Break { g.benched(kind) } else { 0 };
        let corner = Rect::new(r.x - 3.0, r.y - 9.0, 24.0, 24.0);
        let away = waiting > 0 && self.over(corner);
        if away && self.click && self.screen == Screen::Play {
            self.game.dismiss(kind);
            self.audio.play(&self.audio.coin, 0.3);
            self.click = false;
        }
        let (hit, lift) = self.button(r, if joined { CREAM } else { rgb(0xb9a48e) }, on);
        let y = r.y + lift;
        // Long names take two lines.
        let words: Vec<&str> = name(kind, age).split(' ').collect();
        for (i, w) in words.iter().enumerate() {
            let top = if words.len() == 1 { 23.0 } else { 17.0 + i as f32 * 14.0 };
            self.text(w, mid, y + top, if words.len() > 1 { 14.0 } else if w.len() > 8 { 13.5 } else { 15.0 }, INK, 0.5);
        }
        let wide = if places(kind) > 1 && kind != Kind::Strong { 0.82 } else { 1.0 };
        let fig = Fig::new(mid - if places(kind) > 1 { 5.0 } else { 1.0 }, y + 104.0, 1.0, (64.0 / tall(kind)).min(1.05) * wide * slim(kind, age));
        let fig = fig.unit(kind, age, cloth, 0.0, 0.0);
        if joined { fig.draw(0.0, !on) } else { fig.shadow() }
        draw_poly(r.x + 12.0, y + 44.0, 24, 8.5, 0.0, fade(INK, if on { 1.0 } else { 0.6 }));
        self.text(&format!("{key}"), r.x + 12.0, y + 48.5, 13.0, CREAM, 0.5);
        if !joined {
            self.text("From", mid, y + 124.0, 14.0, INK, 0.5);
            self.text(&format!("round {}", rounds::joins(kind)), mid, y + 140.0, 14.0, INK, 0.5);
            return self.over(r);
        }
        let job = match kind {
            Kind::Melee => "all-round",
            Kind::Scout => "very fast",
            Kind::Guard => "stops arrows",
            Kind::Ranged => "long reach",
            Kind::Healer => "heals others",
            Kind::Bomber => "hits groups",
            _ => ["", "", "2 places", "3 places"][places(kind)],
        };
        self.text(job, mid, y + 121.0, 13.0, brown, 0.5);
        let g = &self.game;
        let w = self.text(&num(g.price(kind)), mid + 8.0, y + 143.0, 20.0, if on { INK } else { rgb(0x7d5a50) }, 0.5);
        coin(mid - w / 2.0 - 4.0, y + 136.0, 7.5);
        let badge_at = vec2(r.x + r.w - 8.0, r.y + 1.0);
        let n = waiting;
        if n > 0 {
            draw_poly(badge_at.x, badge_at.y, 24, 11.5, 0.0, INK);
            draw_poly(badge_at.x, badge_at.y, 24, 9.0, 0.0, RED);
            self.text(&format!("{n}"), badge_at.x, badge_at.y + 5.5, 15.0, CREAM, 0.5);
        } else if g.round > 1 && rounds::joins(kind) == g.round {
            rrect(badge_at.x - 30.0, badge_at.y - 10.0, 38.0, 20.0, 9.0, INK);
            rrect(badge_at.x - 28.0, badge_at.y - 8.0, 34.0, 16.0, 7.0, GOLD);
            self.text("New", badge_at.x - 11.0, badge_at.y + 5.0, 14.0, INK, 0.5);
        }
        if waiting > 0 {
            let (cx, cy) = (r.x + 9.0, r.y + 3.0);
            draw_poly(cx, cy, 24, 11.5, 0.0, INK);
            draw_poly(cx, cy, 24, 9.0, 0.0, if away { GOLD } else { CREAM });
            draw_rectangle(cx - 5.0, cy - 1.5, 10.0, 3.0, INK);
        }
        if hit && self.screen == Screen::Play {
            self.game.buy(kind);
        }
        self.over(r) || away
    }

    /// What a troop is for and its numbers, in one line above the cards.
    fn troop_tip(&self, kind: Kind, card: Rect) {
        let g = &self.game;
        let (left, right) = self.shelf();
        rrect(left, 514.0, right - left, 24.0, 8.0, CREAM);
        self.text(about(kind), left + 12.0, 531.5, 16.5, rgb(0xa3261e), 0.0);
        let corner = Rect::new(card.x - 3.0, card.y - 9.0, 24.0, 24.0);
        let line = if g.phase == Phase::Break && g.benched(kind) > 0 && self.over(corner) {
            format!("Send one home: +{} gold", num(g.dismiss_price(kind)))
        } else {
            let (hp, dmg) = g.strength(kind);
            format!("Health {}, damage {} every {:.1}s", num(hp.round()), num(dmg.round()), stats(kind, 0).every)
        };
        self.text(&line, right - 12.0, 531.5, 16.5, INK, 1.0);
    }

    fn tower_card(&mut self, i: usize) {
        let (left, right) = self.shelf();
        let pitch = (right - left + 7.0) / TOWERS.len() as f32;
        let r = Rect::new(left + i as f32 * pitch, 520.0, pitch - 7.0, 182.0);
        let kind = TOWERS[i];
        let g = &self.game;
        let (known, on) = (g.tower_known(kind), g.can_tower(kind));
        let (hit, lift) = self.button(r, if self.placing == Some(Placing::Tower(kind)) { GOLD } else { rgb(0xdfe8d2) }, on);
        let (y, brown) = (r.y + lift, rgb(0x7d5a50));
        let mid = r.x + r.w / 2.0;
        self.text(tower_stats(kind, 0).name, mid, y + 23.0, 17.0, INK, 0.5);
        draw_poly(r.x + 14.0, y + 42.0, 24, 9.5, 0.0, fade(INK, if on { 1.0 } else { 0.6 }));
        self.text(TOWER_KEYS[i].1, r.x + 14.0, y + 47.0, 13.5, CREAM, 0.5);
        Fig::new(mid + 4.0, y + 101.0, 1.0, 1.0).tower(kind, 0, team(Side::Player), 0.0).draw(0.0, !on);
        for (n, line) in tower_about(kind).iter().enumerate() {
            self.text(line, mid, y + 123.0 + n as f32 * 15.0, 13.0, rgb(0x4a3430), 0.5);
        }
        if known {
            let w = self.text(&num(self.game.tower_cost(kind)), mid + 10.0, y + 168.0, 22.0, if on { INK } else { brown }, 0.5);
            coin(mid - w / 2.0 - 3.0, y + 160.0, 8.5);
        } else {
            self.text("Lightning tech", mid, y + 166.0, 13.0, brown, 0.5);
        }
        if hit && self.screen == Screen::Play {
            self.pick_tower(kind);
        }
    }

    /// One hero for each age. The line above tells more about the one under the mouse, or the one on the map.
    fn hero_cards(&mut self) {
        let (left, right) = self.shelf();
        // Two rows of cards
        let pitch = (right - left + 7.0) / 6.0;
        let mut shown = self.game.hero.as_ref().map(|p| p.hero);
        let mut sheet = None;
        for (i, h) in HEROES.into_iter().enumerate() {
            let r = Rect::new(left + (i % 6) as f32 * pitch, 545.0 + (i / 6) as f32 * 81.0, pitch - 7.0, 73.0);
            let (a, g) = (h.about(), &self.game);
            let (known, here, on) = (g.hero_known(h), g.led_by(h), g.can_hero(h));
            if self.over(r) {
                shown = Some(h);
                sheet = Some((h, r.x));
            }
            let paper = match () {
                _ if self.placing == Some(Placing::Hero(h)) => GOLD,
                _ if here => rgb(0xbfe3b0),
                _ if known => rgb(0xf6e3b8),
                _ => rgb(0xb9a48e),
            };
            let (hit, lift) = self.button(r, paper, on);
            let (y, mid) = (r.y + lift, r.x + r.w / 2.0);
            self.text(a.name, mid, y + 18.0, if a.name.len() > 13 { 13.5 } else { 15.0 }, INK, 0.5);
            let behind = matches!(h, Hero::Joan | Hero::Turing | Hero::Armstrong);
            let fig = Fig::new(r.x + if behind { 36.0 } else { 26.0 }, y + 67.0, 1.0, 0.62);
            let fig = fig.hero(h, team(Side::Player), 0.0);
            if known { fig.draw(0.0, !on && !here) } else { fig.shadow() }
            let end = r.x + r.w - 8.0;
            if here {
                self.text("Here", end, y + 49.0, 16.0, rgb(0x1c6b52), 1.0);
            } else if known {
                let w = self.text(&tag(g.hero_cost(h)), end, y + 50.0, 20.0, INK, 1.0);
                coin(end - w - 11.0, y + 43.0, 7.5);
            } else {
                let [a, b] = [["", ""], ["Bronze", "Age"], ["Middle", "Ages"], ["Civil", "War"], ["Modern", "age"], ["Space", "Age"]][h.age()];
                self.text(a, end, y + 43.0, 14.0, INK, 1.0);
                self.text(b, end, y + 59.0, 14.0, INK, 1.0);
            }
            if hit && self.screen == Screen::Play {
                self.pick_hero(h);
            }
        }
        rrect(left, 514.0, right - left, 24.0, 8.0, CREAM);
        let line = match shown {
            Some(h) => {
                let a = h.about();
                format!("{}: {}. Power: {} {}.", a.name, a.bonus.to_lowercase(), a.power, a.does)
            }
            None => format!("One hero at a time. A level every {} rounds, and at level {} a power over the whole map.", hero::LEARNS, hero::POWER_AT),
        };
        self.text(&line, left + 12.0, 531.5, 15.0, INK, 0.0);
        if let Some((h, x)) = sheet.filter(|_| self.screen == Screen::Play && self.placing.is_none()) {
            // Beside the panel between rounds, not under it
            let end = if self.game.phase == Phase::Break && !self.folded { pages::BREAK.x - 12.0 } else { right };
            self.hero_sheet(h, x.min(end - 424.0), PANEL - 166.0);
        }
    }

    fn draw_machine(&mut self) {
        let (x, top) = (704.0, 398.0);
        let busy = self.game.betting();
        let party = busy || (self.board.2 == 2 && self.board.1 < 2.5);
        rrect(x - 4.0, top - 4.0, 564.0, 318.0, 26.0, INK);
        let (frame, inside, _) = CASINOS[self.game.age()];
        let (frame, inside) = (rgb(frame), rgb(inside));
        rrect(x, top, 556.0, 310.0, 22.0, frame);
        rrect(x + 18.0, top + 18.0, 520.0, 274.0, 14.0, inside);
        bulbs(x + 9.0, top + 9.0, 538.0, 292.0, 25.0, self.clock, party);

        // Which game to play
        for (i, (p, name)) in PARLORS.iter().enumerate() {
            let r = Rect::new(x + 24.0 + i as f32 * 128.0, top + 24.0, 124.0, 34.0);
            let open = self.parlor == *p;
            let hot = !busy && !open && self.over(r);
            let c = if open { GOLD } else { mix(inside, mix(frame, WHITE, 0.12), if hot { 1.0 } else { 0.6 }) };
            rrect(r.x, r.y, r.w, r.h, 10.0, c);
            let ink = if open { INK } else { fade(CREAM, if busy { 0.45 } else { 1.0 }) };
            self.text(name, r.x + r.w / 2.0, r.y + 23.5, 20.0, ink, 0.5);
            if hot && self.click && self.screen == Screen::Play {
                self.open(*p);
            }
        }

        let y = top + 44.0;
        if self.parlor == Parlor::Slots {
            self.draw_reels(x, y);
        } else if self.parlor == Parlor::Roulette {
            self.draw_roulette(x, y);
        } else {
            self.draw_table(x, y);
        }

        // Message board
        let b = Rect::new(x + 24.0, y + 156.0, 336.0, 42.0);
        rrect(b.x, b.y, b.w, b.h, 8.0, INK);
        let c = match self.board.2 {
            2 => rgb(0xffe28a),
            1 => GOLD,
            -1 => rgb(0xff8a78),
            _ => CREAM,
        };
        let your_turn = self.game.table.as_ref().is_some_and(|t| t.stage == Stage::YourTurn);
        let split = self.game.table.as_ref().filter(|t| t.played.len() + t.waiting.len() > 0);
        let turn = split.map_or("Your move".to_string(), |t| format!("Hand {} of {}: your move", t.played.len() + 1, t.played.len() + t.waiting.len() + 1));
        let line = if your_turn { &turn } else { &self.board.0 };
        self.text(line, b.x + b.w / 2.0, b.y + 29.0, 22.0, c, 0.5);

        let live = self.screen == Screen::Play;
        let row = |from: f32, w: f32| Rect::new(x + 27.0 + from, y + 208.0, w, 32.0);
        let mut odds = Some((row(0.0, 330.0), "Odds and prizes (O)"));
        if self.parlor == Parlor::Baccarat {
            for (i, (pick, name)) in PICKS.iter().zip(["Player", "Tie", "Banker"]).enumerate() {
                let r = row([0.0, 92.0, 158.0][i], [84.0, 58.0, 88.0][i]);
                let mine = self.pick == *pick;
                let (hit, lift) = self.button(r, if mine { GOLD } else { CREAM }, !busy || mine);
                self.text(name, r.x + r.w / 2.0, r.y + 22.0 + lift, 19.0, INK, 0.5);
                if hit && live && !busy {
                    self.pick = *pick;
                }
            }
            odds = Some((row(256.0, 74.0), "Odds"));
        } else if your_turn {
            let t = self.game.table.as_ref();
            let more = num(t.map_or(0.0, |t| t.stake));
            let pair = t.is_some_and(|t| t.can_split());
            let wide = if pair { 161.0 } else { 330.0 };
            let r = row(0.0, wide);
            let (hit, lift) = self.button(r, GOLD, self.game.can_double());
            let label = if pair { format!("Double +{more} (D)") } else { format!("Double: bet {more} more (D)") };
            self.text(&label, r.x + r.w / 2.0, r.y + 22.0 + lift, if pair { 17.0 } else { 20.0 }, INK, 0.5);
            if hit && live {
                self.game.double();
                self.click = false;
            }
            if pair {
                let r = row(169.0, wide);
                let (hit, lift) = self.button(r, GOLD, self.game.can_split());
                self.text(&format!("Split +{more} (V)"), r.x + r.w / 2.0, r.y + 22.0 + lift, 17.0, INK, 0.5);
                if hit && live {
                    self.game.split();
                    self.click = false;
                }
            }
            odds = None;
        }
        if let Some((r, label)) = odds {
            let (hit, lift) = self.button(r, BRASS, true);
            self.text(label, r.x + r.w / 2.0, r.y + 22.0 + lift, 20.0, INK, 0.5);
            if hit && live {
                self.show(Screen::Odds);
            }
        }

        // Bets and the big button
        let bx = x + 376.0;
        // While a bet runs, show what is really on the table.
        let running = match (&self.game.spin, &self.game.table) {
            (Some(s), _) => Some(s.bet),
            (_, Some(t)) if busy => Some(t.bet),
            _ => None,
        };
        let purse = self.game.gold.floor().max(0.0);
        let stake = running.unwrap_or(self.game.stake());
        self.text(&format!("Bet {}", num(stake)), bx + 79.0, y + 48.0, 28.0, rgb(0xffd666), 0.5);
        self.drag_bar(Rect::new(bx + 10.0, y + 60.0, 138.0, 18.0), stake, purse, live && !busy);
        let r = Rect::new(bx, y + 86.0, 158.0, 28.0);
        let on = !busy && purse >= 1.0;
        let (hit, lift) = self.button(r, if self.game.all_in { GOLD } else { CREAM }, on);
        self.text("All in (B)", r.x + 79.0, r.y + 20.0 + lift, 19.0, INK, 0.5);
        if hit && live {
            self.game.all_in = !self.game.all_in;
            self.click = false;
        }
        if your_turn {
            for (i, (label, key)) in [("Hit", "H"), ("Stand", "S")].iter().enumerate() {
                let r = Rect::new(bx, y + 124.0 + i as f32 * 60.0, 158.0, 52.0);
                let (hit, lift) = self.button(r, [RED, team(Side::Player)][i], true);
                self.text(&format!("{label} ({key})"), r.x + 79.0, r.y + 36.0 + lift, 30.0, CREAM, 0.5);
                if hit && live {
                    if i == 0 { self.game.hit() } else { self.game.stand() };
                    self.click = false;
                }
            }
            return;
        }
        let r = Rect::new(bx, y + 124.0, 158.0, 112.0);
        let on = self.game.can_bet();
        let c = if on { CREAM } else { rgb(0xc9b3a8) };
        let (hit, lift) = self.button(r, RED, on);
        self.text(if matches!(self.parlor, Parlor::Slots | Parlor::Roulette) { "SPIN" } else { "DEAL" }, r.x + 79.0, r.y + 58.0 + lift, 50.0, c, 0.5);
        let hint = if on || busy || self.game.phase == Phase::Over { if self.touch { "" } else { "Space bar" } } else { "Not enough gold" };
        self.text(hint, r.x + 79.0, r.y + 88.0 + lift, 18.0, c, 0.5);
        if hit && live {
            self.bet();
        }
    }

    /// Drag anywhere along the bar to set the bet, from 1 gold to the whole purse. The wheel moves it by 1.
    fn drag_bar(&mut self, r: Rect, stake: f32, purse: f32, on: bool) {
        let grab = Rect::new(r.x - 14.0, r.y - 6.0, r.w + 28.0, r.h + 12.0);
        if !on || !is_mouse_button_down(MouseButton::Left) {
            self.dragging = false;
        } else if self.finger.press && self.over(grab) {
            self.dragging = true;
            self.click = false;
        }
        if self.dragging && purse >= 1.0 {
            let k = ((self.mouse.x - r.x) / r.w).clamp(0.0, 1.0);
            self.game.bet = (1.0 + k * (purse - 1.0)).round();
            self.game.all_in = k >= 1.0;
        }
        let wheel = mouse_wheel().1;
        if on && wheel != 0.0 && self.over(grab) {
            self.nudge(wheel.signum());
        }
        let k = if purse > 1.0 { ((stake - 1.0) / (purse - 1.0)).clamp(0.0, 1.0) } else { 1.0 };
        let (cy, x) = (r.y + r.h / 2.0, r.x + r.w * k);
        rrect(r.x - 7.0, cy - 7.0, r.w + 14.0, 14.0, 7.0, INK);
        rrect(r.x - 4.0, cy - 4.0, r.w + 8.0, 8.0, 4.0, rgb(0x5d2530));
        rrect(r.x - 4.0, cy - 4.0, x - r.x + 8.0, 8.0, 4.0, if on { GOLD } else { BRASS });
        // The knob is a chip.
        let rad = if self.dragging { 14.0 } else { 12.0 };
        draw_poly(x, cy, 30, rad + 2.5, 0.0, INK);
        draw_poly(x, cy, 30, rad, 0.0, if on { CREAM } else { rgb(0xb59c8c) });
        draw_poly(x, cy, 30, rad - 4.0, 0.0, if on { RED } else { rgb(0x8a5a52) });
    }

    /// The felt with both hands, for blackjack and baccarat.
    fn draw_table(&self, x: f32, y: f32) {
        let r = Rect::new(x + 24.0, y + 24.0, 336.0, 124.0);
        rrect(r.x, r.y, r.w, r.h, 10.0, BRASS);
        rrect(r.x + 4.0, r.y + 4.0, r.w - 8.0, r.h - 8.0, 7.0, rgb(0x1f6147));
        let bj = self.parlor == Parlor::Blackjack;
        let names = if bj { ["You", "Dealer"] } else { ["Player", "Banker"] };
        let t = self.game.table.as_ref();
        // After a split the player's side holds up to three hands and needs more of the table.
        let hands: Vec<&[Dealt]> = t.map_or(vec![&[][..]], |t| {
            let (before, after) = (t.played.iter(), t.waiting.iter());
            before.map(|h| &h.cards[..]).chain([&t.you[..]]).chain(after.map(|h| &h.cards[..])).collect()
        });
        let many = hands.len();
        let middle = r.x + r.w * if many > 1 { 0.68 } else { 0.5 };
        draw_rectangle(middle - 1.0, r.y + 14.0, 2.0, r.h - 28.0, rgb(0x2f7d5c));
        let own = (middle - r.x - 14.0) / many as f32;
        for i in 0..=many {
            let house = i == many;
            let (left, wide) = if house { (middle + 7.0, r.x + r.w - middle - 14.0) } else { (r.x + 7.0 + own * i as f32, own) };
            let mid = left + wide / 2.0;
            let name = names[house as usize];
            let Some(t) = t else {
                self.text(name, mid, r.y + 23.0, 19.0, CREAM, 0.5);
                rrect(mid - CARD_W / 2.0, r.y + 30.0, CARD_W, CARD_H, 7.0, rgb(0x2f7d5c));
                rrect(mid + 2.0 - CARD_W / 2.0, r.y + 32.0, CARD_W - 4.0, CARD_H - 4.0, 5.0, rgb(0x1f6147));
                continue;
            };
            let hand = if house { &t.house[..] } else { hands[i] };
            let total = match () {
                _ if house => t.house_showing(),
                _ if bj => cards::blackjack_total(hand.iter().map(|d| d.card)).0,
                _ => t.yours(),
            };
            let won = match t.finish {
                Some(Finish::Side(s)) => s as usize == house as usize * 2,
                Some(Finish::Blackjack | Finish::Win | Finish::HouseBust) => !house,
                Some(Finish::Lose | Finish::Bust) => house,
                Some(Finish::Split(_)) => !house && cards::split_pays(total, t.house_showing()) > 1.0,
                // The hand being played
                _ => many > 1 && t.stage == Stage::YourTurn && i == t.played.len(),
            };
            let label = match () {
                _ if hand.is_empty() => name.to_string(),
                _ if many > 1 && !house && total > 21 => format!("{total} bust"),
                _ if many > 1 && !house => format!("{total}"),
                _ => format!("{name} {total}"),
            };
            self.text(&label, mid, r.y + 23.0, 19.0, if won { rgb(0xffe28a) } else { CREAM }, 0.5);
            let n = hand.len() as f32;
            let step = if n > 1.0 { ((wide - 6.0 - CARD_W) / (n - 1.0)).min(CARD_W + 6.0) } else { 0.0 };
            let start = mid - (CARD_W + step * (n - 1.0).max(0.0)) / 2.0;
            for (k, d) in hand.iter().enumerate() {
                // Cards slide in from the shoe at the top right of the table.
                let q = 1.0 - ((t.clock - d.at) / 0.28).clamp(0.0, 1.0);
                let q = q * q;
                let cx = start + step * k as f32 + (r.x + r.w - CARD_W - 6.0 - start) * q;
                let cy = r.y + 30.0 - 10.0 * q;
                let up = !(house && k == 1 && t.hole);
                let ink = card(cx, cy, 1.0, d.card.suit, up);
                if up {
                    self.text(&rank(d.card), cx + 15.0, cy + 26.0, 25.0, ink, 0.5);
                }
            }
        }
    }

    fn draw_roulette(&mut self, x: f32, y: f32) {
        let busy = self.game.betting();
        let r = Rect::new(x + 24.0, y + 24.0, 336.0, 124.0);
        rrect(r.x, r.y, r.w, r.h, 10.0, BRASS);
        rrect(r.x + 4.0, r.y + 4.0, r.w - 8.0, r.h - 8.0, 7.0, rgb(0x1f6147));
        let (cx, cy) = (r.x + 64.0, r.y + 62.0);
        let mut landed = None;
        if let Some(t) = &self.game.table {
            let turn = t.clock * 0.7;
            let seat = WHEEL.iter().position(|n| *n == t.pocket).unwrap_or(0) as f32;
            let home = turn + seat * std::f32::consts::TAU / 37.0;
            // The ball runs against the wheel and eases into its pocket.
            let rest = (1.0 - t.clock / (ROLL - 0.5)).max(0.0);
            let drop = (rest * 4.0).min(1.0);
            wheel(cx, cy, 53.0, turn, Some((home - rest * rest * 38.0, 0.68 + 0.25 * drop)));
            landed = t.finish.map(|_| t.pocket);
        } else {
            wheel(cx, cy, 53.0, self.clock * 0.25, None);
        }
        if let Some(n) = landed {
            self.loud(&format!("{n}"), cx, cy + 10.0, 30.0, CREAM, 0.5);
        }
        for (i, spot) in SPOTS.iter().enumerate() {
            let b = Rect::new(r.x + 128.0 + (i % 2) as f32 * 100.0, r.y + 10.0 + (i / 2) as f32 * 36.0, 96.0, 32.0);
            let (label, c) = match spot {
                Spot::Red => ("Red".to_string(), rgb(0xc4261d)),
                Spot::Black => ("Black".to_string(), rgb(0x26161c)),
                Spot::Dozen(d) => (format!("{} to {}", d * 12 + 1, d * 12 + 12), rgb(0x2f7d5c)),
                _ => ("0".to_string(), rgb(0x1f8a56)),
            };
            let mine = self.spot == *spot;
            let hot = !busy && self.over(b);
            let won = landed.is_some_and(|n| spot.covers(n)) && (self.clock * 8.0).sin() > -0.3;
            rrect(b.x, b.y, b.w, b.h, 7.0, if mine || won { rgb(0xffd666) } else { INK });
            rrect(b.x + 3.0, b.y + 3.0, b.w - 6.0, b.h - 6.0, 5.0, if hot { mix(c, WHITE, 0.15) } else { c });
            self.text(&label, b.x + b.w / 2.0, b.y + 22.5, 18.0, CREAM, 0.5);
            if hot && self.click && self.screen == Screen::Play {
                self.spot = *spot;
            }
        }
    }

    /// Troop symbols on the reels grow with their troop.
    fn symbol_age(&self, s: Sym) -> usize {
        match s {
            Sym::Club => self.game.troop_age(Kind::Melee),
            Sym::Bow => self.game.troop_age(Kind::Ranged),
            Sym::Beast => self.game.troop_age(Kind::Heavy),
            _ => self.game.age(),
        }
    }

    fn draw_reels(&self, x: f32, y: f32) {
        for i in 0..3 {
            self.draw_reel(i, Rect::new(x + 28.0 + i as f32 * 112.0, y + 28.0, 104.0, 116.0), 122.0, 1.18);
        }
    }
    /// One reel. Its result stops in the middle; `gap` is the way from one symbol to the next.
    fn draw_reel(&self, i: usize, r: Rect, gap: f32, size: f32) {
        rrect(r.x - 4.0, r.y - 4.0, r.w + 8.0, r.h + 8.0, 10.0, BRASS);
        draw_rectangle(r.x, r.y, r.w, r.h, CREAM);
        self.fit.clip(Some(r));
        let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        // How many symbols this reel still has to roll before its result lands.
        let left = match &self.game.spin {
            Some(s) => {
                let rest = (s.stops[i] - s.t).max(0.0);
                // Constant speed, with a soft landing over the last moments.
                if rest > 0.25 { (rest - 0.125) * 13.0 } else { rest * rest * 26.0 }
            }
            None => 0.0,
        };
        for n in 0..5 {
            let k = left.floor() as i32 + n - 2;
            let sym = if k == 0 { self.reels[i] } else { SYMS[(k + 60).wrapping_mul(7 + i as i32 * 4).wrapping_add(i as i32 * 5) as usize % 6] };
            symbol(sym, cx, cy + (left - k as f32) * gap, size, self.symbol_age(sym));
        }
        let edge = r.h / 40.0;
        for n in 0..8 {
            let a = 0.32 * (1.0 - n as f32 / 8.0);
            draw_rectangle(r.x, r.y + n as f32 * edge, r.w, edge, fade(INK, a));
            draw_rectangle(r.x, r.y + r.h - (n + 1) as f32 * edge, r.w, edge, fade(INK, a));
        }
        self.fit.clip(None);
        let won = self.game.spin.is_none() && self.board.2 > 0 && self.board.1 < 2.5;
        if won && read_reels(self.reels) != Outcome::Nothing {
            let pay = self.reels.iter().filter(|s| **s == self.reels[i]).count() > 1;
            if pay && (self.clock * 8.0).sin() > -0.3 {
                let high = r.h.min(gap + 12.0);
                draw_rectangle_lines(r.x - 2.0, cy - high / 2.0 - 2.0, r.w + 4.0, high + 4.0, 10.0, rgb(0xffe28a));
            }
        }
    }

    fn shade(&self, a: f32) {
        let f = self.fit;
        draw_rectangle(f.l, f.t, f.r - f.l, f.b - f.t, fade(rgb(0x1f0a12), a));
    }
    fn sheet(&self, w: f32, h: f32) -> (f32, f32) {
        let (x, y) = ((W - w) / 2.0, if self.phone { 12.0 } else { (self.fit.t + self.fit.b - h) / 2.0 });
        rrect(x - 5.0, y - 5.0, w + 10.0, h + 14.0, 27.0, INK);
        rrect(x, y, w, h, 22.0, rgb(0xa92a2c));
        rrect(x + 18.0, y + 18.0, w - 36.0, h - 36.0, 12.0, CREAM);
        bulbs(x + 9.0, y + 9.0, w - 18.0, h - 18.0, 25.0, self.clock, false);
        (x, y)
    }

    fn draw_odds(&mut self) {
        self.shade(0.6);
        let (x, y) = self.sheet(860.0, 650.0);
        let bet = self.game.stake().max(1.0);
        if self.parlor != Parlor::Slots {
            return self.draw_rules(x, y);
        }
        self.text(&format!("Odds for a {} gold bet", num(bet)), W / 2.0, y + 66.0, 38.0, rgb(0xa92a2c), 0.5);
        for (i, (o, p)) in slots::odds(self.game.techs.level(tech::Tech::Charm)).iter().enumerate() {
            let ly = y + 106.0 + i as f32 * 44.0;
            if i % 2 == 0 {
                draw_rectangle(x + 30.0, ly - 21.0, 800.0, 44.0, rgb(0xf3dcae));
            }
            let (s, n) = casino::pictures(*o);
            for k in 0..n {
                symbol(s, x + 64.0 + k as f32 * 44.0, ly + 1.0, 0.5, self.symbol_age(s));
            }
            let label = if *o == Outcome::Nothing { "Anything else: nothing".into() } else { prize_text(*o, self.game.prize_age(*o), bet) };
            self.text(&label, x + 204.0, ly + 9.0, 24.0, INK, 0.0);
            self.text(&format!("{p}%"), x + 812.0, ly + 9.0, 24.0, INK, 1.0);
        }
        self.text(
            &format!("On average {:.0} of every 100 gold bet comes back. Three skulls help the enemy.", slots::payback(self.game.techs.level(tech::Tech::Charm), self.game.age()) * 100.0),
            W / 2.0,
            y + 562.0,
            21.0,
            rgb(0x7d3a35),
            0.5,
        );
        self.back_button(y);
    }

    fn back_button(&mut self, y: f32) {
        let r = Rect::new(W / 2.0 - 100.0, y + 576.0, 200.0, 44.0);
        let (hit, lift) = self.button(r, RED, true);
        self.text("Back", W / 2.0, r.y + 31.0 + lift, 28.0, CREAM, 0.5);
        if hit {
            self.screen = self.behind;
        }
    }

    /// The odds sheet for the card tables.
    fn draw_rules(&mut self, x: f32, y: f32) {
        let bet = self.game.stake().max(1.0);
        let win = |pays: f32| format!("+{}", num(bet * (pays - 1.0)));
        let (head, rows, notes): (&str, Vec<(&str, String)>, [&str; 4]) = if self.parlor == Parlor::Blackjack {
            (
                "Blackjack",
                vec![
                    ("Blackjack: an ace and a ten card", win(2.5)),
                    ("Beat the dealer, or the dealer goes over 21", win(2.0)),
                    ("Same total: you get your bet back", "0".into()),
                    ("Go over 21, or the dealer is closer", format!("-{}", num(bet))),
                ],
                [
                    "Face cards count 10. Aces count 1 or 11, whichever helps.",
                    "Double: bet the same again and take exactly one more card.",
                    "Split: play a pair as two hands, with the same bet on each. Three at most.",
                    "The dealer stands on 17. Good play gets back about 99% over time.",
                ],
            )
        } else if self.parlor == Parlor::Roulette && self.gambling {
            (
                "Roulette",
                vec![
                    ("One number: 1 of 37", win(Spot::Zero.pays())),
                    ("A line between two: 2 of 37", win(Spot::Split(1, 2).pays())),
                    ("The foot of a column: 3 of 37, a corner: 4 of 37", format!("{}, {}", win(Spot::Street(0).pays()), win(Spot::Corner(1).pays()))),
                    ("A dozen or a row: 12 of 37, the halves: 18 of 37", format!("{}, {}", win(Spot::Dozen(0).pays()), win(Spot::Red.pays()))),
                ],
                [
                    "Put as many chips on the table as you like, then spin.",
                    "At the foot, on the line between two columns: 6 numbers, pays 5 to 1.",
                    "The wheel has the numbers 1 to 36 and one green 0.",
                    "Every bet gets back about 97% over time. Only the swings differ.",
                ],
            )
        } else if self.parlor == Parlor::Roulette {
            (
                "Roulette",
                vec![
                    ("Red or black: 18 of 37 pockets", win(Spot::Red.pays())),
                    ("A dozen, such as 1 to 12: 12 of 37", win(Spot::Dozen(0).pays())),
                    ("Zero: 1 of 37", win(Spot::Zero.pays())),
                    ("The ball lands anywhere else", format!("-{}", num(bet))),
                ],
                [
                    "Pick a colour, a dozen or zero, then spin.",
                    "The wheel has the numbers 1 to 36 and one green 0.",
                    "Every bet has the same edge. Only the swings differ.",
                    "All bets get back about 97% over time.",
                ],
            )
        } else {
            (
                "Baccarat",
                vec![
                    ("Bet on Player: wins 45% of hands", win(baccarat_pays(Pick::Player))),
                    ("Bet on Banker: wins 46% of hands", win(baccarat_pays(Pick::Banker))),
                    ("Bet on Tie: wins 9.5% of hands", win(baccarat_pays(Pick::Tie))),
                    ("Player or Banker bet when it ties: returned", "0".into()),
                ],
                [
                    "Closest to 9 wins. Only the last digit counts, so 17 is 7.",
                    "Tens and face cards count 0, aces count 1.",
                    "Third cards follow fixed rules, so just pick a side.",
                    "Player and Banker get back about 99% over time, Tie about 86%.",
                ],
            )
        };
        self.text(&format!("{head} for a {} gold bet", num(bet)), W / 2.0, y + 78.0, 38.0, rgb(0xa92a2c), 0.5);
        for (i, (what, gold)) in rows.iter().enumerate() {
            let ly = y + 134.0 + i as f32 * 50.0;
            if i % 2 == 0 {
                draw_rectangle(x + 30.0, ly - 25.0, 800.0, 50.0, rgb(0xf3dcae));
            }
            self.text(what, x + 60.0, ly + 9.0, 25.0, INK, 0.0);
            coin(x + 790.0, ly, 12.0);
            self.text(gold, x + 766.0, ly + 9.0, 25.0, INK, 1.0);
        }
        for (i, line) in notes.iter().enumerate() {
            self.text(line, x + 60.0, y + 372.0 + i as f32 * 44.0, 24.0, rgb(0x7d3a35), 0.0);
        }
        self.back_button(y);
    }

    fn frame(&mut self) {
        self.feel(get_frame_time().min(0.1));
        self.fit = Fit::now(!self.on_home(), self.phone);
        self.mouse = self.point(&self.fit);
        self.update(get_frame_time().min(0.1));

        if self.on_home() {
            set_camera(&self.fit.camera(Vec2::ZERO));
            return self.draw_home();
        }
        let q = self.shake * self.shake * 7.0;
        let shake = vec2((self.clock * 71.0).sin() * q, (self.clock * 93.0).cos() * q);
        set_camera(&self.fit.camera(shake));
        self.draw_battle();
        set_camera(&self.fit.camera(Vec2::ZERO));
        // Clicks on a sheet must not reach the buttons under it.
        let live = self.screen == Screen::Play && self.game.phase != Phase::Over && !self.gambling;
        let click = self.click;
        self.click = click && live;
        self.draw_sparks(false);
        self.draw_panel();
        self.within(self.hud_fit(), App::draw_hud);
        self.within(self.menu_fit(), |a| a.draw_tower_menu());
        if live {
            self.within(if self.folded { self.hud_fit() } else { self.break_fit() }, App::draw_break);
            self.map_clicks();
        }
        self.click = click && !live;
        if self.gambling {
            self.within(if self.phone { self.room_fit() } else { self.fit }, App::draw_room);
        }
        self.draw_sheet();
    }
}

/// What a tower does, in two short lines.
fn tower_about(kind: TowerKind) -> [&'static str; 2] {
    match kind {
        TowerKind::Spear => ["Quick shots.", "Hits balloons."],
        TowerKind::Boulder => ["Blasts groups", "on the ground."],
        TowerKind::Tar => ["Slows groups", "on the ground."],
        TowerKind::Storm => ["Zaps groups", "and balloons."],
        TowerKind::Forge => ["Towers near it", "hit 20% harder."],
        TowerKind::Drum => ["Troops near it", "hit 20% harder."],
        TowerKind::Mint => ["Pays gold after", "each round."],
    }
}
/// The spot on the map this far along the path.
fn place(along: f32) -> Vec2 {
    let p = map::at(along);
    vec2(p.0, p.1)
}

fn mood(o: Outcome) -> i32 {
    match o {
        Outcome::Nothing => 0,
        Outcome::ThreeSkull => -1,
        Outcome::PairCoin | Outcome::PairClub | Outcome::PairBow => 1,
        _ => 2,
    }
}

/// Big sums shortened, like 123k.
fn short(n: f32) -> String {
    match n {
        _ if n < 1e5 => format!("{n:.0}"),
        _ if n < 1e6 => format!("{:.0}k", n / 1e3),
        _ if n < 1e9 => format!("{:.2}m", n / 1e6),
        _ => format!("{:.2}b", n / 1e9),
    }
}
/// The light that a hero's power throws over the land.
fn shine(hero: Hero) -> Color {
    rgb([0xa9dcff, 0xe0b050, 0xffe28a, 0xffe9c0, 0x54d07a, 0xff9a3c, 0xd9a25c, 0xe0605a, 0xd8b0e8, 0x9fb4e8, 0xe6cf8a][hero as usize])
}
/// Wall breakers are long, so they are drawn smaller where they have to fit on a card.
fn slim(kind: Kind, age: usize) -> f32 {
    if kind == Kind::Ram { [0.76, 0.85, 0.82, 0.85, 0.85, 0.85][age] } else { 1.0 }
}
/// How tall a unit is drawn, for its health bar.
fn tall(kind: Kind) -> f32 {
    match kind {
        Kind::Melee | Kind::Ranged | Kind::Bomber | Kind::Guard => 62.0,
        Kind::Scout => 66.0,
        Kind::Healer | Kind::Ram => 60.0,
        Kind::Strong => 86.0,
        Kind::Runner => 50.0,
        Kind::Brute | Kind::Shaman => 70.0,
        Kind::Heavy => 96.0,
        Kind::Balloon => 112.0,
        Kind::Boss => 132.0,
        Kind::Wrecker => 68.0,
    }
}

/// What is written on a card.
fn rank(card: cards::Card) -> String {
    match card.rank {
        1 => "A".into(),
        11 => "J".into(),
        12 => "Q".into(),
        13 => "K".into(),
        n => format!("{n}"),
    }
}
/// Whole gold as it is, anything else with one decimal.
fn num(gold: f32) -> String {
    if (gold - gold.round()).abs() < 0.05 { short(gold.round()) } else { format!("{gold:.1}") }
}

/// A price on a small card: thousands as 25k.
fn tag(gold: f32) -> String {
    if gold >= 10_000.0 && gold % 1000.0 == 0.0 { format!("{}k", gold / 1000.0) } else { num(gold) }
}

/// More than one of a troop.
fn many(name: &str) -> String {
    match name.strip_suffix("man") {
        Some(start) => format!("{start}men"),
        None => format!("{name}s"),
    }
}

fn prize_text(o: Outcome, age: usize, bet: f32) -> String {
    let p = prize(o, age, bet);
    let gold = num(p.gold);
    let main = match o {
        Outcome::Jackpot => return format!("Jackpot: {gold} gold"),
        Outcome::Nothing => return "No luck this time".into(),
        Outcome::ThreeSkull if p.foes == 1 => return "Ambush: 1 free enemy".into(),
        Outcome::ThreeSkull => return format!("Ambush: {} free enemies", p.foes),
        Outcome::ThreeMeteor if p.hits == 1 => "Air strike, 1 hit".into(),
        Outcome::ThreeMeteor => format!("Air strike, {} hits", p.hits),
        _ => match p.troops {
            Some((kind, n)) => {
                let one = stats(kind, age).name;
                let word = if n == 1 { one.to_string() } else { many(one) };
                format!("{n} free {}", word.to_lowercase())
            }
            None => return format!("{gold} gold"),
        },
    };
    if p.gold >= 0.05 { format!("{main} +{gold} gold") } else { main }
}

#[macroquad::main(conf)]
async fn main() {
    let font = load_ttf_font_from_bytes(include_bytes!("../assets/LilitaOne-Regular.ttf")).expect("bundled font");
    // All letters are drawn into their texture before the first frame. If the texture had to grow
    // in the middle of a frame, every letter would turn into a black block.
    let all: Vec<char> = (' '..='~').chain("Öé".chars()).collect();
    LETTERS.iter().for_each(|s| font.populate_font_cache(&all, *s));
    let mut app = App {
        font,
        fit: Fit::now(false, false),
        audio: Audio::load().await,
        game: Game::new(1),
        screen: Screen::Home,
        behind: Screen::Home,
        best: save::get(save::Slot::Best).and_then(|b| b.trim().parse().ok()).unwrap_or(0),
        record: false,
        vault: save::get(save::Slot::Vault).and_then(|v| Vault::load(&v)).unwrap_or_default(),
        auto: false,
        rested: 0.0,
        popup: false,
        gambling: false,
        chips: vec![],
        before: vec![],
        pockets: vec![],
        spins: vec![],
        saved: save::get(save::Slot::Run).unwrap_or_default(),
        save_in: 0.0,
        tech_page: 0,
        sure: false,
        sparks: vec![],
        floaters: vec![],
        board: ("Good luck!".into(), 9.0, 0),
        reels: [Sym::Coin, Sym::Beast, Sym::Coin],
        parlor: Parlor::Slots,
        pick: Pick::Player,
        spot: Spot::Red,
        shelf_tab: Cards::Troops,
        full: cfg!(not(target_arch = "wasm32")),
        placing: None,
        chosen: None,
        folded: false,
        dragging: false,
        held: 0.0,
        lost: [(0.0, 0.0); 2],
        hit_ago: [9.0; 2],
        health: [BASE_HP; 2],
        shake: 0.0,
        hurt: [0.0; 2],
        era: 0.0,
        clock: 0.0,
        owed: 0.0,
        tick_at: 0.0,
        over: 0.0,
        click: false,
        mouse: Vec2::ZERO,
        touch: false,
        phone: false,
        finger: Default::default(),
        page: Screen::Home,
        scroll: 0.0,
        glide: 0.0,
        banner: (String::new(), 9.0),
    };
    if save::get(save::Slot::Vault).is_none() {
        // The first visit since rounds became shorter: the best round is counted in the new ones.
        if app.best > 0 {
            app.best = 1 + ((app.best - 1) as f32 * rounds::SPLIT).round() as u32;
            save::put(save::Slot::Best, &app.best.to_string());
        }
        save::put(save::Slot::Vault, &app.vault.save());
    }
    app.load_settings();
    loop {
        app.frame();
        next_frame().await;
    }
}
