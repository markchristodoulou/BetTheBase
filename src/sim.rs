//! The game itself: rounds, battle, gold and bets. No drawing or sound, so it can be tested headless.

pub mod cards;
pub mod gems;
pub mod hero;
pub mod map;
pub mod rounds;
pub mod slots;
pub mod stats;
pub mod tech;
pub mod units;

pub use slots::*;
pub use units::*;

use gems::{Perk, Perks};
use cards::{Rules, Stage, Table, TableEvent};
pub use hero::{Hero, HEROES};
use std::collections::VecDeque;
use stats::Fact;
use tech::{Tech, Techs};

/// How far along the path the wall of the player's base stands.
pub const LANE_L: f32 = 40.0;
/// How far along the path the wall of the enemy's base stands.
pub fn lane_r() -> f32 {
    map::length() - LANE_L
}
pub const STEP: f32 = 1.0 / 60.0;
/// Battle speed compared with the casino's clock, normally and while a bet is running.
const PACE: f32 = 0.8;
const PACE_BETTING: f32 = 0.4;
/// Whoever has nobody to fight in sight runs this much faster, so a round starts with the fight.
const RUSH: f32 = 3.2;
const SIGHT: f32 = 240.0;
/// How much faster troops walk to the enemy base once the wave is beaten, and how long they try to take it.
const CHARGE: f32 = 5.0;
const SIEGE_TIME: f32 = 40.0;
/// Battle seconds a wrecker needs for a tower, how far from the path it can reach, and the part of the price that comes back.
pub const WRECK_TIME: f32 = 6.0;
const WRECK_REACH: f32 = 100.0;
pub const SCRAP: f32 = 0.3;
/// Orders that fit in the queue.
pub const QUEUE_MAX: usize = 8;
/// Part of the price that comes back for an order taken out of the queue.
pub const CANCEL_BACK: f32 = 0.8;
/// How fast troops train between rounds, compared with the casino's clock.
const PACE_BREAK: f32 = 1.5;
/// Extra pay after a round for smashing the enemy base, and for a base without a scratch.
pub const SMASHED: f32 = 0.25;
pub const UNHURT: f32 = 0.25;
/// Troops won on the slots may push an army past its limit by this many.
const EXTRA_MAX: usize = 10;
const ENEMIES_MAX: usize = 26;
/// Won or surviving troops that can wait inside the base.
const BENCH_MAX: usize = 40;
pub const BASE_HP: f32 = 700.0;
/// Enough for a handful of troops. The first tower takes some saving.
pub const START_GOLD: f32 = 125.0;
/// Gold for a kill compared with the enemy's price in the shop.
const BOUNTY: f32 = 0.4 * rounds::INCOME;
/// How much stronger and bigger a champion is.
const GIANT: f32 = 2.5;
/// How far a heavy unit's blow reaches past its target.
const SPLASH: f32 = 56.0;
/// Where the castle's own weapons fire from.
pub const WALL: (f32, f32) = (96.0, 196.0);
/// How far a thrown bomb hurts around its target.
const BOMB: f32 = 40.0;
/// What a ram's hits on a base are multiplied by.
const RAM: f32 = 5.0;
/// Each tower you already own makes the next one this much dearer.
const TOWER_MARKUP: f32 = 0.12;
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Side {
    Player,
    Enemy,
}
impl Side {
    pub fn dir(self) -> f32 {
        if self == Side::Player { 1.0 } else { -1.0 }
    }
    pub fn idx(self) -> usize {
        self as usize
    }
    pub fn other(self) -> Side {
        if self == Side::Player { Side::Enemy } else { Side::Player }
    }
}

/// What can be bought for a single tower.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Track {
    /// Its next form, up to the age the player is in.
    Form,
    Power,
    /// What its kind is good at: speed, blast or fire.
    Skill,
    Reach,
}
pub const TRACKS: [Track; 4] = [Track::Form, Track::Power, Track::Skill, Track::Reach];
impl Track {
    /// What the first level adds to the worth of a tower, and the most levels.
    fn price(self) -> (f32, u32) {
        match self {
            Track::Form => (0.6, AGES as u32 - 1),
            Track::Power => (0.3, 60),
            Track::Skill => (0.3, 5),
            Track::Reach => (0.25, 5),
        }
    }
}

#[derive(Clone)]
pub struct Tower {
    pub kind: TowerKind,
    /// Levels of each of `TRACKS`.
    pub ups: [u32; 4],
    pub at: (f32, f32),
    pub cooldown: f32,
    /// Which way it last fired.
    pub dir: f32,
    /// Gold sunk into it, for selling.
    pub spent: f32,
    /// How far wreckers have taken it apart, from 0 to 1.
    pub wreck: f32,
}
impl Tower {
    fn new(kind: TowerKind, at: (f32, f32), spent: f32) -> Tower {
        Tower { kind, ups: [0; 4], at, cooldown: 0.5, dir: if at.0 < map::MIDDLE { 1.0 } else { -1.0 }, spent, wreck: 0.0 }
    }
    /// The age it looks like.
    pub fn form(&self) -> usize {
        self.ups[0] as usize
    }
    /// What it hits for and how far, with all its upgrades.
    pub fn stats(&self) -> TowerStats {
        let s = tower_stats(self.kind, self.form());
        let power = BETTER.powi(self.ups[1] as i32);
        let [_, _, skill, reach] = self.ups.map(|n| n as f32);
        let mut out = TowerStats {
            dmg: s.dmg * power,
            boost: s.boost * power,
            range: s.range * (1.0 + 0.08 * reach),
            ..s
        };
        match self.kind {
            TowerKind::Spear => out.every /= 1.0 + 0.1 * skill,
            TowerKind::Tar => out.burn = 0.01 * skill,
            TowerKind::Forge => out.extra = 0.03 * skill,
            TowerKind::Drum => out.extra = 0.01 * skill,
            TowerKind::Mint => out.extra = 0.1 * skill,
            _ => out.splash *= 1.0 + 0.1 * skill,
        }
        out
    }
    /// What it is worth. An upgrade costs the difference it makes, so the order of buying does not matter.
    fn worth(&self) -> f32 {
        let extra = |t: Track| {
            let n = self.ups[t as usize] as f32;
            t.price().0 * (n + 0.2 * n * (n - 1.0))
        };
        tower_stats(self.kind, self.form()).cost * (1.0 + TRACKS.into_iter().map(extra).sum::<f32>())
    }
}

/// The hero on the map.
pub struct Post {
    pub hero: Hero,
    pub at: (f32, f32),
    pub cooldown: f32,
    pub dir: f32,
    pub spent: f32,
}

