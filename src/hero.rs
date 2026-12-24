//! Heroes: figures from history and legend. One of them at a time stands on the map like a tower,
//! gives a bonus just by being there, and after a few rounds learns a power that reaches the whole map.

use crate::units::{tower_stats, TowerKind, TowerStats, AGES};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Hero {
    Otzi,
    Ramesses,
    Joan,
    Lincoln,
    Turing,
    Armstrong,
    Gilgamesh,
    Leonidas,
    Leonardo,
    Napoleon,
    Roosevelt,
}
/// In the order of the ages that bring them. Saves store a hero's place in the enum, not in this list.
pub const HEROES: [Hero; 11] = [
    Hero::Otzi,
    Hero::Gilgamesh,
    Hero::Ramesses,
    Hero::Leonidas,
    Hero::Joan,
    Hero::Leonardo,
    Hero::Lincoln,
    Hero::Napoleon,
    Hero::Turing,
    Hero::Roosevelt,
    Hero::Armstrong,
];

pub struct About {
    pub name: &'static str,
    /// Who it was.
    pub who: &'static str,
    /// What everyone gets while this hero is on the map.
    pub bonus: &'static str,
    pub power: &'static str,
    pub does: &'static str,
    /// The price in the hero's own age. See `price` for later ones.
    pub cost: f32,
}

/// What heroes ask in each age, beside the Bronze Age. It rises faster than income does.
const WEALTH: [f32; AGES] = [1.0, 1.0, 3.0, 8.0, 20.0, 50.0];
/// The level that brings the power.
pub const POWER_AT: u32 = 3;
/// A hero gains a level every so many rounds.
pub const LEARNS: u32 = 5;
/// Battle seconds before the power can be used in a round, and between uses.
pub const WARM_UP: f32 = 6.0;
pub const REST: f32 = 40.0;
/// Damage of the sandstorm and the rocket at level 1, and the part of the base's health a miracle brings back.
pub const STORM: f32 = 26.0;
pub const ROCKET: f32 = 60.0;
pub const CANNON: f32 = 55.0;
pub const MEND: f32 = 0.05;
pub const REPAIR: f32 = 0.1;
/// How much stronger a hero's shots and power get with each level. Enemies grow faster, so a hero alone cannot hold the path.
const SHOT_GROWTH: f32 = 1.07;
const POWER_GROWTH: f32 = 1.14;

