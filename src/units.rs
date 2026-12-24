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
pub const ENEMIES: [Kind; 8] = [
    Kind::Melee,
    Kind::Ranged,
    Kind::Runner,
    Kind::Heavy,
    Kind::Brute,
    Kind::Balloon,
    Kind::Shaman,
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
        Kind::Melee | Kind::Scout | Kind::Guard | Kind::Runner | Kind::Brute => Some(Class::Fighter),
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
        Kind::Melee => (15.0, 1.1, 60.0, 12.0, 0.8, 12.0, 78.0, 11.0),
        Kind::Ranged => (20.0, 1.3, 44.0, 13.0, 1.0, 130.0, 78.0, 10.0),
        Kind::Heavy => (100.0, 3.5, 270.0, 32.0, 1.3, 18.0, 58.0, 26.0),
        Kind::Scout => (10.0, 0.7, 34.0, 8.0, 0.6, 11.0, 135.0, 11.0),
        Kind::Guard => (30.0, 1.6, 140.0, 9.0, 0.9, 13.0, 66.0, 13.0),
        Kind::Healer => (40.0, 1.8, 52.0, 6.0, 1.1, 115.0, 78.0, 10.0),
        Kind::Bomber => (50.0, 2.0, 46.0, 24.0, 1.8, 120.0, 72.0, 10.0),
        Kind::Strong => (65.0, 2.4, 190.0, 54.0, 1.5, 15.0, 64.0, 17.0),
        Kind::Ram => (70.0, 2.6, 260.0, 14.0, 1.4, 16.0, 60.0, 26.0),
        Kind::Runner => (12.0, 0.0, 34.0, 8.0, 0.6, 10.0, 150.0, 13.0),
        Kind::Brute => (55.0, 0.0, 170.0, 20.0, 1.1, 14.0, 52.0, 15.0),
        Kind::Shaman => (45.0, 0.0, 70.0, 6.0, 1.2, 120.0, 66.0, 11.0),
        Kind::Balloon => (50.0, 0.0, 85.0, 26.0, 1.4, 10.0, 56.0, 14.0),
        Kind::Boss => (450.0, 0.0, 1500.0, 70.0, 1.6, 24.0, 30.0, 34.0),
    };
    Stats { name: "", cost, train, hp, dmg, every, range, speed, half }
}

pub const AGES: usize = 3;
pub const AGE_NAMES: [&str; AGES] = ["Stone Age", "Middle Ages", "Modern age"];
/// What each age multiplies prices and strength by.
pub const AGE_COST: [f32; AGES] = [1.0, 3.0, 9.0];
pub const AGE_POWER: [f32; AGES] = [1.0, 2.4, 5.8];

/// The player's troops. `age` is 0 for the Stone Age, 1 for the Middle Ages, 2 for modern.
pub fn stats(kind: Kind, age: usize) -> Stats {
    let s = base_stats(kind);
    Stats {
        name: name(kind, age),
        cost: s.cost * AGE_COST[age],
        hp: s.hp * AGE_POWER[age],
        dmg: s.dmg * AGE_POWER[age],
        ..s
    }
}
/// Enemies start from Stone Age numbers whatever they look like. The round makes them stronger.
pub fn enemy_stats(kind: Kind) -> Stats {
    base_stats(kind)
}

pub fn name(kind: Kind, age: usize) -> &'static str {
    match kind {
        Kind::Melee => ["Clubber", "Swordsman", "Trooper"][age],
        Kind::Ranged => ["Slinger", "Archer", "Rifleman"][age],
        Kind::Heavy => ["Mammoth", "Knight", "Tank"][age],
        Kind::Scout => ["Scout", "Rogue", "Commando"][age],
        Kind::Guard => ["Shield bearer", "Shieldman", "Riot guard"][age],
        Kind::Healer => ["Herbalist", "Monk", "Medic"][age],
        Kind::Bomber => ["Fire thrower", "Bombardier", "Rocketeer"][age],
        Kind::Strong => ["Strongman", "Berserker", "Mech"][age],
        Kind::Ram => ["Log ram", "Siege ram", "Bulldozer"][age],
        Kind::Runner => "Raider",
        Kind::Brute => "Shield brute",
        Kind::Shaman => "Shaman",
        Kind::Balloon => "Balloon",
        Kind::Boss => "Warlord",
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
}
pub const TOWERS: [TowerKind; 4] = [TowerKind::Spear, TowerKind::Boulder, TowerKind::Tar, TowerKind::Storm];

pub struct TowerStats {
    pub name: &'static str,
    pub cost: f32,
    pub dmg: f32,
    pub every: f32,
    pub range: f32,
    pub splash: f32,
    /// Seconds that a hit slows its targets.
    pub slow: f32,
    pub hits_air: bool,
}

pub fn tower_stats(kind: TowerKind, level: usize) -> TowerStats {
    let (name, cost, dmg, every, range, splash, slow, hits_air) = match kind {
        TowerKind::Spear => (["Spear hut", "Crossbow", "Turret"][level], 60.0, 11.0, 0.6, 125.0, 0.0, 0.0, true),
        TowerKind::Boulder => (["Boulder", "Cannon", "Mortar"][level], 110.0, 28.0, 1.8, 145.0, 48.0, 0.0, false),
        TowerKind::Tar => (["Tar pot", "Hot oil", "Napalm"][level], 80.0, 6.0, 1.1, 110.0, 44.0, 1.8, false),
        TowerKind::Storm => (["Storm pole", "Storm rod", "Tesla coil"][level], 150.0, 20.0, 1.1, 130.0, 60.0, 0.0, true),
    };
    TowerStats {
        name,
        cost: cost * AGE_COST[level],
        dmg: dmg * AGE_POWER[level],
        every,
        range,
        splash,
        slow,
        hits_air,
    }
}

/// Stone Age price, which is also how much of a wave's budget an enemy takes.
pub fn base_cost(kind: Kind) -> f32 {
    base_stats(kind).cost
}