pub struct Unit {
    pub id: u32,
    pub side: Side,
    pub kind: Kind,
    pub class: Option<Class>,
    pub age: usize,
    /// A champion: bigger and stronger.
    pub giant: bool,
    /// Distance along the path from the player's door.
    pub x: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub dmg: f32,
    pub speed: f32,
    /// Seconds of tar left on its feet.
    pub slow: f32,
    /// Share of its health it loses each second while slowed.
    burn: f32,
    pub cooldown: f32,
    /// Counts down from 1 after each attack, for the swing animation.
    pub swing: f32,
    /// Counts down from 1 after being hit.
    pub flash: f32,
    pub walk: f32,
    /// A wrecker busy with a tower.
    pub work: bool,
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Target {
    Unit(u32),
    Base(Side),
}

pub struct Shot {
    /// Where it left from on the map. `to_x` is a distance along the path.
    pub from: (f32, f32),
    pub to_x: f32,
    pub target: Target,
    pub t: f32,
    pub time: f32,
    pub dmg: f32,
    pub age: usize,
    /// The tower that fired it, if one did.
    pub tower: Option<TowerKind>,
    /// A melee blow: lands mid-swing and is never drawn.
    pub unseen: bool,
    /// Also hurts everything this close to the target.
    pub splash: f32,
    pub slow: f32,
    pub burn: f32,
    pub hits_air: bool,
    /// Arrows and spears, which shields stop half of.
    pub light: bool,
    /// The type of the troop that struck, for strengths and weaknesses. Towers have none.
    pub by: Option<Class>,
}

pub struct Meteor {
    pub x: f32,
    /// Whom it follows, and how far beside them it lands.
    at: Option<u32>,
    off: f32,
    pub delay: f32,
    pub dmg: f32,
}

/// What the castle defends itself with, in the order of `Game::guns`.
pub const GUNS: [(TowerKind, Tech); 3] =
    [(TowerKind::Spear, Tech::Archers), (TowerKind::Boulder, Tech::Cannon), (TowerKind::Tar, Tech::Oil)];

/// Things that happened this step, for the view to draw and play sounds for.
#[derive(Clone, Debug)]
pub enum Event {
    /// `edge` is above 1 for a hit on a type the attacker beats, below 1 for the reverse.
    Hit { x: f32, big: bool, edge: f32 },
    Death { x: f32, side: Side, big: bool },
    Gold { x: f32, amount: f32 },
    Boom { x: f32 },
    Heal { x: f32 },
    BaseHit(Side),
    Shoot,
    Built((f32, f32)),
    /// A wrecker took a tower apart. Some of its gold came back.
    Wrecked { at: (f32, f32), gold: f32 },
    /// A mint paid out.
    Paid { at: (f32, f32), gold: f32 },
    /// The wave is beaten and the troops storm the enemy base.
    Siege,
    /// A Warlord fell and left a diamond.
    Diamond { x: f32 },
    /// A hero used a power.
    Power(Hero),
    HeroLevel(u32),
    Spawn,
    SpinStart,
    /// A card landed or was turned over.
    Card,
    /// A blackjack or baccarat hand ended. The result is in `Game::table`.
    HandOver,
    ReelStop,
    Won { outcome: Outcome, bet: f32, age: usize },
    /// The insurance tech paid back a lost bet.
    Refund(f32),
    RoundStart,
    /// See `Game::report`.
    RoundEnd,
    Researched(Tech),
    /// A new castle, a better casino, and new forms to learn.
    NewAge(usize),
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Phase {
    /// Between rounds. The battle stands still, the casino and shops stay open.
    Break,
    Battle,
    Over,
}

/// How the last round went.
#[derive(Clone, Copy, Default, Debug)]
pub struct Report {
    pub round: u32,
    pub points: u32,
    pub gems: u32,
    pub gold: f32,
    /// You smashed the enemy base instead of waiting for the wave.
    pub smashed: bool,
    /// Your base took no damage.
    pub flawless: bool,
}

/// A troop that is paid for and waits to be trained.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Order {
    pub kind: Kind,
    pub paid: f32,
}

pub struct Base {
    pub hp: f32,
    pub max_hp: f32,
    /// Free troops waiting to walk out, and whether each is a champion.
    pub bench: VecDeque<(Kind, bool)>,
    next: f32,
}
impl Base {
    fn new(hp: f32) -> Base {
        Base { hp, max_hp: hp, bench: VecDeque::new(), next: 0.0 }
    }
}

#[derive(Default, Clone)]
pub struct Tally {
    pub bets: u32,
    pub wagered: f32,
    pub gold_won: f32,
    pub units_won: u32,
    pub kills: u32,
}

pub struct Game {
    pub round: u32,
    pub phase: Phase,
    pub gold: f32,
    /// Tech points to spend.
    pub points: u32,
    /// What the diamonds of all runs have bought.
    pub perks: Perks,
    /// Diamonds from this round's Warlords, not put away yet. See `take_gems`.
    pub gems: u32,
    /// How many of them were bought with gold.
    pub bought: u32,
    pub techs: Techs,
    pub bases: [Base; 2],
    pub units: Vec<Unit>,
    pub towers: Vec<Tower>,
    pub hero: Option<Post>,
    /// Heroes learn from every round they stand on the map, and tell each other all about it.
    pub hero_level: u32,
    /// Battle seconds until the hero's power can be used.
    pub rest: f32,
    /// A power at work, and how long it still lasts.
    pub spell: Option<(Hero, f32)>,
    /// Seconds until each weapon of both castles is ready again.
    pub guns: [[f32; 3]; 2],
    /// The wave is beaten and the troops storm the enemy base: seconds until they give up.
    pub siege: Option<f32>,
    pub shots: Vec<Shot>,
    pub meteors: Vec<Meteor>,
    pub queue: VecDeque<Order>,
    pub train_t: f32,
    /// Enemies of this round that have not marched yet.
    pub wave: VecDeque<Kind>,
    wave_size: usize,
    wave_next: f32,
    pub report: Option<Report>,
    /// What came back when an older save was loaded: gold for towers in the way, points for tower techs.
    pub refund: (f32, u32),
    /// The save came from the time of fewer, longer rounds.
    pub moved: bool,
    pub spin: Option<Spin>,
    /// The last card hand. It stays here after it ends so it can be shown.
    pub table: Option<Table>,
    /// The player's fast forward: 1, 2 or 3.
    pub speed: f32,
    /// How fast the battle runs right now.
    pub pace: f32,
    /// Battle time that passes this step.
    dt: f32,
    /// How much to bet next. Never more than the purse: see `stake`.
    pub bet: f32,
    /// Bet the whole purse, however big it is when the bet is placed.
    pub all_in: bool,
    /// The insurance tech has not paid out yet this round.
    insured: bool,
    pub tally: Tally,
    /// What the player did since the last round ended.
    pub notes: stats::Notes,
    pub events: Vec<Event>,
    /// Seconds of battle this round.
    pub time: f32,
    unhurt: bool,
    next_id: u32,
    seed: u64,
    rng: u64,
}

impl Game {
    pub fn new(seed: u64) -> Game {
        let mut g = Game {
            round: 1,
            phase: Phase::Break,
            gold: START_GOLD,
            points: 1,
            perks: Perks::default(),
            gems: 0,
            bought: 0,
            techs: Techs::default(),
            bases: [Base::new(BASE_HP), Base::new(rounds::gate(1))],
            units: vec![],
            towers: vec![],
            hero: None,
            hero_level: 1,
            rest: 0.0,
            spell: None,
            guns: [[0.0; 3]; 2],
            siege: None,
            shots: vec![],
            meteors: vec![],
            queue: VecDeque::new(),
            train_t: 0.0,
            wave: VecDeque::new(),
            wave_size: 0,
            wave_next: 0.0,
            report: None,
            refund: (0.0, 0),
            moved: false,
            spin: None,
            table: None,
            speed: 1.0,
            pace: PACE,
            dt: 0.0,
            bet: 20.0,
            all_in: false,
            insured: true,
            tally: Tally::default(),
            notes: Default::default(),
            events: vec![],
            time: 0.0,
            unhurt: true,
            next_id: 1,
            seed,
            rng: mix(seed),
        };
        g.scout();
        g
    }

    /// A new run with everything the diamonds have bought.
    pub fn with(seed: u64, perks: &Perks) -> Game {
        let mut g = Game::new(seed);
        g.gold += perks.n(Perk::Purse) * gems::PURSE;
        g.points += perks.level(Perk::Learning);
        g.hero_level += perks.level(Perk::Fame);
        g.set_perks(perks);
        g
    }
    /// For a run that goes on. What only counts at the start of a run waits for the next one.
    pub fn set_perks(&mut self, perks: &Perks) {
        self.perks = perks.clone();
        self.fit_castle();
    }
    /// Hands over the diamonds won since the last time.
    pub fn take_gems(&mut self) -> u32 {
        std::mem::take(&mut self.gems)
    }
    /// The castle grew: the new health is added to what it has.
    fn fit_castle(&mut self) {
        let hp = self.castle_hp();
        let b = &mut self.bases[0];
        b.hp += hp - b.max_hp;
        b.max_hp = hp;
    }

    /// xorshift64*, returning 0..1.
    pub fn rand(&mut self) -> f32 {
        next(&mut self.rng)
    }

    /// Which form this troop of the player's has reached.
    pub fn troop_age(&self, kind: Kind) -> usize {
        self.techs.level(tech::troop(kind)[0]) as usize
    }
    /// The age the player is in. The castle, the casino and the land follow it, and no troop or tower can get ahead of it.
    pub fn age(&self) -> usize {
        self.techs.age()
    }
    /// Points spent so far and the points that open the next age, or None in the last one.
    pub fn progress(&self) -> Option<(u32, u32)> {
        AGE_POINTS.get(self.age() + 1).map(|need| (self.techs.spent().min(*need), *need))
    }
    /// Health of the player's castle: every age builds a stronger one.
    fn castle_hp(&self) -> f32 {
        BASE_HP * (1.0 + 0.25 * self.tech(Tech::Walls) + 0.2 * self.age() as f32) * self.perks.times(Perk::Stones)
    }
    /// The price of a troop in its present form.
    pub fn price(&self, kind: Kind) -> f32 {
        stats(kind, self.troop_age(kind)).cost
    }
    /// The form a slot result is paid in.
    pub fn prize_age(&self, o: Outcome) -> usize {
        slots::prize(o, 0, 20.0).troops.map_or(self.age(), |t| self.troop_age(t.0))
    }
    fn tech(&self, t: Tech) -> f32 {
        self.techs.n(t)
    }

    // ---- Rounds ----

    /// Draws up this round's wave. The same game always meets the same waves.
    fn scout(&mut self) {
        let mut rng = mix(self.seed ^ (self.round as u64 * 7919));
        self.wave = rounds::wave(self.round, || next(&mut rng)).into();
        self.wave_size = self.wave.len();
        self.bases[1].max_hp = rounds::gate(self.round);
        self.bases[1].hp = self.bases[1].max_hp;
    }

    pub fn start_round(&mut self) -> bool {
        if self.phase != Phase::Break {
            return false;
        }
        self.phase = Phase::Battle;
        self.time = 0.0;
        self.rest = hero::WARM_UP;
        self.spell = None;
        self.siege = None;
        self.wave_next = 1.0;
        self.unhurt = true;
        self.insured = true;
        self.events.push(Event::RoundStart);
        true
    }

    fn end_round(&mut self, smashed: bool) {
        let r = self.round;
        let points = rounds::points(r);
        // Smashing the base also pays part of the bounty on everyone who never marched.
        let left: f32 = self.wave.iter().map(|k| self.bounty(*k)).sum();
        let bonus = 1.0 + if smashed { SMASHED } else { 0.0 } + if self.unhurt { UNHURT } else { 0.0 };
        let mut gold = (self.round_pay() * bonus + if smashed { left * 0.6 } else { 0.0 }).round();
        for i in 0..self.towers.len() {
            let pays = self.mint_pay(i);
            if pays > 0.0 {
                gold += pays;
                self.events.push(Event::Paid { at: self.towers[i].at, gold: pays });
            }
            self.towers[i].wreck = 0.0;
        }
        self.gold += gold;
        self.points += points;
        self.report = Some(Report { round: r, points, gems: self.gems, gold, smashed, flawless: self.unhurt });
        self.spell = None;
        self.siege = None;
        // Every few rounds. Whoever starts late catches up.
        if self.hero.is_some() && (r % hero::LEARNS == 0 || self.hero_level + 1 < r / hero::LEARNS) {
            self.hero_level += 1;
            self.events.push(Event::HeroLevel(self.hero_level));
        }
        // Survivors go home and march again next round.
        let mut home: Vec<(Kind, bool)> =
            self.units.iter().filter(|u| u.side == Side::Player).map(|u| (u.kind, u.giant)).collect();
        home.extend(self.bases[0].bench.drain(..));
        home.truncate(BENCH_MAX);
        self.bases[0].bench = home.into();
        self.bases[1].bench.clear();
        self.units.clear();
        self.shots.clear();
        self.meteors.clear();
        let b = &mut self.bases[0];
        b.hp = (b.hp + b.max_hp * (0.03 + 0.03 * self.techs.n(Tech::Repairs))).min(b.max_hp);
        self.round += 1;
        self.scout();
        self.phase = Phase::Break;
        self.events.push(Event::RoundEnd);
    }

