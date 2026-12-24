//! Every troop, enemy and tower, and their numbers.

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Kind {
    // Both sides
    Melee,
    Ranged,
    Heavy,
    // The player only. Saves store a troop's place in this list, so new ones go after these.
    /// Cheap and quick.
    Scout,
    /// Its shield halves arrows.
    Guard,
    /// Heals the troops around it.
    Healer,
    /// Throws things that hit a group.
    Bomber,
    /// Hits one enemy very hard.
    Strong,
    /// Breaks bases.
    Ram,
    // Enemies only
    /// Quick and weak.
    Runner,
    /// Its shield halves arrows and spears.
    Brute,
    /// Heals the enemies around it.
    Shaman,
    /// Flies over everyone. Only shooters, spears and lightning reach it.
    Balloon,
    /// Every tenth round.
    Boss,
    /// Takes the player's towers apart, on the enemy's half of the map.
    Wrecker,
}
/// What the player can train, in the order of `Kind`. The first three are the plain ones of each type.
pub const KINDS: [Kind; 9] = [
    Kind::Melee,
    Kind::Ranged,
    Kind::Heavy,
    Kind::Scout,
    Kind::Guard,
    Kind::Healer,
    Kind::Bomber,
    Kind::Strong,
    Kind::Ram,
];
/// The same troops as they are shown, a row for each type.
pub const SQUADS: [[Kind; 3]; 3] = [
    [Kind::Melee, Kind::Scout, Kind::Guard],
    [Kind::Ranged, Kind::Healer, Kind::Bomber],
    [Kind::Heavy, Kind::Strong, Kind::Ram],
];
pub const ENEMIES: [Kind; 9] = [
    Kind::Melee,
    Kind::Ranged,
    Kind::Runner,
    Kind::Heavy,
    Kind::Brute,
    Kind::Balloon,
    Kind::Shaman,
    Kind::Wrecker,
    Kind::Boss,
];

/// Rock, paper, scissors: every type beats one and loses to one.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Class {
    Fighter,
    Shooter,
    Heavy,
}
pub const CLASSES: [Class; 3] = [Class::Fighter, Class::Shooter, Class::Heavy];
/// Damage against the type you beat, and against the type that beats you.
pub const STRONG: f32 = 2.0;
pub const WEAK: f32 = 0.5;

impl Class {
    pub fn beats(self) -> Class {
        match self {
            // Fighters rush shooters, shooters wear down heavies, heavies flatten fighters.
            Class::Fighter => Class::Shooter,
            Class::Shooter => Class::Heavy,
            Class::Heavy => Class::Fighter,
        }
    }
    pub fn beaten_by(self) -> Class {
        self.beats().beats()
    }
    pub fn name(self) -> &'static str {
        ["Fighter", "Shooter", "Heavy"][self as usize]
    }
}
/// The Warlord's type changes every time: see `rounds::class_of`.
pub fn class(kind: Kind) -> Option<Class> {
    match kind {
        Kind::Melee | Kind::Scout | Kind::Guard | Kind::Runner | Kind::Brute | Kind::Wrecker => Some(Class::Fighter),
        Kind::Ranged | Kind::Healer | Kind::Bomber | Kind::Shaman => Some(Class::Shooter),
        Kind::Heavy | Kind::Strong | Kind::Ram | Kind::Balloon => Some(Class::Heavy),
        Kind::Boss => None,
    }
}
/// How much of the army limit a troop takes up.
pub fn places(kind: Kind) -> usize {
    match kind {
        Kind::Heavy => 3,
        Kind::Strong | Kind::Ram => 2,
        _ => 1,
    }
}
/// What a hit from one type on another is multiplied by.
pub fn edge(from: Option<Class>, to: Option<Class>) -> f32 {
    match (from, to) {
        (Some(a), Some(b)) if a.beats() == b => STRONG,
        (Some(a), Some(b)) if b.beats() == a => WEAK,
        _ => 1.0,
    }
}

pub struct Stats {
    pub name: &'static str,
    pub cost: f32,
    pub train: f32,
    pub hp: f32,
    pub dmg: f32,
    pub every: f32,
    pub range: f32,
    pub speed: f32,
    /// Half its length along the path.
    pub half: f32,
}

