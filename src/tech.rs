//! The tech tree: what each tech does, costs and needs.
//! Every troop has a track of its own, so no single tech lifts everything. Towers are upgraded one by one on the map.

use crate::units::{class, name, Class, Kind, AGES, AGE_POINTS};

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
    // Towers
    Storm,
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
    /// The troop it lifts to its next form.
    pub form: Option<Kind>,
}

/// The pages of the tree, each with its columns. A column with no name is about the troop its first tech lifts.
pub const PAGES: [(&str, &[(&str, &[Tech])]); 5] = [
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
        "Castle and towers",
        &[
            ("Walls", &[Tech::Walls, Tech::IronGate, Tech::Repairs]),
            ("Wall archers", &[Tech::Archers, Tech::Volley]),
            ("Castle cannon", &[Tech::Cannon, Tech::Grapeshot]),
            ("At the gate", &[Tech::Oil, Tech::Thorns]),
            ("Towers", &[Tech::Storm, Tech::Masons]),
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
/// A step up for one troop in every age. Its name is the form it turns into.
const fn up(tech: Tech, form: Kind, cost: u32) -> Info {
    Info { tech, name: "", gives: "1.7x stronger, costs more gold", cost, step: 0, max: AGES as u32 - 1, after: None, form: Some(form) }
}

/// In the same order as `Tech`.
pub const TREE: [Info; 43] = [
    up(Tech::FighterUp, Kind::Melee, 2),
    t(Tech::FighterHit, "Sharp blades", "+20% fighter damage", 1, 1, 0, None),
    t(Tech::FighterHide, "Thick hides", "+20% fighter health", 1, 1, 0, Some(Tech::FighterHit)),
    t(Tech::Frenzy, "Frenzy", "Strikes 15% faster", 2, 1, 4, Some(Tech::FighterUp)),
    up(Tech::ShooterUp, Kind::Ranged, 2),
    t(Tech::ShooterHit, "Keen eyes", "+20% shooter damage", 1, 1, 0, None),
    t(Tech::ShooterHide, "Padded coats", "+20% shooter health", 1, 1, 0, Some(Tech::ShooterHit)),
    t(Tech::DoubleShot, "Double shot", "15% chance to shoot twice", 2, 1, 4, Some(Tech::ShooterUp)),
    up(Tech::HeavyUp, Kind::Heavy, 3),
    t(Tech::HeavyHit, "Heavy blows", "+20% heavy damage", 1, 1, 0, None),
    t(Tech::HeavyHide, "Armour", "+20% heavy health", 1, 1, 0, Some(Tech::HeavyHit)),
    t(Tech::Quake, "Quake", "Its blows reach 30% wider", 2, 1, 3, Some(Tech::HeavyUp)),
    t(Tech::Barracks, "Barracks", "+2 army places", 2, 1, 6, None),
    t(Tech::Drills, "Drills", "15% faster training", 2, 1, 4, Some(Tech::Barracks)),
    t(Tech::Champions, "Champions", "+8% chance of a giant troop", 3, 1, 5, Some(Tech::Drills)),
    t(Tech::Storm, "Lightning", "Unlocks the storm tower", 3, 0, 1, None),
    t(Tech::Masons, "Masons", "Towers and their upgrades, 8% cheaper", 2, 1, 5, None),
    t(Tech::Walls, "Thick walls", "+25% base health", 1, 1, 0, None),
    t(Tech::Taxes, "Taxes", "+25% gold after each round", 2, 1, 8, None),
    t(Tech::Repairs, "Repairs", "+3% healed after a round", 2, 1, 5, Some(Tech::Walls)),
    t(Tech::Bounties, "Bounties", "+10% gold per kill", 3, 2, 8, Some(Tech::Taxes)),
    t(Tech::Thorns, "Spiked walls", "Hurts whoever hits the base", 3, 1, 5, Some(Tech::Oil)),
    t(Tech::Charm, "Lucky charm", "Slots win 2% more often", 2, 2, 3, None),
    t(Tech::Insurance, "Insurance", "First lost bet each round back", 2, 2, 5, Some(Tech::Charm)),
    t(Tech::HighRollers, "High rollers", "+20% giants from slot wins", 3, 2, 4, Some(Tech::Insurance)),
    up(Tech::ScoutUp, Kind::Scout, 2),
    t(Tech::Dodge, "Light feet", "Dodges 10% more hits", 2, 1, 4, Some(Tech::ScoutUp)),
    up(Tech::GuardUp, Kind::Guard, 2),
    t(Tech::ThickShield, "Thick shield", "Takes 8% less damage", 2, 1, 4, Some(Tech::GuardUp)),
    up(Tech::HealerUp, Kind::Healer, 2),
    t(Tech::Herbs, "Strong herbs", "Heals 25% faster", 2, 1, 4, Some(Tech::HealerUp)),
    up(Tech::BomberUp, Kind::Bomber, 2),
    t(Tech::BigBombs, "Bigger bombs", "Bombs reach 20% wider", 2, 1, 4, Some(Tech::BomberUp)),
    up(Tech::StrongUp, Kind::Strong, 2),
    t(Tech::Crush, "Crushing blow", "10% chance of a triple blow", 2, 1, 4, Some(Tech::StrongUp)),
    up(Tech::RamUp, Kind::Ram, 2),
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
/// How many techs saves of version 1 had.
const OLD: usize = 20;
/// And how many there were before the player got six more troops, and while towers had techs of their own.
const THREE_TROOPS: usize = 38;
const TOWER_TECHS: usize = 56;
/// Those tower techs: place in the list, cost and step. Their points are given back.
const GONE: [(usize, u32, u32); 13] = [
    (15, 2, 1), (16, 1, 1), (17, 2, 1), (18, 2, 1), (19, 1, 1), (20, 2, 1), (21, 2, 1), (22, 1, 1), (23, 2, 1), (25, 3, 1), (26, 1, 1),
    (27, 2, 1), (28, 2, 2),
];
/// Points for `level` levels of a tech.
fn paid(cost: u32, step: u32, level: u32) -> u32 {
    cost * level + step * (level * level.saturating_sub(1) / 2)
}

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
        TREE.iter().zip(self.0).map(|(i, l)| paid(i.cost, i.step, l)).sum()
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
            Some(k) => name(k, next),
            None => i.name,
        }
    }

    pub fn save(&self) -> String {
        self.0.map(|n| n.to_string()).join(",")
    }
    /// Reads what `save` wrote, and says how many points come back for techs that are gone.
    /// `old` is for the time of three ages, which are now the first, third and fifth.
    pub fn load(text: &str, old: bool) -> Option<(Techs, u32)> {
        let (mut techs, back) = Techs::read(text)?;
        for i in TREE.iter().filter(|i| i.form.is_some()) {
            let level = &mut techs.0[i.tech as usize];
            *level = if old { *level * 2 } else { *level }.min(AGES as u32 - 1);
        }
        Some((techs, back))
    }
    /// Also reads the shorter list of the first version, where one tech lifted everything.
    fn read(text: &str) -> Option<(Techs, u32)> {
        use Tech::*;
        let list: Vec<u32> = text.split(',').map(|n| n.parse().ok()).collect::<Option<_>>()?;
        let mut techs = Techs::default();
        let mut back = 0;
        match list.len() {
            n if n == TREE.len() => {
                techs.0.copy_from_slice(&list);
                return Some((techs, 0));
            }
            THREE_TROOPS | TOWER_TECHS => {
                back = GONE.iter().map(|(i, cost, step)| paid(*cost, *step, list[*i])).sum();
                let kept = list.iter().enumerate().filter(|(i, _)| GONE.iter().all(|g| g.0 != *i));
                for (to, (_, level)) in techs.0.iter_mut().zip(kept) {
                    *to = *level;
                }
                if list.len() == TOWER_TECHS {
                    return Some((techs, back));
                }
            }
            OLD => {
                let mut give = |to: &[Tech], n: u32| {
                    for t in to {
                        let max = TREE[*t as usize].max;
                        techs.0[*t as usize] = if max > 0 { n.min(max) } else { n };
                    }
                };
                give(&[FighterUp, ShooterUp, HeavyUp], list[0] + list[1]);
                give(&[FighterHit, ShooterHit, HeavyHit], list[2]);
                give(&[FighterHide, ShooterHide, HeavyHide], list[3]);
                let same = [
                    (Barracks, 4), (Drills, 5), (Champions, 6), (Storm, 9), (Masons, 11), (Walls, 12), (Taxes, 13), (Repairs, 14),
                    (Bounties, 15), (Thorns, 16), (Charm, 17), (Insurance, 18), (HighRollers, 19),
                ];
                for (t, i) in same {
                    give(&[t], list[i]);
                }
                for (i, cost, step) in [(7, 1, 1), (8, 2, 1), (10, 2, 2)] {
                    back += paid(cost, step, list[i]);
                }
            }
            _ => return None,
        }
        // New troops start in the form that the first one of their type has.
        for (new, first) in
            [(ScoutUp, FighterUp), (GuardUp, FighterUp), (HealerUp, ShooterUp), (BomberUp, ShooterUp), (StrongUp, HeavyUp), (RamUp, HeavyUp)]
        {
            techs.0[new as usize] = techs.level(first);
        }
        Some((techs, back))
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
        let (t, back) = Techs::load("1,1,3,2,1,0,0,4,1,1,0,0,2,1,0,0,0,1,0,0", true).unwrap();
        assert_eq!((t.level(Tech::HeavyUp), t.level(Tech::Storm), t.level(Tech::ShooterHit)), (4, 1, 3));
        assert_eq!((t.level(Tech::RamUp), t.level(Tech::Walls), t.level(Tech::Charm), back), (4, 2, 1, 12));
        assert_eq!(Techs::load(&t.save(), false), Some((t.clone(), 0)));
        // The longer lists still had tower techs, whose points come back.
        let mut list = vec![0; 56];
        (list[0], list[15], list[16], list[24], list[29], list[30], list[38], list[55]) = (1, 2, 3, 1, 2, 4, 3, 1);
        let text = |l: &[u32]| l.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(",");
        let (t, back) = Techs::load(&text(&list), false).unwrap();
        assert_eq!([Tech::FighterUp, Tech::Storm, Tech::Masons, Tech::Walls, Tech::ScoutUp, Tech::Oil].map(|x| t.level(x)), [1, 1, 2, 4, 3, 1]);
        assert_eq!((back, t.0.iter().sum::<u32>()), (5 + 6, 12));
        let (t, _) = Techs::load(&text(&list[..38]), false).unwrap();
        assert_eq!((t.level(Tech::Walls), t.level(Tech::GuardUp)), (4, 1));
        assert!(Techs::load("1,2", false).is_none());
    }
}
