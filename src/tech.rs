//! The tech tree: what each tech does, costs and needs.
//! Every troop and every tower has a track of its own, so no single tech lifts everything.

use crate::units::{class, name, tower_stats, Class, Kind, TowerKind, AGES, AGE_POINTS};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Tech {
    // The first troops: a better form and one skill each, and damage and health for everyone of their type
    FighterUp,
    FighterHit,
    FighterHide,
    Frenzy,
    ShooterUp,
    ShooterHit,
    ShooterHide,
    DoubleShot,
    HeavyUp,
    HeavyHit,
    HeavyHide,
    Quake,
    // The whole army
    Barracks,
    Drills,
    Champions,
    // Towers: a better form, damage, and one skill each
    SpearUp,
    SpearHit,
    QuickHands,
    BoulderUp,
    BoulderHit,
    BigBlast,
    TarUp,
    TarHit,
    Burning,
    Storm,
    StormUp,
    StormHit,
    Chain,
    // All towers
    Reach,
    Masons,
    // Base
    Walls,
    Taxes,
    Repairs,
    Bounties,
    Thorns,
    // Casino
    Charm,
    Insurance,
    HighRollers,
    // Troops that came later: a better form and one skill each
    ScoutUp,
    Dodge,
    GuardUp,
    ThickShield,
    HealerUp,
    Herbs,
    BomberUp,
    BigBombs,
    StrongUp,
    Crush,
    RamUp,
    IronHead,
    // What the castle defends itself with
    IronGate,
    Archers,
    Volley,
    Cannon,
    Grapeshot,
    Oil,
}

/// What a tech lifts to its next form.
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Form {
    Troop(Kind),
    Tower(TowerKind),
}

pub struct Info {
    pub tech: Tech,
    name: &'static str,
    /// What one level gives.
    pub gives: &'static str,
    pub cost: u32,
    /// Added to the price for each level already owned.
    pub step: u32,
    /// Most levels, or 0 for endless.
    pub max: u32,
    pub after: Option<Tech>,
    pub form: Option<Form>,
}

/// The pages of the tree, each with its columns. A column with no name is about the troop its first tech lifts.
pub const PAGES: [(&str, &[(&str, &[Tech])]); 6] = [
    (
        "Fighters",
        &[
            ("", &[Tech::FighterUp, Tech::Frenzy]),
            ("", &[Tech::ScoutUp, Tech::Dodge]),
            ("", &[Tech::GuardUp, Tech::ThickShield]),
            ("All fighters", &[Tech::FighterHit, Tech::FighterHide]),
        ],
    ),
    (
        "Shooters",
        &[
            ("", &[Tech::ShooterUp, Tech::DoubleShot]),
            ("", &[Tech::HealerUp, Tech::Herbs]),
            ("", &[Tech::BomberUp, Tech::BigBombs]),
            ("All shooters", &[Tech::ShooterHit, Tech::ShooterHide]),
        ],
    ),
    (
        "Heavies",
        &[
            ("", &[Tech::HeavyUp, Tech::Quake]),
            ("", &[Tech::StrongUp, Tech::Crush]),
            ("", &[Tech::RamUp, Tech::IronHead]),
            ("All heavies", &[Tech::HeavyHit, Tech::HeavyHide]),
        ],
    ),
    (
        "Towers",
        &[
            ("Spears", &[Tech::SpearUp, Tech::SpearHit, Tech::QuickHands]),
            ("Boulders", &[Tech::BoulderUp, Tech::BoulderHit, Tech::BigBlast]),
            ("Tar", &[Tech::TarUp, Tech::TarHit, Tech::Burning]),
            ("Lightning", &[Tech::Storm, Tech::StormUp, Tech::StormHit, Tech::Chain]),
            ("All towers", &[Tech::Reach, Tech::Masons]),
        ],
    ),
    (
        "Castle",
        &[
            ("Walls", &[Tech::Walls, Tech::IronGate, Tech::Repairs]),
            ("Wall archers", &[Tech::Archers, Tech::Volley]),
            ("Castle cannon", &[Tech::Cannon, Tech::Grapeshot]),
            ("At the gate", &[Tech::Oil, Tech::Thorns]),
        ],
    ),
    (
        "Army and gold",
        &[
            ("Whole army", &[Tech::Barracks, Tech::Drills, Tech::Champions]),
            ("Gold", &[Tech::Taxes, Tech::Bounties]),
            ("Casino", &[Tech::Charm, Tech::Insurance, Tech::HighRollers]),
        ],
    ),
];