    /// What tower `i` pays after this round, if it is a mint.
    pub fn mint_pay(&self, i: usize) -> f32 {
        let t = &self.towers[i];
        if t.kind != TowerKind::Mint { 0.0 } else { (t.stats().boost * rounds::INCOME * rounds::wealth(self.round)).round() }
    }
    /// Calls the troops home from the enemy base, so whoever is left lives to fight the next round.
    pub fn pull_back(&mut self) -> bool {
        let ok = self.phase == Phase::Battle && self.siege.is_some() && self.enemies_left() == 0;
        if ok {
            self.end_round(false);
        }
        ok
    }
    /// The strongest tower of this kind that has `at` in its reach. Several do not add up.
    fn helper(&self, kind: TowerKind, at: (f32, f32)) -> Option<TowerStats> {
        let near = self.towers.iter().filter(|t| t.kind == kind).map(|t| (t.at, t.stats())).filter(|(p, s)| map::dist(*p, at) < s.range);
        near.map(|t| t.1).max_by(|a, b| (a.boost + a.extra).total_cmp(&(b.boost + b.extra)))
    }

    /// Enemies of this round still to beat.
    pub fn enemies_left(&self) -> usize {
        self.wave.len() + self.bases[1].bench.len() + self.count(Side::Enemy)
    }

    // ---- The tech tree ----

    pub fn can_research(&self, t: Tech) -> bool {
        self.phase != Phase::Over && !self.techs.maxed(t) && self.techs.missing(t).is_none() && self.techs.too_early(t).is_none() && self.points >= self.techs.cost(t)
    }
    pub fn research(&mut self, t: Tech) -> bool {
        if !self.can_research(t) {
            return false;
        }
        let before = self.age();
        self.points -= self.techs.cost(t);
        self.techs.0[t as usize] += 1;
        self.notes.add(&format!("tech_{t:?}"), 1.0);
        self.fit_castle();
        self.events.push(Event::Researched(t));
        if self.age() > before {
            self.events.push(Event::NewAge(self.age()));
        }
        true
    }

    /// Gold for one more tech point. Dearer every time, so gold always has somewhere to go.
    pub fn point_price(&self) -> f32 {
        (15.0 * 1.2f32.powi(self.bought.min(400) as i32)).round() * 10.0
    }
    pub fn can_buy_point(&self) -> bool {
        self.phase != Phase::Over && self.gold >= self.point_price()
    }
    pub fn buy_point(&mut self) -> bool {
        let ok = self.can_buy_point();
        if ok {
            self.gold -= self.point_price();
            self.bought += 1;
            self.notes.add("bought_point", 1.0);
            self.points += 1;
        }
        ok
    }

    // ---- What the player can buy ----

    pub fn count(&self, side: Side) -> usize {
        self.units.iter().filter(|u| u.side == side).count()
    }
    pub fn army_max(&self) -> usize {
        16 + 2 * self.techs.level(Tech::Barracks) as usize + if self.led_by(Hero::Lincoln) { 4 } else { 0 }
    }
    /// Places taken by everyone you have: on the path, in training and waiting in the base.
    pub fn army(&self) -> usize {
        let out = self.units.iter().filter(|u| u.side == Side::Player).map(|u| u.kind);
        let waiting = self.bases[0].bench.iter().map(|b| b.0);
        out.chain(self.queue.iter().map(|o| o.kind)).chain(waiting).map(places).sum()
    }
    /// Whether this troop has joined yet. A new one comes in each of the first rounds.
    pub fn joined(&self, kind: Kind) -> bool {
        self.round >= rounds::joins(kind)
    }
    pub fn can_buy(&self, kind: Kind) -> bool {
        self.phase != Phase::Over
            && self.joined(kind)
            && self.army() + places(kind) <= self.army_max()
            && self.queue.len() < QUEUE_MAX
            && self.gold >= self.price(kind)
    }
    pub fn buy(&mut self, kind: Kind) -> bool {
        if !self.can_buy(kind) {
            return false;
        }
        let paid = self.price(kind);
        self.gold -= paid;
        self.queue.push_back(Order { kind, paid });
        self.notes.add(&format!("troop_{kind:?}"), 1.0);
        true
    }
    /// Gold for taking an order out of the queue.
    pub fn cancel_price(&self, i: usize) -> f32 {
        self.queue.get(i).map_or(0.0, |o| (o.paid * CANCEL_BACK).floor())
    }
    /// Takes an order out of the queue. The next one starts from the beginning.
    pub fn cancel(&mut self, i: usize) -> bool {
        if self.phase == Phase::Over || i >= self.queue.len() {
            return false;
        }
        self.gold += self.cancel_price(i);
        self.queue.remove(i);
        if i == 0 {
            self.train_t = 0.0;
        }
        true
    }
    /// How far the first order is, from 0 to 1.
    pub fn trained(&self) -> f32 {
        self.queue.front().map_or(0.0, |o| (self.train_t / self.train_time(o.kind)).min(1.0))
    }
    /// Health and damage of a troop with every tech applied.
    pub fn strength(&self, kind: Kind) -> (f32, f32) {
        let s = stats(kind, self.troop_age(kind));
        let [_, hit, hide] = tech::troop(kind);
        {
            let old = self.perks.times(Perk::Veterans);
            let old_king = if self.led_by(Hero::Gilgamesh) { 1.2 } else { 1.0 };
            (s.hp * (1.0 + 0.2 * self.tech(hide)) * old * old_king, s.dmg * (1.0 + 0.2 * self.tech(hit)) * old)
        }
    }
    /// How many of a kind wait inside the base.
    pub fn benched(&self, kind: Kind) -> usize {
        self.bases[0].bench.iter().filter(|b| b.0 == kind).count()
    }
    /// Gold for sending a waiting troop away. Low, so swapping troops costs something.
    pub fn dismiss_price(&self, kind: Kind) -> f32 {
        (self.price(kind) * 0.3).floor()
    }
    /// Between rounds, makes room for other types. Champions go last.
    pub fn dismiss(&mut self, kind: Kind) -> bool {
        let bench = &self.bases[0].bench;
        let found = bench.iter().position(|b| *b == (kind, false)).or_else(|| bench.iter().position(|b| b.0 == kind));
        let Some(i) = found.filter(|_| self.phase == Phase::Break) else { return false };
        self.bases[0].bench.remove(i);
        self.gold += self.dismiss_price(kind);
        true
    }
    fn lucky_giant(&mut self, extra: f32) -> bool {
        let chance = 0.08 * self.tech(Tech::Champions) + extra;
        self.rand() < chance
    }
    pub fn train_time(&self, kind: Kind) -> f32 {
        stats(kind, 0).train * 0.85f32.powf(self.tech(Tech::Drills)) / self.perks.times(Perk::School)
    }

    pub fn tower_known(&self, kind: TowerKind) -> bool {
        kind != TowerKind::Storm || self.techs.level(Tech::Storm) > 0
    }
    /// Price of a new tower, in its first form.
    pub fn tower_cost(&self, kind: TowerKind) -> f32 {
        self.masons(tower_stats(kind, 0).cost * (1.0 + TOWER_MARKUP * self.towers.len() as f32))
    }
    fn masons(&self, price: f32) -> f32 {
        let plans = if self.led_by(Hero::Leonardo) { 0.85 } else { 1.0 };
        (price * plans * (1.0 - 0.08 * self.tech(Tech::Masons)) / 5.0).round().max(1.0) * 5.0
    }
    pub fn can_tower(&self, kind: TowerKind) -> bool {
        self.phase != Phase::Over && self.tower_known(kind) && self.gold >= self.tower_cost(kind)
    }
    pub fn free_spot(&self, at: (f32, f32)) -> bool {
        let clear = |p: (f32, f32)| map::dist(p, at) > 32.0;
        map::buildable(at) && self.towers.iter().all(|t| clear(t.at)) && self.hero.iter().all(|h| clear(h.at))
    }
    pub fn build(&mut self, kind: TowerKind, at: (f32, f32)) -> bool {
        if !self.can_tower(kind) || !self.free_spot(at) {
            return false;
        }
        let spent = self.tower_cost(kind);
        self.gold -= spent;
        self.towers.push(Tower::new(kind, at, spent));
        self.notes.add(&format!("tower_{kind:?}"), 1.0);
        self.events.push(Event::Built(at));
        true
    }
    // ---- The hero ----