/// Numbers in the Stone Age. Later ages and rounds multiply them.
fn base_stats(kind: Kind) -> Stats {
    let (cost, train, hp, dmg, every, range, speed, half) = match kind {
        Kind::Melee => (15.0, 1.8, 60.0, 12.0, 0.8, 12.0, 78.0, 11.0),
        Kind::Ranged => (20.0, 2.1, 44.0, 13.0, 1.0, 130.0, 78.0, 10.0),
        Kind::Heavy => (100.0, 5.6, 270.0, 32.0, 1.3, 18.0, 58.0, 26.0),
        Kind::Scout => (10.0, 1.1, 34.0, 8.0, 0.6, 11.0, 135.0, 11.0),
        Kind::Guard => (30.0, 2.6, 140.0, 9.0, 0.9, 13.0, 66.0, 13.0),
        Kind::Healer => (40.0, 2.9, 52.0, 6.0, 1.1, 115.0, 78.0, 10.0),
        Kind::Bomber => (50.0, 3.2, 46.0, 24.0, 1.8, 120.0, 72.0, 10.0),
        Kind::Strong => (65.0, 3.8, 190.0, 54.0, 1.5, 15.0, 64.0, 17.0),
        Kind::Ram => (70.0, 4.2, 260.0, 14.0, 1.4, 16.0, 60.0, 26.0),
        Kind::Runner => (12.0, 0.0, 34.0, 8.0, 0.6, 10.0, 150.0, 13.0),
        Kind::Brute => (55.0, 0.0, 170.0, 20.0, 1.1, 14.0, 52.0, 15.0),
        Kind::Shaman => (45.0, 0.0, 70.0, 6.0, 1.2, 120.0, 66.0, 11.0),
        Kind::Balloon => (50.0, 0.0, 85.0, 26.0, 1.4, 10.0, 56.0, 14.0),
        Kind::Wrecker => (35.0, 0.0, 110.0, 9.0, 0.9, 12.0, 62.0, 12.0),
        Kind::Boss => (450.0, 0.0, 1500.0, 70.0, 1.6, 24.0, 30.0, 34.0),
    };
    Stats { name: "", cost, train, hp, dmg, every, range, speed, half }
}

pub const AGES: usize = 6;
pub const AGE_NAMES: [&str; AGES] = ["Stone Age", "Bronze Age", "Middle Ages", "Civil War", "Modern warfare", "Space Age"];
/// The ages as they read in the middle of a sentence.
pub const THE_AGE: [&str; AGES] =
    ["the Stone Age", "the Bronze Age", "the Middle Ages", "the Civil War", "modern warfare", "the Space Age"];
/// Tech points that have to go into upgrades, all together, to enter each age.
pub const AGE_POINTS: [u32; AGES] = [0, 9, 28, 55, 88, 122];
/// What each age multiplies prices and strength by.
pub const AGE_COST: [f32; AGES] = [1.0, 1.8, 3.2, 5.6, 9.0, 16.0];
pub const AGE_POWER: [f32; AGES] = [1.0, 1.7, 2.9, 5.0, 8.5, 14.5];

/// The player's troops. `age` is a place in `AGE_NAMES`.
pub fn stats(kind: Kind, age: usize) -> Stats {
    let s = base_stats(kind);
    // The player's heavies are worth more than the enemy's, to make up for the army places they take.
    let tough = if class(kind) == Some(Class::Heavy) { 1.25 } else { 1.0 };
    Stats {
        name: name(kind, age),
        cost: s.cost * AGE_COST[age],
        hp: s.hp * tough * AGE_POWER[age],
        dmg: s.dmg * tough * AGE_POWER[age],
        ..s
    }
}
/// Enemies start from Stone Age numbers whatever they look like. The round makes them stronger.
pub fn enemy_stats(kind: Kind) -> Stats {
    base_stats(kind)
}

pub fn name(kind: Kind, age: usize) -> &'static str {
    match kind {
        Kind::Melee => ["Clubber", "Hoplite", "Swordsman", "Foot soldier", "Trooper", "Star trooper"][age],
        Kind::Ranged => ["Slinger", "Javelin man", "Archer", "Musketman", "Rifleman", "Laser gunner"][age],
        Kind::Heavy => ["Mammoth", "Chariot", "Knight", "Horseman", "Tank", "Hover tank"][age],
        Kind::Scout => ["Scout", "Runner", "Rogue", "Courier", "Commando", "Jet scout"][age],
        Kind::Guard => ["Shield bearer", "Bronze guard", "Shieldman", "Sapper", "Riot guard", "Shield droid"][age],
        Kind::Healer => ["Herbalist", "Priest", "Monk", "Field nurse", "Medic", "Nano medic"][age],
        Kind::Bomber => ["Fire thrower", "Oil thrower", "Bombardier", "Grenadier", "Rocketeer", "Plasma gunner"][age],
        Kind::Strong => ["Strongman", "Gladiator", "Berserker", "Sergeant", "Mech", "Titan"][age],
        Kind::Ram => ["Dinosaur", "Trojan horse", "Siege tower", "War train", "Wrecking ball", "Star drill"][age],
        Kind::Runner => "Raider",
        Kind::Brute => "Shield brute",
        Kind::Shaman => "Shaman",
        Kind::Balloon => "Balloon",
        Kind::Boss => "Warlord",
        Kind::Wrecker => "Wrecker",
    }
}
/// One line for the enemy guide and the troop cards.
pub fn about(kind: Kind) -> &'static str {
    match kind {
        Kind::Melee => "Walks up and hits things.",
        Kind::Ranged => "Shoots from behind the others.",
        Kind::Heavy => "Slow, tough, and hits a whole group.",
        Kind::Scout => "Cheap and very fast, but falls easily.",
        Kind::Guard => "Walks in front. Its shield halves arrows.",
        Kind::Healer => "Heals every troop near it.",
        Kind::Bomber => "Its bombs hurt a whole group, balloons too.",
        Kind::Strong => "Hits one enemy very hard. Good against Warlords.",
        Kind::Ram => "Weak in a fight, but hits bases five times as hard.",
        Kind::Runner => "Very fast. Slips in while you are busy.",
        Kind::Brute => "Its shield halves arrows and spears.",
        Kind::Shaman => "Heals every enemy near it. Get it first.",
        Kind::Balloon => "Flies past. Needs shooters, spears or lightning.",
        Kind::Boss => "Every tenth round, with a new type each time.",
        Kind::Wrecker => "Takes apart your towers on their half of the map.",
    }
}