const fn t(tech: Tech, name: &'static str, gives: &'static str, cost: u32, step: u32, max: u32, after: Option<Tech>) -> Info {
    Info { tech, name, gives, cost, step, max, after, form: None }
}
/// A step up for one troop or tower in every age. Its name is the form it turns into.
const fn up(tech: Tech, form: Form, cost: u32, after: Option<Tech>) -> Info {
    Info { tech, name: "", gives: "1.7x stronger, costs more gold", cost, step: matches!(form, Form::Tower(_)) as u32, max: AGES as u32 - 1, after, form: Some(form) }
}

/// In the same order as `Tech`.
pub const TREE: [Info; 56] = [
    up(Tech::FighterUp, Form::Troop(Kind::Melee), 2, None),
    t(Tech::FighterHit, "Sharp blades", "+20% fighter damage", 1, 1, 0, None),
    t(Tech::FighterHide, "Thick hides", "+20% fighter health", 1, 1, 0, Some(Tech::FighterHit)),
    t(Tech::Frenzy, "Frenzy", "Strikes 15% faster", 2, 1, 4, Some(Tech::FighterUp)),
    up(Tech::ShooterUp, Form::Troop(Kind::Ranged), 2, None),
    t(Tech::ShooterHit, "Keen eyes", "+20% shooter damage", 1, 1, 0, None),
    t(Tech::ShooterHide, "Padded coats", "+20% shooter health", 1, 1, 0, Some(Tech::ShooterHit)),
    t(Tech::DoubleShot, "Double shot", "15% chance to shoot twice", 2, 1, 4, Some(Tech::ShooterUp)),
    up(Tech::HeavyUp, Form::Troop(Kind::Heavy), 3, None),
    t(Tech::HeavyHit, "Heavy blows", "+20% heavy damage", 1, 1, 0, None),
    t(Tech::HeavyHide, "Armour", "+20% heavy health", 1, 1, 0, Some(Tech::HeavyHit)),
    t(Tech::Quake, "Quake", "Its blows reach 30% wider", 2, 1, 3, Some(Tech::HeavyUp)),
    t(Tech::Barracks, "Barracks", "+2 army places", 2, 1, 6, None),
    t(Tech::Drills, "Drills", "15% faster training", 2, 1, 4, Some(Tech::Barracks)),
    t(Tech::Champions, "Champions", "+8% chance of a giant troop", 3, 1, 5, Some(Tech::Drills)),
    up(Tech::SpearUp, Form::Tower(TowerKind::Spear), 2, None),
    t(Tech::SpearHit, "Barbed tips", "+20% spear damage", 1, 1, 0, None),
    t(Tech::QuickHands, "Quick hands", "Spears fire 12% faster", 2, 1, 5, Some(Tech::SpearUp)),
    up(Tech::BoulderUp, Form::Tower(TowerKind::Boulder), 2, None),
    t(Tech::BoulderHit, "Bigger rocks", "+20% boulder damage", 1, 1, 0, None),
    t(Tech::BigBlast, "Big blast", "Boulders hit 20% wider", 2, 1, 4, Some(Tech::BoulderUp)),
    up(Tech::TarUp, Form::Tower(TowerKind::Tar), 2, None),
    t(Tech::TarHit, "Hot brew", "+30% tar damage", 1, 1, 0, None),
    t(Tech::Burning, "Burning tar", "Burns 1% health a second", 2, 1, 4, Some(Tech::TarUp)),
    t(Tech::Storm, "Lightning", "Unlocks the storm tower", 3, 0, 1, None),
    up(Tech::StormUp, Form::Tower(TowerKind::Storm), 3, Some(Tech::Storm)),
    t(Tech::StormHit, "High voltage", "+20% storm damage", 1, 1, 0, Some(Tech::Storm)),
    t(Tech::Chain, "Chain lightning", "Lightning jumps 20% wider", 2, 1, 4, Some(Tech::StormUp)),
    t(Tech::Reach, "Long reach", "+8% range for every tower", 2, 2, 5, None),
    t(Tech::Masons, "Masons", "Towers cost 8% less", 2, 1, 5, Some(Tech::Reach)),
    t(Tech::Walls, "Thick walls", "+25% base health", 1, 1, 0, None),
    t(Tech::Taxes, "Taxes", "+25% steady gold", 2, 1, 8, None),
    t(Tech::Repairs, "Repairs", "+10% healed after a round", 2, 1, 5, Some(Tech::Walls)),
    t(Tech::Bounties, "Bounties", "+10% gold per kill", 3, 2, 8, Some(Tech::Taxes)),
    t(Tech::Thorns, "Spiked walls", "Hurts whoever hits the base", 3, 1, 5, Some(Tech::Oil)),
    t(Tech::Charm, "Lucky charm", "Slots win 2% more often", 2, 2, 3, None),
    t(Tech::Insurance, "Insurance", "First lost bet each round back", 2, 2, 5, Some(Tech::Charm)),
    t(Tech::HighRollers, "High rollers", "+20% giants from slot wins", 3, 2, 4, Some(Tech::Insurance)),
    up(Tech::ScoutUp, Form::Troop(Kind::Scout), 2, None),
    t(Tech::Dodge, "Light feet", "Dodges 10% more hits", 2, 1, 4, Some(Tech::ScoutUp)),
    up(Tech::GuardUp, Form::Troop(Kind::Guard), 2, None),
    t(Tech::ThickShield, "Thick shield", "Takes 8% less damage", 2, 1, 4, Some(Tech::GuardUp)),
    up(Tech::HealerUp, Form::Troop(Kind::Healer), 2, None),
    t(Tech::Herbs, "Strong herbs", "Heals 25% faster", 2, 1, 4, Some(Tech::HealerUp)),
    up(Tech::BomberUp, Form::Troop(Kind::Bomber), 2, None),
    t(Tech::BigBombs, "Bigger bombs", "Bombs reach 20% wider", 2, 1, 4, Some(Tech::BomberUp)),
    up(Tech::StrongUp, Form::Troop(Kind::Strong), 2, None),
    t(Tech::Crush, "Crushing blow", "10% chance of a triple blow", 2, 1, 4, Some(Tech::StrongUp)),
    up(Tech::RamUp, Form::Troop(Kind::Ram), 2, None),
    t(Tech::IronHead, "Iron head", "Hits bases 25% harder", 2, 1, 4, Some(Tech::RamUp)),
    t(Tech::IronGate, "Iron gate", "Base takes 8% less damage", 2, 1, 6, Some(Tech::Walls)),
    t(Tech::Archers, "Wall archers", "Shoot from the wall, +40% damage a level", 2, 1, 0, None),
    t(Tech::Volley, "Quick volleys", "Archers shoot 15% faster", 2, 1, 5, Some(Tech::Archers)),
    t(Tech::Cannon, "Castle cannon", "Blasts groups far out, +40% damage a level", 3, 1, 0, None),
    t(Tech::Grapeshot, "Grapeshot", "The blast is 20% wider", 2, 1, 4, Some(Tech::Cannon)),
    t(Tech::Oil, "Boiling oil", "Burns and slows at the gate, +40% damage a level", 2, 1, 0, None),
];