    pub fn led_by(&self, hero: Hero) -> bool {
        self.hero.as_ref().is_some_and(|p| p.hero == hero)
    }
    pub fn hero_known(&self, hero: Hero) -> bool {
        hero.age() <= self.age()
    }
    /// Free for the hero who is already here and only moves.
    pub fn hero_cost(&self, hero: Hero) -> f32 {
        if self.led_by(hero) { 0.0 } else { hero.about().cost }
    }
    pub fn can_hero(&self, hero: Hero) -> bool {
        self.phase != Phase::Over && self.hero_known(hero) && self.gold >= self.hero_cost(hero)
    }
    /// Places a hero or moves the one who is here. Another one goes home and gives back part of the price.
    pub fn place_hero(&mut self, hero: Hero, at: (f32, f32)) -> bool {
        if !self.hero_fits(hero, at) {
            return false;
        }
        let old = self.hero.take();
        let same = old.as_ref().is_some_and(|p| p.hero == hero);
        let spent = if same { old.as_ref().map_or(0.0, |p| p.spent) } else { hero.about().cost };
        if !same {
            self.gold += old.map_or(0.0, |p| (p.spent * 0.6).round()) - spent;
            self.rest = self.rest.max(hero::WARM_UP);
            self.notes.add(&format!("hero_{hero:?}"), 1.0);
        }
        self.hero = Some(Post { hero, at, cooldown: 0.5, dir: if at.0 < map::MIDDLE { 1.0 } else { -1.0 }, spent });
        self.events.push(Event::Built(at));
        true
    }
    /// Whether a hero can stand here. Whoever is on the map now makes way.
    pub fn hero_fits(&self, hero: Hero, at: (f32, f32)) -> bool {
        let clear = self.towers.iter().all(|t| map::dist(t.at, at) > 32.0);
        clear && map::buildable(at) && self.can_hero(hero)
    }
    pub fn power_ready(&self) -> bool {
        self.hero.is_some() && self.phase == Phase::Battle && self.hero_level >= hero::POWER_AT && self.rest <= 0.0
    }
    /// The hero's power, over the whole map at once.
    pub fn use_power(&mut self) -> bool {
        let Some(hero) = self.hero.as_ref().map(|p| p.hero).filter(|_| self.power_ready()) else { return false };
        self.rest = hero::REST;
        self.notes.add(&format!("power_{hero:?}"), 1.0);
        let force = hero::strength(self.hero_level);
        self.spell = Some((hero, hero.lasts(self.hero_level)));
        let hurt = |units: &mut Vec<Unit>, dmg: f32, slow: f32| {
            for u in units.iter_mut().filter(|u| u.side == Side::Enemy) {
                let boss = if u.kind == Kind::Boss { 0.5 } else { 1.0 };
                u.hp -= dmg;
                u.flash = 1.0;
                u.slow = u.slow.max(slow * boss);
            }
        };
        match hero {
            Hero::Ramesses => hurt(&mut self.units, hero::STORM * force, hero.lasts(self.hero_level)),
            Hero::Armstrong => hurt(&mut self.units, hero::ROCKET * force, 0.0),
            Hero::Joan => {
                self.units.iter_mut().filter(|u| u.side == Side::Player).for_each(|u| u.hp = u.max_hp);
                let base = &mut self.bases[0];
                base.hp = (base.hp + base.max_hp * hero::MEND).min(base.max_hp);
            }
            Hero::Lincoln => {
                for _ in 0..hero::volunteers(self.hero_level) {
                    self.bases[0].bench.push_back((Kind::Melee, false));
                }
            }
            Hero::Gilgamesh => {
                let base = &mut self.bases[0];
                base.hp = (base.hp + base.max_hp * hero::REPAIR).min(base.max_hp);
            }
            Hero::Napoleon => self.bombard(hero::cannonballs(self.hero_level), hero::CANNON * force),
            Hero::Otzi | Hero::Turing | Hero::Leonidas | Hero::Leonardo | Hero::Roosevelt => {}
        }
        self.events.push(Event::Power(hero));
        true
    }
    fn hero_step(&mut self) {
        self.rest = (self.rest - self.dt).max(0.0);
        if let Some((_, left)) = &mut self.spell {
            *left -= self.dt;
            if *left <= 0.0 {
                self.spell = None;
            }
        }
        let s = hero::stats(self.hero_level);
        let Some(p) = &mut self.hero else { return };
        p.cooldown -= self.dt;
        if p.cooldown > 0.0 {
            return;
        }
        let near = |u: &&Unit| u.side == Side::Enemy && map::dist(map::at(u.x), p.at) < s.range;
        let Some(u) = self.units.iter().filter(near).min_by(|a, b| a.x.total_cmp(&b.x)) else { return };
        p.cooldown = s.every;
        p.dir = if map::at(u.x).0 < p.at.0 { -1.0 } else { 1.0 };
        self.shots.push(Shot {
            from: (p.at.0, p.at.1 - 26.0),
            to_x: u.x,
            target: Target::Unit(u.id),
            t: 0.0,
            time: 0.2,
            dmg: s.dmg,
            age: p.hero.age(),
            tower: Some(TowerKind::Spear),
            unseen: false,
            splash: 0.0,
            slow: 0.0,
            burn: 0.0,
            hits_air: true,
            light: false,
            by: None,
        });
        self.events.push(Event::Shoot);
    }

    /// Whether tower `i` has all there is of `track`.
    pub fn track_full(&self, i: usize, track: Track) -> bool {
        self.towers[i].ups[track as usize] >= track.price().1
    }
    /// Price of the next level of `track` for tower `i`, or None when it is not to be had.
    pub fn upgrade_cost(&self, i: usize, track: Track) -> Option<f32> {
        let now = self.towers.get(i)?;
        if self.track_full(i, track) || (track == Track::Form && now.form() >= self.age()) {
            return None;
        }
        let mut then = now.clone();
        then.ups[track as usize] += 1;
        Some(self.masons(then.worth() - now.worth()))
    }
    pub fn upgrade(&mut self, i: usize, track: Track) -> bool {
        let Some(cost) = self.upgrade_cost(i, track).filter(|c| self.phase != Phase::Over && self.gold >= *c) else {
            return false;
        };
        self.gold -= cost;
        let t = &mut self.towers[i];
        t.ups[track as usize] += 1;
        t.spent += cost;
        self.notes.add(&format!("upgrade_{track:?}"), 1.0);
        let at = t.at;
        self.events.push(Event::Built(at));
        true
    }
    pub fn sell_price(&self, i: usize) -> f32 {
        self.towers.get(i).map_or(0.0, |t| (t.spent * 0.6).round())
    }
    pub fn sell(&mut self, i: usize) -> bool {
        let ok = self.phase != Phase::Over && i < self.towers.len();
        if ok {
            self.gold += self.sell_price(i);
            self.notes.add(&format!("sold_{:?}", self.towers[i].kind), 1.0);
            self.towers.remove(i);
        }
        ok
    }

    // ---- The casino ----

    /// Whether a bet is running. Only one can run at a time.
    pub fn betting(&self) -> bool {
        self.spin.is_some() || self.table.as_ref().is_some_and(|t| t.stage != Stage::Done)
    }
    /// Whether the chosen bet can be placed now, on any game.
    pub fn can_bet(&self) -> bool {
        self.phase != Phase::Over && !self.betting() && self.stake() >= 1.0
    }
    /// The bet that would be placed right now, in whole gold.
    pub fn stake(&self) -> f32 {
        let purse = self.gold.floor().max(0.0);
        if self.all_in { purse } else { self.bet.clamp(1.0, purse.max(1.0)).min(purse) }
    }
    /// Takes the stake out of the purse. All in only lasts for one bet.
    fn place_bet(&mut self) -> f32 {
        let bet = self.stake();
        self.all_in = false;
        self.gold -= bet;
        self.tally.bets += 1;
        self.tally.wagered += bet;
        bet
    }
    fn note_bet(&mut self, game: &str, bet: f32) {
        self.notes.add(&format!("bets_{game}"), 1.0);
        self.notes.add(&format!("wagered_{game}"), bet);
    }
    /// The most the insurance tech pays back this round.
    pub fn insurance(&self) -> f32 {
        (15.0 * self.tech(Tech::Insurance) * rounds::wealth(self.round)).round()
    }
    fn lost(&mut self, bet: f32) {
        let back = self.insurance().min(bet);
        if self.insured && back > 0.0 {
            self.insured = false;
            self.gold += back;
            self.events.push(Event::Refund(back));
        }
    }

