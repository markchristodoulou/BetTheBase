//! The slot machine: symbols, odds and prizes.

use crate::units::{stats, Kind, AGE_COST, AGE_POWER};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Sym {
    Club,
    Bow,
    Beast,
    Coin,
    Meteor,
    Skull,
}
pub const SYMS: [Sym; 6] = [Sym::Club, Sym::Bow, Sym::Beast, Sym::Coin, Sym::Meteor, Sym::Skull];

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Outcome {
    Jackpot,
    ThreeClub,
    ThreeBow,
    ThreeBeast,
    ThreeMeteor,
    ThreeSkull,
    PairCoin,
    PairClub,
    PairBow,
    Nothing,
}

/// Every result the slot machine can give and its chance in percent, before any lucky charm.
const ODDS: [(Outcome, u32); 10] = [
    (Outcome::Jackpot, 2),
    (Outcome::ThreeBeast, 3),
    (Outcome::ThreeMeteor, 3),
    (Outcome::ThreeBow, 4),
    (Outcome::ThreeClub, 4),
    (Outcome::PairCoin, 8),
    (Outcome::PairBow, 5),
    (Outcome::PairClub, 11),
    (Outcome::ThreeSkull, 8),
    (Outcome::Nothing, 52),
];

/// The odds with `charm` levels of the Lucky charm tech. Even at its best the house keeps an edge.
pub fn odds(charm: u32) -> [(Outcome, u32); 10] {
    ODDS.map(|(o, p)| match o {
        Outcome::PairCoin => (o, p + charm),
        Outcome::PairClub => (o, p + charm),
        Outcome::Nothing => (o, p - 2 * charm),
        _ => (o, p),
    })
}

/// What three coins multiply the bet by. The casino's jackpot grows with every age.
pub fn jackpot(age: usize) -> f32 {
    8.0 + 0.5 * age as f32
}

/// The share of all bets that comes back over time, with prizes at shop prices.
pub fn payback(charm: u32, age: usize) -> f32 {
    0.815 + 0.0225 * charm as f32 + 0.02 * (jackpot(age) - jackpot(0))
}

/// The slot prizes are worked out for a bet of this size and grow or shrink with the real bet.
pub fn slot_unit(age: usize) -> f32 {
    20.0 * AGE_COST[age]
}
/// More free troops than this would only clog the path. The rest is paid in gold.
const TROOPS_MAX: usize = 12;
/// An air strike grows until the bet is this many slot units. The rest is paid in gold.
const STRIKE_MAX: f32 = 8.0;

pub struct Spin {
    pub t: f32,
    pub stops: [f32; 3],
    pub reels: [Sym; 3],
    pub outcome: Outcome,
    pub bet: f32,
    pub age: usize,
}

/// What a set of reels means. The slot machine must always agree with this.
pub fn read_reels(r: [Sym; 3]) -> Outcome {
    let count = |s: Sym| r.iter().filter(|x| **x == s).count();
    if r[0] == r[1] && r[1] == r[2] {
        return match r[0] {
            Sym::Coin => Outcome::Jackpot,
            Sym::Club => Outcome::ThreeClub,
            Sym::Bow => Outcome::ThreeBow,
            Sym::Beast => Outcome::ThreeBeast,
            Sym::Meteor => Outcome::ThreeMeteor,
            Sym::Skull => Outcome::ThreeSkull,
        };
    }
    match () {
        _ if count(Sym::Coin) == 2 => Outcome::PairCoin,
        _ if count(Sym::Club) == 2 => Outcome::PairClub,
        _ if count(Sym::Bow) == 2 => Outcome::PairBow,
        _ => Outcome::Nothing,
    }
}

#[derive(Default, Debug)]
pub struct Prize {
    pub gold: f32,
    pub troops: Option<(Kind, usize)>,
    pub hits: usize,
    pub hit_dmg: f32,
    /// Free troops for the enemy.
    pub foes: usize,
}

