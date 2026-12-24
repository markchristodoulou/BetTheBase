//! Diamonds and what they buy. They stay when a run ends, so every run starts a little stronger.

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Perk {
    Purse,
    Learning,
    Fame,
    School,
    Veterans,
    Builders,
    Stones,
    Treasury,
}

pub struct Info {
    pub perk: Perk,
    pub name: &'static str,
    /// What one level gives.
    pub gives: &'static str,
    /// What each level adds, for those that multiply something.
    step: f32,
    /// Most levels, or 0 for endless.
    pub max: u32,
}
/// Gold for each level of the purse.
pub const PURSE: f32 = 40.0;

const fn p(perk: Perk, name: &'static str, gives: &'static str, step: f32, max: u32) -> Info {
    Info { perk, name, gives, step, max }
}
/// In the order of `Perk`. Saves store the levels in this order, so new ones go last.
pub const PERKS: [Info; 8] = [
    p(Perk::Purse, "Family purse", "Start each run with 40 more gold", 0.0, 10),
    p(Perk::Learning, "Old books", "Start each run with 1 more tech point", 0.0, 10),
    p(Perk::Fame, "Famous names", "Heroes start one level higher", 0.0, 5),
    p(Perk::School, "War school", "Troops train 8% faster", 0.08, 5),
    p(Perk::Veterans, "Veterans", "Troops get 10% more health and damage", 0.1, 0),
    p(Perk::Builders, "Master builders", "Towers do 10% more damage", 0.1, 0),
    p(Perk::Stones, "Old stones", "Your base gets 15% more health", 0.15, 0),
    p(Perk::Treasury, "Treasury", "Kills and rounds pay 5% more gold", 0.05, 10),
];

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Perks(pub [u32; PERKS.len()]);

impl Perks {
    pub fn level(&self, p: Perk) -> u32 {
        self.0[p as usize]
    }
    pub fn n(&self, p: Perk) -> f32 {
        self.level(p) as f32
    }
    /// What this perk multiplies its thing with.
    pub fn times(&self, p: Perk) -> f32 {
        1.0 + PERKS[p as usize].step * self.n(p)
    }
}

/// What a player owns outside any run.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Vault {
    pub gems: u32,
    pub perks: Perks,
}

impl Vault {
    /// Diamonds for the next level, or None when there is none.
    pub fn cost(&self, p: Perk) -> Option<u32> {
        let (level, max) = (self.perks.level(p), PERKS[p as usize].max);
        (max == 0 || level < max).then_some(level + 1)
    }
    pub fn can_buy(&self, p: Perk) -> bool {
        self.cost(p).is_some_and(|c| self.gems >= c)
    }
    pub fn buy(&mut self, p: Perk) -> bool {
        let Some(cost) = self.cost(p).filter(|c| self.gems >= *c) else { return false };
        self.gems -= cost;
        self.perks.0[p as usize] += 1;
        true
    }

    pub fn save(&self) -> String {
        format!("gems {}\nperks {}", self.gems, self.perks.0.map(|n| n.to_string()).join(","))
    }
    /// Reads what `save` wrote. Shorter lists come from before the newest perks.
    pub fn load(text: &str) -> Option<Vault> {
        let get = |key: &str| text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(' '));
        let mut v = Vault { gems: get("gems")?.trim().parse().ok()?, ..Vault::default() };
        for (to, level) in v.perks.0.iter_mut().zip(get("perks")?.split(',')) {
            *to = level.trim().parse::<u32>().ok()?.min(1000);
        }
        for (level, info) in v.perks.0.iter_mut().zip(&PERKS) {
            if info.max > 0 {
                *level = (*level).min(info.max);
            }
        }
        Some(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diamonds_buy_levels_that_stay() {
        assert!(PERKS.iter().enumerate().all(|(i, p)| p.perk as usize == i));
        let mut v = Vault { gems: 4, ..Vault::default() };
        // One, then two, then three.
        assert!(v.buy(Perk::Veterans) && v.buy(Perk::Veterans) && !v.buy(Perk::Veterans));
        assert_eq!((v.gems, v.perks.level(Perk::Veterans), v.cost(Perk::Veterans)), (1, 2, Some(3)));
        assert!((v.perks.times(Perk::Veterans) - 1.2).abs() < 1e-6);
        assert_eq!(Vault::load(&v.save()), Some(v.clone()));
        v.gems = 1000;
        while v.buy(Perk::Fame) {}
        assert_eq!((v.perks.level(Perk::Fame), v.cost(Perk::Fame)), (5, None));
        assert_eq!(Vault::load("gems 3\nperks 1,2").unwrap().perks.0[..3], [1, 2, 0]);
        assert!(Vault::load("").is_none() && Vault::load("gems x\nperks 1").is_none());
    }
}