    pub fn start_spin(&mut self) -> bool {
        if !self.can_bet() {
            return false;
        }
        let bet = self.place_bet();
        self.note_bet("slots", bet);
        let charm = self.techs.level(Tech::Charm);
        let rng = &mut self.rng;
        let mut rand = || next(rng);
        let outcome = slots::roll(charm, &mut rand);
        let reels = slots::reels_for(outcome, &mut rand);
        // Two matching reels make the last one hang a little longer.
        let last = if reels[0] == reels[1] { 3.6 } else { 2.7 };
        self.spin = Some(Spin { t: 0.0, stops: [1.1, 1.9, last], reels, outcome, bet, age: self.prize_age(outcome) });
        self.events.push(Event::SpinStart);
        true
    }
    pub fn start_hand(&mut self, rules: Rules) -> bool {
        if !self.can_bet() {
            return false;
        }
        let bet = self.place_bet();
        self.note_bet(rules.name(), bet);
        self.table = Some(Table::new(rules, bet, || self.rand()));
        true
    }
    /// Roulette with chips on several places at once.
    pub fn start_wheel(&mut self, chips: &[(cards::Spot, f32)]) -> bool {
        let total: f32 = chips.iter().map(|c| c.1).sum();
        if self.phase == Phase::Over || self.betting() || total < 1.0 || total > self.gold || chips.iter().any(|c| c.1 < 1.0) {
            return false;
        }
        self.gold -= total;
        self.all_in = false;
        self.tally.bets += 1;
        self.tally.wagered += total;
        self.note_bet("roulette", total);
        self.table = Table::wheel(chips, || next(&mut self.rng));
        true
    }
    pub fn hit(&mut self) -> bool {
        self.play_card(Table::hit)
    }
    pub fn stand(&mut self) -> bool {
        self.phase != Phase::Over && self.table.as_mut().is_some_and(Table::stand)
    }
    pub fn can_double(&self) -> bool {
        self.phase != Phase::Over && self.table.as_ref().is_some_and(|t| t.can_double() && self.gold >= t.stake)
    }
    pub fn can_split(&self) -> bool {
        self.phase != Phase::Over && self.table.as_ref().is_some_and(|t| t.can_split() && self.gold >= t.stake)
    }
    pub fn double(&mut self) -> bool {
        self.can_double() && self.stake_more(Table::double)
    }
    pub fn split(&mut self) -> bool {
        self.can_split() && self.stake_more(Table::split)
    }
    /// A move that puts the stake of the hand down once more.
    fn stake_more(&mut self, act: fn(&mut Table) -> bool) -> bool {
        let extra = self.table.as_ref().map_or(0.0, |t| t.stake);
        self.gold -= extra;
        self.tally.wagered += extra;
        self.notes.add("wagered_blackjack", extra);
        self.play_card(act)
    }
    fn play_card(&mut self, act: fn(&mut Table) -> bool) -> bool {
        let ok = self.phase != Phase::Over && self.table.as_mut().is_some_and(act);
        if ok {
            self.events.push(Event::Card);
        }
        ok
    }

    fn pay(&mut self, outcome: Outcome, bet: f32, age: usize) {
        let prize = prize(outcome, age, bet);
        self.gold += prize.gold;
        self.tally.gold_won += prize.gold;
        self.notes.add("won_slots", prize.gold);
        if let Some((kind, count)) = prize.troops {
            self.tally.units_won += count as u32;
            for _ in 0..count {
                let giant = self.lucky_giant(0.2 * self.tech(Tech::HighRollers));
                if self.bases[0].bench.len() < BENCH_MAX {
                    self.bases[0].bench.push_back((kind, giant));
                }
            }
        }
        self.bases[1].bench.extend(std::iter::repeat_n((Kind::Melee, false), prize.foes));
        // A strike won between rounds waits for the next one.
        self.bombard(prize.hits, prize.hit_dmg);
        if outcome == Outcome::Nothing {
            self.lost(bet);
        }
        self.events.push(Event::Won { outcome, bet, age });
    }

    /// Lets things fall on random enemies, and now and then on their base.
    fn bombard(&mut self, hits: usize, dmg: f32) {
        let mut xs: Vec<(Option<u32>, f32)> = self.units.iter().filter(|u| u.side == Side::Enemy).map(|u| (Some(u.id), u.x)).collect();
        xs.push((None, lane_r()));
        for i in 0..hits.min(60usize.saturating_sub(self.meteors.len())) {
            let (at, x) = xs[(self.rand() * xs.len() as f32) as usize];
            let off = (self.rand() - 0.5) * 50.0;
            self.meteors.push(Meteor { x: x + off, at, off, delay: 0.5 + i as f32 * 0.14, dmg });
        }
    }

    fn spin_step(&mut self) {
        let Some(s) = &mut self.spin else { return };
        let before = s.t;
        s.t += STEP;
        for stop in s.stops {
            if before < stop && s.t >= stop {
                self.events.push(Event::ReelStop);
            }
        }
        if s.t >= s.stops[2] + 0.15 {
            let (o, bet, age) = (s.outcome, s.bet, s.age);
            self.spin = None;
            self.pay(o, bet, age);
        }
    }
    fn table_step(&mut self) {
        let Some(t) = &mut self.table else { return };
        match t.step() {
            Some(TableEvent::Card) => self.events.push(Event::Card),
            Some(TableEvent::Settled) => {
                let (back, bet, game) = (t.back, t.bet, t.rules.name());
                self.gold += back;
                self.tally.gold_won += back;
                self.notes.add(&format!("won_{game}"), back);
                if back <= 0.0 {
                    self.lost(bet);
                }
                self.events.push(Event::HandOver);
            }
            None => {}
        }
    }

    // ---- The clock ----

    /// Only the casino moves on. For playing while everything else stands still.
    pub fn casino_step(&mut self) {
        if self.phase != Phase::Over {
            self.spin_step();
            self.table_step();
        }
    }
    pub fn step(&mut self) {
        if self.phase == Phase::Over {
            return;
        }
        // The casino runs on real time. The battle runs slower, and slower still during a bet.
        self.casino_step();
        if self.phase != Phase::Battle {
            self.dt = STEP * PACE_BREAK;
            self.train();
            return;
        }
        let want = if self.betting() { PACE_BETTING } else { PACE * self.speed };
        self.pace += (want - self.pace) * STEP * 4.0;
        self.dt = STEP * self.pace;
        self.time += self.dt;
        self.train();
        self.march();
        self.release();
        self.towers_step();
        self.hero_step();
        self.castle_step();
        self.move_units();
        self.support();
        self.fly_shots();
        self.fall_meteors();
        if self.spell.is_some_and(|s| s.0 == Hero::Leonidas) {
            self.units.iter_mut().filter(|u| u.side == Side::Player).for_each(|u| u.hp = u.hp.max(1.0));
        }
        self.bury_dead();
        if self.bases[0].hp <= 0.0 {
            self.phase = Phase::Over;
        } else if self.bases[1].hp <= 0.0 {
            self.end_round(true);
        } else if self.enemies_left() == 0 {
            // Whoever is still standing goes for their base.
            let spent = self.count(Side::Player) + self.bases[0].bench.len() == 0;
            match &mut self.siege {
                _ if spent => self.end_round(false),
                None => {
                    self.siege = Some(SIEGE_TIME);
                    self.events.push(Event::Siege);
                }
                Some(left) => {
                    *left -= self.dt;
                    if *left <= 0.0 {
                        self.end_round(false);
                    }
                }
            }
        }
    }

    /// Gold for getting through this round, without any extras.
    pub fn round_pay(&self) -> f32 {
        let more = 0.25 * self.tech(Tech::Taxes) + 0.1 * self.age() as f32 + if self.led_by(Hero::Ramesses) { 0.3 } else { 0.0 };
        (rounds::purse(self.round) * (1.0 + more) * self.perks.times(Perk::Treasury)).round()
    }

    fn train(&mut self) {
        let Some(&Order { kind, .. }) = self.queue.front() else {
            self.train_t = 0.0;
            return;
        };
        self.train_t += self.dt;
        if self.train_t >= self.train_time(kind) {
            self.train_t = 0.0;
            self.queue.pop_front();
            let giant = self.lucky_giant(0.0);
            if self.phase == Phase::Break {
                self.bases[0].bench.push_back((kind, giant));
                self.events.push(Event::Spawn);
            } else {
                self.spawn(Side::Player, kind, giant);
            }
        }
    }

    /// Sends the wave out one by one.
    fn march(&mut self) {
        self.wave_next -= self.dt;
        if self.wave_next <= 0.0 && self.count(Side::Enemy) < ENEMIES_MAX {
            if let Some(kind) = self.wave.pop_front() {
                self.wave_next = rounds::gap(self.round, self.wave_size) * (0.6 + 0.8 * self.rand());
                self.spawn(Side::Enemy, kind, false);
            }
        }
    }

    /// Lets waiting troops walk out of both bases.
    fn release(&mut self) {
        let room = [self.army_max() + EXTRA_MAX, ENEMIES_MAX];
        for side in [Side::Player, Side::Enemy] {
            let crowded = self.count(side) >= room[side.idx()];
            let b = &mut self.bases[side.idx()];
            b.next -= self.dt;
            if b.next <= 0.0 && !crowded {
                if let Some((kind, giant)) = b.bench.pop_front() {
                    b.next = 0.4;
                    self.spawn(side, kind, giant);
                }
            }
        }
    }

    pub fn spawn(&mut self, side: Side, kind: Kind, giant: bool) {
        let mine = side == Side::Player;
        let age = if mine { self.troop_age(kind) } else { rounds::look(self.round) };
        let s = enemy_stats(kind);
        let big = if giant { GIANT } else { 1.0 };
        let (hp, dmg, speed) = if mine {
            let (hp, dmg) = self.strength(kind);
            (hp, dmg, 1.0)
        } else {
            let p = rounds::power(self.round) * if kind == Kind::Boss { rounds::boss(self.round) } else { 1.0 };
            (s.hp * p, s.dmg * p, rounds::haste(self.round))
        };
        let hp = hp * big;
        self.next_id += 1;
        self.units.push(Unit {
            id: self.next_id,
            side,
            kind,
            class: rounds::class_of(kind, self.round),
            age,
            giant,
            x: if mine { LANE_L - 36.0 } else { lane_r() + 36.0 },
            hp,
            max_hp: hp,
            dmg: dmg * big,
            speed: s.speed * speed,
            slow: 0.0,
            burn: 0.0,
            cooldown: 0.0,
            swing: 0.0,
            flash: 0.0,
            walk: 0.0,
            work: false,
        });
        if mine {
            self.events.push(Event::Spawn);
        }
    }