/// What a slot result pays for a bet of any size. Whatever cannot be paid in troops is paid in gold.
pub fn prize(o: Outcome, age: usize, bet: f32) -> Prize {
    let units = bet / slot_unit(age);
    let troops = |kind: Kind, each: f32| {
        let owed = units * each;
        let count = ((owed + 0.001) as usize).min(TROOPS_MAX);
        Prize {
            troops: (count > 0).then_some((kind, count)),
            gold: ((owed - count as f32) * stats(kind, age).cost).max(0.0),
            ..Default::default()
        }
    };
    let gold = |gold: f32| Prize { gold, ..Default::default() };
    match o {
        Outcome::Jackpot => gold(bet * jackpot(age)),
        Outcome::PairCoin => gold(bet * 1.5),
        Outcome::ThreeClub => troops(Kind::Melee, 3.0),
        Outcome::ThreeBow => troops(Kind::Ranged, 3.75),
        Outcome::ThreeBeast => troops(Kind::Heavy, 1.0),
        Outcome::PairClub => troops(Kind::Melee, 1.0),
        Outcome::PairBow => troops(Kind::Ranged, 1.25),
        Outcome::ThreeMeteor => {
            let power = units.min(STRIKE_MAX) * 7.0;
            let hits = (power.ceil() as usize).clamp(1, 20);
            Prize {
                hits,
                hit_dmg: 28.0 * AGE_POWER[age] * power / hits as f32,
                gold: (units - STRIKE_MAX).max(0.0) * slot_unit(age),
                ..Default::default()
            }
        }
        Outcome::ThreeSkull => Prize { foes: ((units * 2.0).round() as usize).clamp(1, TROOPS_MAX), ..Default::default() },
        Outcome::Nothing => Prize::default(),
    }
}

pub fn roll(charm: u32, rand: &mut impl FnMut() -> f32) -> Outcome {
    let mut r = rand() * 100.0;
    for (o, p) in odds(charm) {
        if r < p as f32 {
            return o;
        }
        r -= p as f32;
    }
    Outcome::Nothing
}

/// Reels that show result `o`.
pub fn reels_for(o: Outcome, rand: &mut impl FnMut() -> f32) -> [Sym; 3] {
    let mut pair = |s: Sym| {
        let others: Vec<Sym> = SYMS.into_iter().filter(|x| *x != s).collect();
        let mut r = [s; 3];
        r[(rand() * 3.0) as usize] = others[(rand() * 5.0) as usize];
        r
    };
    match o {
        Outcome::Jackpot => [Sym::Coin; 3],
        Outcome::ThreeClub => [Sym::Club; 3],
        Outcome::ThreeBow => [Sym::Bow; 3],
        Outcome::ThreeBeast => [Sym::Beast; 3],
        Outcome::ThreeMeteor => [Sym::Meteor; 3],
        Outcome::ThreeSkull => [Sym::Skull; 3],
        Outcome::PairCoin => pair(Sym::Coin),
        Outcome::PairClub => pair(Sym::Club),
        Outcome::PairBow => pair(Sym::Bow),
        Outcome::Nothing => loop {
            let r = [0; 3].map(|_| SYMS[(rand() * 6.0) as usize]);
            if read_reels(r) == Outcome::Nothing {
                break r;
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::AGES;

    #[test]
    fn reels_always_show_the_result_that_is_paid() {
        let mut seed = 7u32;
        let mut rand = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / (1u32 << 24) as f32
        };
        for i in 0..20_000 {
            let o = roll(i % 4, &mut rand);
            let r = reels_for(o, &mut rand);
            assert_eq!(read_reels(r), o, "{r:?}");
        }
    }

    /// Prizes at shop prices, leaving out the hits of a strike (their value depends on the fight).
    #[test]
    fn the_house_keeps_an_edge_at_every_bet_age_and_charm() {
        for charm in 0..=3 {
            assert_eq!(odds(charm).iter().map(|o| o.1).sum::<u32>(), 100);
            for age in 0..AGES {
                for bet in [1.0, 7.0, 20.0, 33.0, 60.0, 500.0, 25_000.0] {
                    let mut back = 0.0;
                    for (o, p) in odds(charm) {
                        let w = prize(o, age, bet);
                        let troops = w.troops.map_or(0.0, |(k, n)| stats(k, age).cost * n as f32);
                        back += p as f32 / 100.0 * (w.gold + troops);
                    }
                    let want = payback(charm, age);
                    let ratio = back / bet;
                    // Bets too big for one strike get the rest of it back as gold, at most 3%.
                    assert!(ratio > want - 0.002 && ratio < want + 0.031, "charm {charm} age {age} bet {bet}: {ratio}");
                    assert!(ratio < 1.0, "nobody may print gold between rounds");
                }
            }
        }
    }
}
