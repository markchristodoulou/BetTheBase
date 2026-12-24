//! Heroes: one figure from history for each age. One of them at a time stands on the map like a tower,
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
}
/// In the order of the ages that bring them.
pub const HEROES: [Hero; AGES] = [Hero::Otzi, Hero::Ramesses, Hero::Joan, Hero::Lincoln, Hero::Turing, Hero::Armstrong];

pub struct About {
    pub name: &'static str,
    /// Who it was.
    pub who: &'static str,
    /// What everyone gets while this hero is on the map.
    pub bonus: &'static str,
    pub power: &'static str,
    pub does: &'static str,
    pub cost: f32,
}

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
pub const MEND: f32 = 0.05;
/// How much stronger a hero's shots and power get with each level. Enemies grow faster, so a hero alone cannot hold the path.
const SHOT_GROWTH: f32 = 1.07;
const POWER_GROWTH: f32 = 1.14;

impl Hero {
    pub fn about(self) -> About {
        let (name, who, bonus, power, does, cost) = match self {
            Hero::Otzi => ("Ötzi", "the Iceman of the Alps", "Towers hit 15% harder", "Ice Age", "freezes every enemy", 120.0),
            Hero::Ramesses => ("Ramesses II", "the great pharaoh", "30% more gold after rounds", "Sandstorm", "hurts and slows every enemy", 180.0),
            Hero::Joan => ("Joan of Arc", "the Maid of Orléans", "Troops hit 20% harder", "Miracle", "heals all troops, who then hit 50% harder", 320.0),
            Hero::Lincoln => ("Lincoln", "the 16th US president", "4 more army places", "Call to arms", "sends free volunteers", 560.0),
            Hero::Turing => ("Alan Turing", "the codebreaker", "Enemies walk 10% slower", "Code cracked", "turns every enemy around", 900.0),
            Hero::Armstrong => ("Armstrong", "the first on the Moon", "Towers fire 20% faster", "Giant leap", "a rocket hits every enemy", 1500.0),
        };
        About { name, who, bonus, power, does, cost }
    }
    /// How long the power lasts, in battle seconds.
    pub fn lasts(self, level: u32) -> f32 {
        let more = level.saturating_sub(POWER_AT).min(20) as f32 * 0.1;
        match self {
            Hero::Otzi => 4.0 + more,
            Hero::Joan => 8.0 + more,
            Hero::Turing => 3.5 + more,
            Hero::Ramesses => 5.0 + more,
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
/// How strong the power is at this level, compared with the first.
pub fn strength(level: u32) -> f32 {
    POWER_GROWTH.powi(level as i32 - 1)
}