    fn towers_step(&mut self) {
        let harder = if self.led_by(Hero::Otzi) { 1.15 } else { 1.0 };
        let faster = if self.led_by(Hero::Armstrong) { 1.2 } else { 1.0 } * if self.spell.is_some_and(|s| s.0 == Hero::Leonardo) { 2.5 } else { 1.0 };
        for i in 0..self.towers.len() {
            if helps(self.towers[i].kind) {
                continue;
            }
            let (forge, haste) = self.helper(TowerKind::Forge, self.towers[i].at).map_or((1.0, 1.0), |s| (1.0 + s.boost, 1.0 + s.extra));
            self.towers[i].cooldown -= self.dt * faster * haste;
            if self.towers[i].cooldown > 0.0 {
                continue;
            }
            let t = &self.towers[i];
            let s = t.stats();
            // Aim at whoever has walked furthest. Tar prefers someone not slowed yet.
            let target = self
                .units
                .iter()
                .filter(|u| u.side == Side::Enemy && (s.hits_air || !flies(u.kind)) && map::dist(map::at(u.x), t.at) < s.range)
                .max_by(|a, b| {
                    let rank = |u: &Unit| u.x * u.side.dir() - if s.slow > 0.0 && u.slow > 0.3 { 9999.0 } else { 0.0 };
                    rank(a).total_cmp(&rank(b))
                });
            if let Some(u) = target {
                let shot = Shot {
                    from: (t.at.0, t.at.1 - 26.0),
                    to_x: u.x,
                    target: Target::Unit(u.id),
                    t: 0.0,
                    time: match t.kind {
                        TowerKind::Spear => 0.22,
                        TowerKind::Storm => 0.12,
                        _ => 0.45,
                    },
                    dmg: s.dmg * harder * forge * self.perks.times(Perk::Builders),
                    age: t.form(),
                    tower: Some(t.kind),
                    unseen: false,
                    splash: s.splash,
                    slow: s.slow,
                    burn: s.burn,
                    hits_air: s.hits_air,
                    light: t.kind == TowerKind::Spear,
                    by: None,
                };
                let dir = if map::at(u.x).0 < t.at.0 { -1.0 } else { 1.0 };
                self.shots.push(shot);
                self.towers[i].cooldown = s.every;
                self.towers[i].dir = dir;
                self.events.push(Event::Shoot);
            }
        }
    }

    /// One of the castle's weapons with every tech applied, or None while it has not been learned.
    pub fn gun(&self, i: usize) -> Option<TowerStats> {
        let (kind, tech) = GUNS[i];
        let level = self.techs.level(tech);
        let (dmg, every, range, splash) = match kind {
            TowerKind::Spear => (12.0, 0.7 / (1.0 + 0.15 * self.tech(Tech::Volley)), 215.0, 0.0),
            TowerKind::Boulder => (34.0, 2.4, 260.0, 50.0 * (1.0 + 0.2 * self.tech(Tech::Grapeshot))),
            _ => (26.0, 2.6, 80.0, 46.0),
        };
        let power = 1.4f32.powi(level.min(60) as i32 - 1);
        (level > 0).then(|| TowerStats { dmg: dmg * power, every, range, splash, ..tower_stats(kind, 0) })
    }
    /// The same for the enemy's castle. Its weapons come one by one and hit a little harder every round.
    pub fn enemy_gun(&self, i: usize) -> Option<TowerStats> {
        let kind = GUNS[i].0;
        let (dmg, every, range, splash) = [(4.5, 0.9, 205.0, 0.0), (13.0, 2.6, 240.0, 46.0), (11.0, 2.6, 80.0, 46.0)][i];
        let there = self.round >= rounds::ARMED[i];
        there.then(|| TowerStats { dmg: dmg * rounds::siege(self.round), every, range, splash, ..tower_stats(kind, 0) })
    }
    /// Both castles shoot at whoever is closest to their gate.
    fn castle_step(&mut self) {
        for (side, i) in [Side::Player, Side::Enemy].into_iter().flat_map(|s| (0..GUNS.len()).map(move |i| (s, i))) {
            let mine = side == Side::Player;
            self.guns[side.idx()][i] -= self.dt;
            let gun = if mine { self.gun(i) } else { self.enemy_gun(i) };
            let Some(s) = gun.filter(|_| self.guns[side.idx()][i] <= 0.0) else { continue };
            // The enemy's castle mirrors the player's.
            let flip = |p: (f32, f32)| if mine { p } else { (2.0 * map::MIDDLE - p.0, p.1) };
            let gate = |u: &Unit| if mine { u.x - LANE_L } else { lane_r() - u.x };
            let kind = GUNS[i].0;
            // Oil only pours on whoever stands at the gate.
            let near = |u: &&Unit| {
                u.side != side
                    && (s.hits_air || !flies(u.kind))
                    && if kind == TowerKind::Tar { gate(u) < s.range } else { map::dist(map::at(u.x), flip(WALL)) < s.range }
            };
            let Some(u) = self.units.iter().filter(near).min_by(|a, b| gate(a).total_cmp(&gate(b))) else { continue };
            self.shots.push(Shot {
                from: flip(if kind == TowerKind::Tar { (118.0, 246.0) } else { WALL }),
                to_x: u.x,
                target: Target::Unit(u.id),
                t: 0.0,
                time: if kind == TowerKind::Spear { 0.3 } else { 0.5 },
                dmg: s.dmg,
                age: if mine { self.age() } else { rounds::look(self.round) },
                tower: Some(kind),
                unseen: false,
                splash: s.splash,
                slow: s.slow,
                burn: s.burn,
                hits_air: s.hits_air,
                light: kind == TowerKind::Spear,
                by: None,
            });
            self.guns[side.idx()][i] = s.every;
            self.events.push(Event::Shoot);
        }
    }

    fn move_units(&mut self) {
        let frenzy = 1.0 + 0.15 * self.tech(Tech::Frenzy);
        let quake = 1.0 + 0.3 * self.tech(Tech::Quake);
        let twice = 0.15 * self.tech(Tech::DoubleShot);
        let blast = 1.0 + 0.2 * self.tech(Tech::BigBombs);
        let crush = 0.1 * self.tech(Tech::Crush);
        let ram = RAM * (1.0 + 0.25 * self.tech(Tech::IronHead));
        let spell = self.spell.map(|s| s.0);
        let cheer = if self.led_by(Hero::Joan) { 1.2 } else { 1.0 } * if spell == Some(Hero::Joan) { 1.5 } else { 1.0 };
        let charge = if spell == Some(Hero::Roosevelt) { 2.0 } else { 1.0 };
        let stride = charge * if self.led_by(Hero::Roosevelt) { 1.25 } else { 1.0 };
        let (sparta, guard) = (self.led_by(Hero::Leonidas), self.led_by(Hero::Napoleon));
        // Where the drums are, and what they add
        let drums: Vec<((f32, f32), TowerStats)> = self.towers.iter().filter(|t| t.kind == TowerKind::Drum).map(|t| (t.at, t.stats())).collect();
        // Towers on the enemy's half, and which of them are being taken apart
        let prey: Vec<(usize, (f32, f32))> = self.towers.iter().enumerate().filter(|(_, t)| t.at.0 > map::MIDDLE).map(|(i, t)| (i, t.at)).collect();
        let mut hands = vec![0u32; self.towers.len()];
        let siege = self.siege.is_some();
        let drag = if self.led_by(Hero::Turing) { 0.9 } else { 1.0 };
        let mut rng = self.rng;
        let snapshot: Vec<(u32, Side, Kind, f32, f32)> =
            self.units.iter().map(|u| (u.id, u.side, u.kind, u.x, enemy_stats(u.kind).half)).collect();
        // What an enemy slows down for: everything that can shoot at it
        let mut posts: Vec<((f32, f32), f32)> = self.towers.iter().filter(|t| !helps(t.kind)).map(|t| (t.at, t.stats().range)).collect();
        posts.extend(self.hero.as_ref().map(|p| (p.at, 150.0)));
        posts.extend((0..GUNS.len()).filter_map(|i| self.gun(i)).map(|s| (WALL, s.range)));
        for u in &mut self.units {
            let s = enemy_stats(u.kind);
            let dir = u.side.dir();
            u.cooldown -= self.dt * if u.side == Side::Player { charge } else { 1.0 };
            u.work = false;
            u.swing = (u.swing - self.dt * 3.0).max(0.0);
            u.flash = (u.flash - self.dt * 6.0).max(0.0);
            u.slow = (u.slow - self.dt).max(0.0);
            let foes = u.side == Side::Enemy;
            let speed = u.speed * if u.slow > 0.0 { 0.5 } else { 1.0 } * if foes { drag } else { stride };
            // Warlords shake off half of what holds the others.
            let will = if u.kind == Kind::Boss { 0.5 } else { 0.0 };
            match spell {
                Some(Hero::Otzi) if foes => {
                    u.x += dir * speed * will * self.dt;
                    continue;
                }
                Some(Hero::Turing) if foes => {
                    u.x = (u.x - dir * speed * (1.2 - will) * self.dt).min(lane_r() + 36.0);
                    u.walk += speed * self.dt;
                    continue;
                }
                _ => {}
            }
            let shoots = shoots(u.kind);

            // Closest thing to fight: an enemy unit, or else their base.
            let wall = if u.side == Side::Player { lane_r() } else { LANE_L };
            let mut foe = ((wall - u.x) * dir - s.half, Target::Base(u.side.other()), wall);
            let mut room = f32::MAX;
            for &(id, side, kind, x, half) in &snapshot {
                // Flyers ignore everyone but the base, and only shooters can reach them.
                if flies(u.kind) || (flies(kind) && (side == u.side || !shoots)) {
                    continue;
                }
                let ahead = (x - u.x) * dir;
                let gap = ahead - half - s.half;
                if side != u.side {
                    if ahead > -half && gap < foe.0 {
                        foe = (gap, Target::Unit(id), x);
                    }
                } else if id != u.id && (ahead > 0.0 || (ahead == 0.0 && id < u.id)) {
                    // Fighters may walk past their own shooters, and everyone past a wrecker.
                    if kind != Kind::Wrecker && (shoots || !units::shoots(kind)) {
                        room = room.min(gap);
                    }
                }
            }
            if foe.0 <= s.range {
                if u.cooldown <= 0.0 {
                    let mine = u.side == Side::Player;
                    u.cooldown = s.every / if mine && u.kind == Kind::Melee { frenzy } else { 1.0 };
                    u.swing = 1.0;
                    // Only the player has bombers, strongmen and rams, and only they have skills.
                    let force = match u.kind {
                        Kind::Ranged if mine && next(&mut rng) < twice => 2.0,
                        Kind::Strong if next(&mut rng) < crush => 3.0,
                        Kind::Ram if matches!(foe.1, Target::Base(_)) => ram,
                        _ => 1.0,
                    };
                    let from = map::at(u.x);
                    let drum = drums.iter().filter(|(p, s)| mine && map::dist(*p, from) < s.range).map(|d| d.1.boost).fold(0.0, f32::max);
                    let led = match u.class {
                        Some(Class::Fighter) if sparta => 1.3,
                        Some(Class::Shooter) if guard => 1.25,
                        _ => 1.0,
                    };
                    self.shots.push(Shot {
                        from: (from.0, from.1 - 26.0),
                        to_x: foe.2,
                        target: foe.1,
                        t: 0.0,
                        time: if shoots { 0.15 + foe.0.max(0.0) / 420.0 } else { 0.12 },
                        dmg: u.dmg * force * if mine { cheer * led * (1.0 + drum) } else { 1.0 },
                        age: u.age,
                        tower: None,
                        unseen: !shoots,
                        splash: match u.kind {
                            Kind::Heavy if mine => SPLASH * quake,
                            Kind::Heavy | Kind::Boss => SPLASH,
                            Kind::Bomber => BOMB * blast,
                            _ => 0.0,
                        },
                        slow: 0.0,
                        burn: 0.0,
                        hits_air: shoots,
                        light: shoots && u.kind != Kind::Bomber,
                        by: u.class,
                    });
                    if shoots {
                        self.events.push(Event::Shoot);
                    }
                }
            } else if let Some((i, _)) = prey.iter().find(|(_, p)| u.kind == Kind::Wrecker && map::dist(*p, map::at(u.x)) < WRECK_REACH) {
                hands[*i] += 1;
                u.work = true;
                if u.swing <= 0.0 {
                    u.swing = 1.0;
                }
            } else if room > 5.0 {
                let at = map::at(u.x);
                let alone = foe.0 > SIGHT && !(foes && posts.iter().any(|(p, range)| map::dist(*p, at) < range + 20.0));
                let speed = speed * if siege && !foes { CHARGE } else if alone { RUSH } else { 1.0 };
                u.x += dir * speed * self.dt;
                u.walk += speed * self.dt;
            }
        }
        self.rng = rng;
        // Towers mend by themselves once the wreckers are gone.
        for (t, n) in self.towers.iter_mut().zip(hands) {
            t.wreck = (t.wreck + self.dt / WRECK_TIME * if n > 0 { n as f32 } else { -0.5 }).max(0.0);
        }
        while let Some(i) = self.towers.iter().position(|t| t.wreck >= 1.0) {
            let t = self.towers.remove(i);
            let gold = (t.spent * SCRAP).round();
            self.gold += gold;
            self.events.push(Event::Wrecked { at: t.at, gold });
        }
    }