/// Fights from a distance, and reaches flyers.
pub fn shoots(kind: Kind) -> bool {
    class(kind) == Some(Class::Shooter)
}
/// Its shield halves arrows and spears.
pub fn shielded(kind: Kind) -> bool {
    matches!(kind, Kind::Brute | Kind::Guard)
}
pub fn flies(kind: Kind) -> bool {
    kind == Kind::Balloon
}

// ---- Towers ----

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum TowerKind {
    /// Fast shots at one target.
    Spear,
    /// Slow shots that hurt a whole group on the ground.
    Boulder,
    /// Slows a group on the ground.
    Tar,
    /// Hits a group anywhere, flyers too. Needs a tech.
    Storm,
    // These three never hurt anyone. Saves store a tower's place in this list.
    /// Towers near it hit harder.
    Forge,
    /// Troops near it hit harder.
    Drum,
    /// Pays gold after each round.
    Mint,
}
pub const TOWERS: [TowerKind; 7] =
    [TowerKind::Spear, TowerKind::Boulder, TowerKind::Tar, TowerKind::Storm, TowerKind::Forge, TowerKind::Drum, TowerKind::Mint];
/// What every level of an upgrade multiplies by.
pub const BETTER: f32 = 1.1;

/// Gold that a new mint pays after round 1. It grows with the rounds.
const MINT: f32 = 13.0;

pub struct TowerStats {
    pub name: &'static str,
    pub cost: f32,
    pub dmg: f32,
    pub every: f32,
    pub range: f32,
    pub splash: f32,
    /// Seconds that a hit slows its targets.
    pub slow: f32,
    /// Share of its health a slowed target loses each second.
    pub burn: f32,
    pub hits_air: bool,
    /// For towers that only help: the share added to the damage of others, or the gold after a round.
    pub boost: f32,
    /// What their own skill gives: faster towers, health a second, or more gold for kills.
    pub extra: f32,
}

/// Whether a tower only helps others.
pub fn helps(kind: TowerKind) -> bool {
    matches!(kind, TowerKind::Forge | TowerKind::Drum | TowerKind::Mint)
}

pub fn tower_stats(kind: TowerKind, level: usize) -> TowerStats {
    let (name, cost, dmg, every, range, splash, slow, hits_air) = match kind {
        TowerKind::Spear => (["Spear hut", "Javelin post", "Crossbow", "Gatling gun", "Turret", "Laser tower"][level], 120.0, 14.0, 0.6, 125.0, 0.0, 0.0, true),
        TowerKind::Boulder => (["Boulder", "Catapult", "Cannon", "Howitzer", "Mortar", "Plasma gun"][level], 220.0, 35.0, 1.8, 145.0, 48.0, 0.0, false),
        TowerKind::Tar => (["Tar pot", "Oil jars", "Hot oil", "Steam jet", "Napalm", "Freeze ray"][level], 160.0, 7.5, 1.1, 110.0, 44.0, 1.8, false),
        TowerKind::Storm => (["Storm pole", "Bronze mast", "Storm rod", "Telegraph", "Tesla coil", "Ion spire"][level], 300.0, 25.0, 1.1, 130.0, 60.0, 0.0, true),
        TowerKind::Forge => (["Whetstone", "Bronze forge", "Smithy", "Arsenal", "Radar post", "Power core"][level], 200.0, 0.0, 1.0, 115.0, 0.0, 0.0, false),
        TowerKind::Drum => (["War drum", "War horn", "War banner", "Bugle post", "Radio mast", "Holo beacon"][level], 180.0, 0.0, 1.0, 125.0, 0.0, 0.0, false),
        TowerKind::Mint => (["Shell trader", "Market stall", "Mint", "Bank", "Stock office", "Star bank"][level], 200.0, 0.0, 1.0, 110.0, 0.0, 0.0, false),
    };
    let form = BETTER.powi(level as i32);
    TowerStats {
        name,
        cost,
        dmg: dmg * form,
        every: every / form,
        range,
        splash,
        slow,
        burn: 0.0,
        hits_air,
        boost: match kind {
            TowerKind::Forge => 0.2 * form,
            TowerKind::Drum => 0.2 * form,
            TowerKind::Mint => MINT * form,
            _ => 0.0,
        },
        extra: 0.0,
    }
}

/// Stone Age price, which is also how much of a wave's budget an enemy takes.
pub fn base_cost(kind: Kind) -> f32 {
    base_stats(kind).cost
}