/// What lifts a troop: its own next form, then the damage and health of its type.
pub fn troop(kind: Kind) -> [Tech; 3] {
    let up = match kind {
        Kind::Ranged => Tech::ShooterUp,
        Kind::Heavy => Tech::HeavyUp,
        Kind::Scout => Tech::ScoutUp,
        Kind::Guard => Tech::GuardUp,
        Kind::Healer => Tech::HealerUp,
        Kind::Bomber => Tech::BomberUp,
        Kind::Strong => Tech::StrongUp,
        Kind::Ram => Tech::RamUp,
        _ => Tech::FighterUp,
    };
    match class(kind) {
        Some(Class::Shooter) => [up, Tech::ShooterHit, Tech::ShooterHide],
        Some(Class::Heavy) => [up, Tech::HeavyHit, Tech::HeavyHide],
        _ => [up, Tech::FighterHit, Tech::FighterHide],
    }
}
/// A tower's own techs: next form, damage.
pub fn tower(kind: TowerKind) -> [Tech; 2] {
    match kind {
        TowerKind::Spear => [Tech::SpearUp, Tech::SpearHit],
        TowerKind::Boulder => [Tech::BoulderUp, Tech::BoulderHit],
        TowerKind::Tar => [Tech::TarUp, Tech::TarHit],
        TowerKind::Storm => [Tech::StormUp, Tech::StormHit],
    }
}