    /// Shamans and healers heal, spiked walls and burning tar hurt.
    fn support(&mut self) {
        // Share of its health that someone near them gets back each second
        let herbs = 0.03 * (1.0 + 0.25 * self.tech(Tech::Herbs));
        let heals = |u: &Unit| match u.kind {
            Kind::Shaman => Some((u.x, u.side, 0.05)),
            Kind::Healer => Some((u.x, u.side, herbs)),
            _ => None,
        };
        let healers: Vec<(f32, Side, f32)> = self.units.iter().filter_map(heals).collect();
        let drums: Vec<((f32, f32), f32, f32)> =
            self.towers.iter().filter(|t| t.kind == TowerKind::Drum).map(|t| (t.at, t.stats())).map(|(p, s)| (p, s.range, s.extra)).collect();
        let spikes = 0.03 * self.tech(Tech::Thorns) * self.dt;
        let sparkle = (self.time / 0.8) as u32 != ((self.time - self.dt) / 0.8) as u32;
        for u in &mut self.units {
            if u.hp <= 0.0 {
                continue;
            }
            let near = healers.iter().filter(|h| h.1 == u.side && (h.0 - u.x).abs() < 85.0).take(3).map(|h| h.2).sum::<f32>()
                + drums.iter().filter(|d| u.side == Side::Player && map::dist(d.0, map::at(u.x)) < d.1).map(|d| d.2).fold(0.0, f32::max);
            if near > 0.0 && u.hp < u.max_hp {
                let boss = if u.kind == Kind::Boss { 0.3 } else { 1.0 };
                u.hp = (u.hp + u.max_hp * near * boss * self.dt).min(u.max_hp);
                if sparkle {
                    self.events.push(Event::Heal { x: u.x });
                }
            }
            if u.slow > 0.0 {
                u.hp -= u.max_hp * u.burn * self.dt * if u.kind == Kind::Boss { 0.2 } else { 1.0 };
            }
            if u.side == Side::Enemy && u.x < LANE_L + 60.0 {
                u.hp -= u.max_hp * spikes;
            }
        }
    }

    fn fly_shots(&mut self) {
        let mut flying = std::mem::take(&mut self.shots);
        for s in &mut flying {
            if let Target::Unit(id) = s.target {
                if let Some(u) = self.units.iter().find(|u| u.id == id) {
                    s.to_x = u.x;
                }
            }
            s.t += self.dt / s.time;
            if s.t >= 1.0 {
                self.land(s);
            }
        }
        flying.retain(|s| s.t < 1.0);
        self.shots = flying;
    }

    fn land(&mut self, s: &Shot) {
        match s.target {
            Target::Unit(id) => {
                let Some(side) = self.units.iter().find(|u| u.id == id).map(|u| u.side) else { return };
                let mut told = 1.0;
                let dodge = 0.1 * self.tech(Tech::Dodge);
                let thick = 1.0 - 0.08 * self.tech(Tech::ThickShield);
                let mut rng = self.rng;
                for u in self.units.iter_mut().filter(|u| u.side == side) {
                    let direct = u.id == id;
                    let near = (u.x - s.to_x).abs() < s.splash && (s.hits_air || !flies(u.kind));
                    if direct || near {
                        if u.kind == Kind::Scout && next(&mut rng) < dodge {
                            continue;
                        }
                        let shield = if s.light && shielded(u.kind) { 0.5 } else { 1.0 } * if u.kind == Kind::Guard { thick } else { 1.0 };
                        let edge = edge(s.by, u.class);
                        if direct {
                            told = edge;
                        }
                        u.hp -= s.dmg * shield * edge * if direct { 1.0 } else { 0.6 };
                        u.flash = 1.0;
                        u.burn = u.burn.max(s.burn);
                        // Warlords are too heavy for tar to hold as long.
                        u.slow = u.slow.max(if u.kind == Kind::Boss { s.slow * 0.4 } else { s.slow });
                    }
                }
                self.rng = rng;
                self.events.push(Event::Hit { x: s.to_x, big: s.splash > 0.0, edge: told });
            }
            // The walls of Uruk let nothing through.
            Target::Base(Side::Player) if self.spell.is_some_and(|s| s.0 == Hero::Gilgamesh) => self.events.push(Event::BaseHit(Side::Player)),
            Target::Base(side) => {
                let gate = if side == Side::Player { 1.0 - 0.08 * self.tech(Tech::IronGate) } else { 1.0 };
                self.bases[side.idx()].hp -= s.dmg * 1.4 * gate;
                self.unhurt &= side == Side::Enemy;
                self.events.push(Event::BaseHit(side));
            }
        }
    }

    fn fall_meteors(&mut self) {
        let mut booms = vec![];
        for m in &mut self.meteors {
            m.delay -= self.dt;
            if let Some(u) = self.units.iter().find(|u| m.at == Some(u.id)) {
                m.x = u.x + m.off;
            }
            if m.delay <= 0.0 {
                booms.push((m.x, m.dmg));
            }
        }
        self.meteors.retain(|m| m.delay > 0.0);
        for (x, dmg) in booms {
            for u in self.units.iter_mut().filter(|u| u.side == Side::Enemy && (u.x - x).abs() < 60.0) {
                u.hp -= dmg;
                u.flash = 1.0;
            }
            if x > lane_r() - 60.0 {
                self.bases[1].hp -= dmg * 0.6;
            }
            self.events.push(Event::Boom { x });
        }
    }