impl Hero {
    pub fn about(self) -> About {
        let (name, who, bonus, power, does, cost) = match self {
            Hero::Otzi => ("Ötzi", "the Iceman of the Alps", "Towers hit 15% harder", "Ice Age", "freezes every enemy", 400.0),
            Hero::Ramesses => ("Ramesses II", "the great pharaoh", "30% more gold after rounds", "Sandstorm", "hurts and slows every enemy", 550.0),
            Hero::Joan => ("Joan of Arc", "the Maid of Orléans", "Troops hit 20% harder", "Miracle", "heals all troops, who then hit 50% harder", 1400.0),
            Hero::Lincoln => ("Lincoln", "the 16th US president", "4 more army places", "Call to arms", "sends free volunteers", 3800.0),
            Hero::Turing => ("Alan Turing", "the codebreaker", "Enemies walk 10% slower", "Code cracked", "turns every enemy around", 9500.0),
            Hero::Armstrong => ("Armstrong", "the first on the Moon", "Towers fire 20% faster", "Giant leap", "a rocket hits every enemy", 25000.0),
            Hero::Gilgamesh => ("Gilgamesh", "the king of Uruk", "Troops have 20% more health", "Walls of Uruk", "keeps your base from harm", 450.0),
            Hero::Leonidas => ("Leonidas", "the king of Sparta", "Fighters hit 30% harder", "Last stand", "keeps every troop on its feet", 500.0),
            Hero::Leonardo => ("Da Vinci", "the Renaissance master", "Towers and upgrades cost 15% less", "War machines", "makes towers fire much faster", 1500.0),
            Hero::Napoleon => ("Napoleon", "the emperor of the French", "Shooters hit 25% harder", "Grand battery", "rains cannonballs on the enemy", 4000.0),
            Hero::Roosevelt => ("Teddy Roosevelt", "the Rough Rider", "Troops walk 25% faster", "Charge!", "makes troops run and strike twice as fast", 10000.0),
        };
        About { name, who, bonus, power, does, cost }
    }
    /// The age that brings this hero. Nobody comes before the Bronze Age.
    pub fn age(self) -> usize {
        match self {
            Hero::Otzi | Hero::Gilgamesh | Hero::Ramesses | Hero::Leonidas => 1,
            Hero::Joan | Hero::Leonardo => 2,
            Hero::Lincoln | Hero::Napoleon => 3,
            Hero::Turing | Hero::Roosevelt => 4,
            Hero::Armstrong => 5,
        }
    }
    /// The price once you have reached `age`. Those from earlier ages get dearer too, but stay the cheaper choice.
    pub fn price(self, age: usize) -> f32 {
        let rise = WEALTH[age] / WEALTH[self.age().min(age)];
        let raw = self.about().cost * rise.powf(0.7);
        // Round prices, as exact as the buttons show them
        let step = if raw < 1000.0 { 50.0 } else if raw < 10_000.0 { 100.0 } else { 1000.0 };
        (raw / step).round() * step
    }
    /// How long the power lasts, in battle seconds.
    pub fn lasts(self, level: u32) -> f32 {
        let more = level.saturating_sub(POWER_AT).min(20) as f32 * 0.1;
        match self {
            Hero::Otzi => 4.0 + more,
            Hero::Joan => 8.0 + more,
            Hero::Turing => 3.5 + more,
            Hero::Ramesses => 5.0 + more,
            Hero::Gilgamesh => 10.0 + more,
            Hero::Leonidas => 6.0 + more,
            Hero::Leonardo => 7.0 + more,
            Hero::Roosevelt => 7.0 + more,
            Hero::Napoleon => 2.5,
            Hero::Lincoln | Hero::Armstrong => 1.5,
        }
    }
    /// Exactly what the power does at this level, in two lines.
    pub fn power(self, level: u32) -> [String; 2] {
        let secs = self.lasts(level);
        let hits = |dmg: f32| (dmg * strength(level)).round();
        match self {
            Hero::Otzi => [format!("Freezes every enemy for {secs:.1} seconds."), "Warlords still walk, at half speed.".into()],
            Hero::Ramesses => [format!("Every enemy loses {} health", hits(STORM)), format!("and walks at half speed for {secs:.1} seconds.")],
            Hero::Joan => ["Heals all troops, and your base by 5%.".into(), format!("Troops hit 50% harder for {secs:.1} seconds.")],
            Hero::Lincoln => [format!("{} free fighters march out of your base,", volunteers(level)), "even when your army is full.".into()],
            Hero::Turing => [format!("Every enemy walks back for {secs:.1} seconds."), "Warlords walk back more slowly.".into()],
            Hero::Armstrong => ["A rocket hits every enemy on the map.".into(), format!("Each one loses {} health.", hits(ROCKET))],
            Hero::Gilgamesh => ["Heals your base by 10%.".into(), format!("Nothing can hurt it for {secs:.1} seconds.")],
            Hero::Leonidas => [format!("No troop of yours can fall for {secs:.1} seconds."), "They fight on with their last bit of health.".into()],
            Hero::Leonardo => [format!("Towers fire 2.5 times as fast for {secs:.1} seconds."), "Works on every tower that shoots.".into()],
            Hero::Napoleon => [format!("{} cannonballs land among the enemies.", cannonballs(level)), format!("Each hurts a group: {} health.", hits(CANNON))],
            Hero::Roosevelt => ["Troops run and strike twice as fast".into(), format!("for {secs:.1} seconds.")],
        }
    }
}

/// What a hero of this level shoots with.
pub fn stats(level: u32) -> TowerStats {
    let s = tower_stats(TowerKind::Spear, 0);
    TowerStats { dmg: 10.0 * SHOT_GROWTH.powi(level as i32 - 1), every: 0.7, range: 150.0, ..s }
}
/// How many come when Lincoln calls.
pub fn volunteers(level: u32) -> usize {
    (4 + level as usize / 3).min(12)
}
/// How many shots Napoleon's cannons fire.
pub fn cannonballs(level: u32) -> usize {
    (7 + level as usize / 3).min(14)
}
/// How strong the power is at this level, compared with the first.
pub fn strength(level: u32) -> f32 {
    POWER_GROWTH.powi(level as i32 - 1)
}