/// How many techs saves of version 1 had.
const OLD: usize = 20;
/// And how many there were before the player got six more troops.
const THREE_TROOPS: usize = 38;

#[derive(Clone, Debug, PartialEq)]
pub struct Techs(pub [u32; TREE.len()]);
impl Default for Techs {
    fn default() -> Techs {
        Techs([0; TREE.len()])
    }
}

impl Techs {
    pub fn level(&self, t: Tech) -> u32 {
        self.0[t as usize]
    }
    /// The level as a number to multiply with.
    pub fn n(&self, t: Tech) -> f32 {
        self.level(t) as f32
    }
    pub fn cost(&self, t: Tech) -> u32 {
        let i = &TREE[t as usize];
        i.cost + i.step * self.level(t)
    }
    pub fn maxed(&self, t: Tech) -> bool {
        let max = TREE[t as usize].max;
        max > 0 && self.level(t) >= max
    }
    /// All the points that went into upgrades.
    pub fn spent(&self) -> u32 {
        TREE.iter().zip(self.0).map(|(i, l)| i.cost * l + i.step * (l * l.saturating_sub(1) / 2)).sum()
    }
    /// The age all this learning has led to. Never behind any single troop or tower.
    pub fn age(&self) -> usize {
        let reached = AGE_POINTS.iter().rposition(|p| self.spent() >= *p).unwrap_or(0);
        let forms = TREE.iter().zip(self.0).filter(|(i, _)| i.form.is_some()).map(|(_, l)| l as usize);
        forms.max().unwrap_or(0).max(reached).min(AGES - 1)
    }
    /// The age that has to come before this next form.
    pub fn too_early(&self, t: Tech) -> Option<usize> {
        let next = self.level(t) as usize + 1;
        (TREE[t as usize].form.is_some() && next < AGES && next > self.age()).then_some(next)
    }
    /// The tech this one needs first, if it is still missing.
    pub fn missing(&self, t: Tech) -> Option<Tech> {
        TREE[t as usize].after.filter(|a| self.level(*a) == 0)
    }
    /// Its name now. For a next form, the form that buying it brings, or the last one.
    pub fn name(&self, t: Tech) -> &'static str {
        let i = &TREE[t as usize];
        let next = (self.level(t) as usize + 1).min(AGES - 1);
        match i.form {
            Some(Form::Troop(k)) => name(k, next),
            Some(Form::Tower(k)) => tower_stats(k, next).name,
            None => i.name,
        }
    }

    pub fn save(&self) -> String {
        self.0.map(|n| n.to_string()).join(",")
    }
    /// Reads what `save` wrote. `old` is for the time of three ages, which are now the first, third and fifth.
    pub fn load(text: &str, old: bool) -> Option<Techs> {
        let mut techs = Techs::read(text)?;
        for i in TREE.iter().filter(|i| i.form.is_some()) {
            let level = &mut techs.0[i.tech as usize];
            *level = if old { *level * 2 } else { *level }.min(AGES as u32 - 1);
        }
        Some(techs)
    }
    /// Also reads the shorter list of the first version, where one tech lifted everything.
    fn read(text: &str) -> Option<Techs> {
        use Tech::*;
        let list: Vec<u32> = text.split(',').map(|n| n.parse().ok()).collect::<Option<_>>()?;
        let mut techs = Techs::default();
        if list.len() == TREE.len() {
            techs.0.copy_from_slice(&list);
            return Some(techs);
        }
        if list.len() == THREE_TROOPS {
            techs.0[..THREE_TROOPS].copy_from_slice(&list);
        } else if list.len() == OLD {
            let mut give = |to: &[Tech], n: u32| {
                for t in to {
                    let max = TREE[*t as usize].max;
                    techs.0[*t as usize] = if max > 0 { n.min(max) } else { n };
                }
            };
            give(&[FighterUp, ShooterUp, HeavyUp, SpearUp, BoulderUp, TarUp], list[0] + list[1]);
            give(&[FighterHit, ShooterHit, HeavyHit], list[2]);
            give(&[FighterHide, ShooterHide, HeavyHide], list[3]);
            give(&[SpearHit, BoulderHit, TarHit, StormHit], list[7]);
            if list[9] > 0 {
                give(&[StormUp], list[0] + list[1]);
            }
            let same = [
                (Barracks, 4), (Drills, 5), (Champions, 6), (QuickHands, 8), (Storm, 9), (Reach, 10), (Masons, 11), (Walls, 12),
                (Taxes, 13), (Repairs, 14), (Bounties, 15), (Thorns, 16), (Charm, 17), (Insurance, 18), (HighRollers, 19),
            ];
            for (t, i) in same {
                give(&[t], list[i]);
            }
        } else {
            return None;
        }
        // New troops start in the form that the first one of their type has.
        for (new, first) in
            [(ScoutUp, FighterUp), (GuardUp, FighterUp), (HealerUp, ShooterUp), (BomberUp, ShooterUp), (StrongUp, HeavyUp), (RamUp, HeavyUp)]
        {
            techs.0[new as usize] = techs.level(first);
        }
        Some(techs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_is_in_order_and_reachable() {
        for (i, info) in TREE.iter().enumerate() {
            assert_eq!(info.tech as usize, i);
            let shown = PAGES.iter().flat_map(|p| p.1).flat_map(|c| c.1).filter(|t| **t == info.tech).count();
            assert_eq!(shown, 1, "{:?}", info.tech);
            let mut at = info.after;
            for _ in 0..5 {
                at = at.and_then(|a| TREE[a as usize].after);
            }
            assert!(at.is_none(), "{:?} needs itself", info.tech);
        }
    }

    #[test]
    fn points_spent_lead_to_the_next_age() {
        let mut t = Techs::default();
        assert_eq!((t.age(), t.too_early(Tech::FighterUp)), (0, Some(1)));
        let mut paid = 0;
        while t.age() < AGES - 1 {
            paid += t.cost(Tech::Walls);
            t.0[Tech::Walls as usize] += 1;
            assert_eq!(t.spent(), paid);
        }
        assert!(paid >= AGE_POINTS[AGES - 1] && t.too_early(Tech::FighterUp).is_none());
    }

    #[test]
    fn old_saves_keep_what_was_learned() {
        let t = Techs::load("1,1,3,2,1,0,0,4,1,1,0,0,2,1,0,0,0,1,0,0", true).unwrap();
        assert_eq!((t.level(Tech::HeavyUp), t.level(Tech::StormUp), t.level(Tech::ShooterHit)), (4, 4, 3));
        assert_eq!((t.level(Tech::TarHit), t.level(Tech::Walls), t.level(Tech::Charm)), (4, 2, 1));
        assert_eq!(Techs::load(&t.save(), false), Some(t.clone()));
        // Before the newer troops there were 38 techs.
        let cut = t.save().split(',').take(38).collect::<Vec<_>>().join(",");
        assert_eq!(Techs::load(&cut, false), Some(t.clone()));
        assert!(t.level(Tech::RamUp) == 4 && t.age() >= 4);
        assert!(Techs::load("1,2", false).is_none());
    }
}