    /// Gold for killing an enemy this round.
    fn bounty(&self, kind: Kind) -> f32 {
        self.perks.times(Perk::Treasury) * base_cost(kind) * BOUNTY * rounds::wealth(self.round) * (1.0 + 0.1 * self.tech(Tech::Bounties))
    }
    fn bury_dead(&mut self) {
        for i in 0..self.units.len() {
            let u = &self.units[i];
            if u.hp > 0.0 {
                continue;
            }
            let big = u.giant || matches!(u.kind, Kind::Heavy | Kind::Strong | Kind::Ram | Kind::Boss);
            self.events.push(Event::Death { x: u.x, side: u.side, big });
            if u.side == Side::Enemy {
                let more = 1.0 + self.helper(TowerKind::Mint, map::at(u.x)).map_or(0.0, |s| s.extra);
                let (x, amount) = (u.x, (self.bounty(u.kind) * more).round().max(1.0));
                self.gold += amount;
                self.tally.kills += 1;
                self.events.push(Event::Gold { x, amount });
                if self.units[i].kind == Kind::Boss {
                    self.gems += 1;
                    self.events.push(Event::Diamond { x });
                }
            }
        }
        self.units.retain(|u| u.hp > 0.0);
    }

    // ---- Counting ----

    /// How the round went that just ended or was just lost, as JSON, with everything the player did in it.
    /// Starts counting again from zero.
    pub fn round_facts(&mut self, more: &[(&str, Fact)]) -> String {
        let report = self.report.filter(|_| self.phase != Phase::Over);
        let result = match report {
            None => "lost",
            Some(r) if r.smashed => "smashed",
            Some(_) => "won",
        };
        let mut facts = vec![
            ("round", Fact::Num(report.map_or(self.round, |r| r.round) as f32)),
            ("result", Fact::Word(result)),
            ("flawless", Fact::Yes(report.is_some_and(|r| r.flawless))),
            ("battle_seconds", Fact::Num(self.time)),
            ("castle_left", Fact::Num((self.bases[0].hp / self.bases[0].max_hp).max(0.0))),
            ("gold", Fact::Num(self.gold)),
            ("paid", Fact::Num(report.map_or(0.0, |r| r.gold))),
            ("points", Fact::Num(self.points as f32)),
            ("age", Fact::Num(self.age() as f32)),
            ("army", Fact::Num(self.army() as f32)),
            ("towers", Fact::Num(self.towers.len() as f32)),
            ("hero_level", Fact::Num(self.hero_level as f32)),
            ("diamonds_spent_on", Fact::Num(self.perks.0.iter().sum::<u32>() as f32)),
            ("speed", Fact::Num(self.speed)),
        ];
        facts.extend_from_slice(more);
        std::mem::take(&mut self.notes).json(&facts)
    }

    // ---- Saving ----

    /// The game as text. Only meant for the breaks between rounds, when nobody is on the path.
    pub fn save(&self) -> String {
        let join = |v: Vec<String>| v.join(",");
        let towers = self.towers.iter().map(|t| {
            let [form, power, skill, reach] = t.ups;
            format!("{}:{form}:{}:{}:{}:{power}:{skill}:{reach}", t.kind as usize, t.at.0, t.at.1, t.spent)
        });
        let bench = self.bases[0].bench.iter().map(|(k, g)| format!("{}:{}", *k as usize, *g as u8));
        // A bet that is still running is handed back.
        let table = self.table.as_ref().filter(|t| t.stage != Stage::Done).map_or(0.0, |t| t.bet);
        let held = self.spin.as_ref().map_or(0.0, |s| s.bet) + table;
        let t = &self.tally;
        [
            "save 5".to_string(),
            format!("seed {}", self.seed),
            format!("round {}", self.round),
            format!("gold {}", self.gold + held),
            format!("points {}", self.points),
            format!("bought {}", self.bought),
            format!("hp {}", self.bases[0].hp),
            format!("bet {}", self.bet),
            format!("foes {}", self.bases[1].bench.len()),
            format!("techs {}", self.techs.save()),
            format!("towers {}", join(towers.collect())),
            format!("bench {}", join(bench.collect())),
            format!("queue {}", join(self.queue.iter().map(|o| format!("{}:{}", o.kind as usize, o.paid)).collect())),
            format!("hero {}", self.hero.iter().map(|p| format!("{}:{}:{}:{}", p.hero as usize, p.at.0, p.at.1, p.spent)).collect::<String>()),
            format!("fame {}", self.hero_level),
            format!("tally {},{},{},{},{}", t.bets, t.wagered, t.gold_won, t.units_won, t.kills),
        ]
        .join("\n")
    }

    /// Reads a saved game. Anything unreadable gives None rather than a broken game.
    pub fn load(text: &str, rng: u64) -> Option<Game> {
        Game::load_with(text, rng, &Perks::default())
    }
    pub fn load_with(text: &str, rng: u64, perks: &Perks) -> Option<Game> {
        let get = |key: &str| {
            text.lines().find_map(|l| l.strip_prefix(key).and_then(|v| v.strip_prefix(' ').or(v.is_empty().then_some(""))))
        };
        let num = |key: &str| get(key)?.parse::<f32>().ok().filter(|n| n.is_finite() && *n >= 0.0);
        // Version 1 had another path and one age for everything. Version 2 had three ages.
        // Until version 4 towers were upgraded in the tech tree. Until version 5 there were fewer, longer rounds.
        let version = match get("save")? {
            "1" => 1,
            "2" => 2,
            "3" => 3,
            "4" => 4,
            "5" => 5,
            _ => return None,
        };
        let mut g = Game::new(get("seed")?.parse().ok()?);
        g.rng = mix(rng);
        g.perks = perks.clone();
        g.round = get("round")?.parse::<u32>().ok().filter(|r| (1..100_000).contains(r))?;
        if version < 5 {
            g.round = 1 + ((g.round - 1) as f32 * rounds::SPLIT).round() as u32;
        }
        g.gold = num("gold")?;
        g.points = get("points")?.parse().ok()?;
        g.bought = get("bought")?.parse().ok()?;
        (g.techs, g.refund.1) = Techs::load(get("techs")?, version < 3)?;
        g.points += g.refund.1;
        if version < 5 {
            // Ages take more points now. Whoever was in one gets what is missing to stay there.
            let spent = g.techs.spent();
            let age = [0, 6, 16, 30, 48, 70].iter().rposition(|p| spent >= *p).unwrap_or(0);
            g.points += AGE_POINTS[age].saturating_sub(spent);
            g.moved = true;
        }
        g.bases[0].max_hp = g.castle_hp();
        g.bases[0].hp = num("hp")?.clamp(1.0, g.bases[0].max_hp);
        g.bet = num("bet")?.max(1.0);
        for t in get("towers")?.split(',').filter(|t| !t.is_empty()) {
            let v: Vec<f32> = t.split(':').map(|n| n.parse().ok()).collect::<Option<_>>()?;
            let (&[kind, level, x, y, spent], ups) = v.split_first_chunk()?;
            let [power, skill, reach] = if version < 4 { [0.0; 3] } else { ups.try_into().ok()? };
            let kind = *TOWERS.get(kind as usize)?;
            let form = level * if version < 3 { 2.0 } else { 1.0 };
            if version == 1 || !map::buildable((x, y)) {
                // The map has changed since, so towers in the way are paid back to be placed again.
                g.gold += spent;
                g.refund.0 += spent;
                continue;
            }
            let mut tower = Tower::new(kind, (x, y), spent);
            for (track, level) in TRACKS.into_iter().zip([form, power, skill, reach]) {
                tower.ups[track as usize] = (level as u32).min(track.price().1);
            }
            g.towers.push(tower);
        }
        for b in get("bench")?.split(',').filter(|b| !b.is_empty()) {
            let (k, giant) = b.split_once(':')?;
            g.bases[0].bench.push_back((*KINDS.get(k.parse::<usize>().ok()?)?, giant == "1"));
        }
        // Until the queue ran on between rounds it was not saved.
        for o in get("queue").unwrap_or("").split(',').filter(|o| !o.is_empty()).take(QUEUE_MAX) {
            let (k, paid) = o.split_once(':')?;
            let paid = paid.parse().ok().filter(|p: &f32| p.is_finite() && *p >= 0.0)?;
            g.queue.push_back(Order { kind: *KINDS.get(k.parse::<usize>().ok()?)?, paid });
        }
        // Heroes came later, so these two lines may be missing.
        g.hero_level = num("fame").map_or(1, |n| (n as u32).max(1));
        if let Some(line) = get("hero").filter(|l| !l.is_empty()) {
            let v: Vec<f32> = line.split(':').map(|n| n.parse().ok()).collect::<Option<_>>()?;
            let [hero, x, y, spent] = v[..] else { return None };
            let hero = *HEROES.iter().find(|h| **h as usize == hero as usize)?;
            g.hero = Some(Post { hero, at: (x, y), cooldown: 0.0, dir: 1.0, spent });
        }
        let foes = (num("foes")? as usize).min(BENCH_MAX);
        g.bases[1].bench.extend(std::iter::repeat_n((Kind::Melee, false), foes));
        let t: Vec<f32> = get("tally")?.split(',').map(|n| n.parse().ok()).collect::<Option<_>>()?;
        if let [bets, wagered, gold_won, units_won, kills] = t[..] {
            g.tally = Tally { bets: bets as u32, wagered, gold_won, units_won: units_won as u32, kills: kills as u32 };
        }
        g.scout();
        Some(g)
    }
}

fn mix(seed: u64) -> u64 {
    let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    for _ in 0..8 {
        next(&mut s);
    }
    s
}
fn next(s: &mut u64) -> f32 {
    *s ^= *s >> 12;
    *s ^= *s << 25;
    *s ^= *s >> 27;
    (s.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32 / (1u64 << 24) as f32
}

#[cfg(test)]
mod tests;
