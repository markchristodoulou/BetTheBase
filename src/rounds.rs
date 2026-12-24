//! What each round sends, and how much stronger it gets. Rounds never run out.

use crate::units::{base_cost, class, Class, Kind, CLASSES, ENEMIES};

/// Health and damage of round `r` compared with round 1.
pub fn power(r: u32) -> f32 {
    GROWTH.powi(r as i32 - 1)
}
const GROWTH: f32 = 1.038;
/// Gold for a kill compared with round 1.
pub fn wealth(r: u32) -> f32 {
    1.016f32.powi(r as i32 - 1)
}
/// Rounds used to be this many times as long, with as much more in each. Old saves are read with it.
pub const SPLIT: f32 = 5.4;
/// Enemies walk faster every round, up to double speed.
pub fn haste(r: u32) -> f32 {
    (1.0 + 0.004 * (r - 1) as f32).min(2.0)
}
/// Part of its full strength that a Warlord has in round `r`. The first ones are still young.
pub fn boss(r: u32) -> f32 {
    (0.3 + r as f32 / 120.0).min(1.0)
}
/// Which age round `r`'s enemies dress in.
pub fn look(r: u32) -> usize {
    match r {
        0..=14 => 0,
        15..=31 => 1,
        32..=49 => 2,
        50..=69 => 3,
        70..=89 => 4,
        _ => 5,
    }
}
/// The round each enemy first shows up in.
pub fn unlocks(kind: Kind) -> u32 {
    match kind {
        Kind::Melee => 1,
        Kind::Ranged => 3,
        Kind::Runner => 6,
        Kind::Heavy => 13,
        Kind::Brute => 18,
        Kind::Balloon => 26,
        Kind::Boss => 10,
        Kind::Shaman => 34,
        _ => u32::MAX,
    }
}
/// The round each troop of the player's can be trained from.
pub fn joins(kind: Kind) -> u32 {
    match kind {
        Kind::Guard => 3,
        Kind::Healer => 5,
        Kind::Bomber => 8,
        Kind::Strong => 11,
        Kind::Ram => 14,
        _ => 1,
    }
}
/// An enemy's type in round `r`. Every Warlord is of another type than the last.
pub fn class_of(kind: Kind, r: u32) -> Option<Class> {
    class(kind).or(Some(CLASSES[(r / 10) as usize % 3]))
}
/// Health of the enemy base in round `r`.
pub fn gate(r: u32) -> f32 {
    450.0 * power(r) * (1.0 + 0.008 * (r - 1) as f32)
}

/// The enemies of round `r` in marching order.
pub fn wave(r: u32, mut rand: impl FnMut() -> f32) -> Vec<Kind> {
    let mut out = vec![];
    let mut budget = 45.0 + 4.6 * r as f32;
    if r % 10 == 0 {
        out.extend(std::iter::repeat_n(Kind::Boss, (1 + r / 60).min(4) as usize));
        budget *= 0.6;
    }
    // A new enemy gets a round to show off in.
    if let Some(new) = ENEMIES.into_iter().find(|k| unlocks(*k) == r && *k != Kind::Boss) {
        for _ in 0..2 {
            out.push(new);
            budget -= base_cost(new);
        }
    }
    let known: Vec<Kind> = ENEMIES.into_iter().filter(|k| unlocks(*k) <= r && *k != Kind::Boss).collect();
    // Each round leans on two or three kinds, so rounds feel different from each other.
    // The first ones always include clubbers. Later any type can lead, so the best answer changes.
    let mut team = if r < 9 { vec![Kind::Melee] } else { vec![] };
    while team.len() < 3 {
        team.push(known[(rand() * known.len() as f32) as usize]);
    }
    let shamans = |out: &Vec<Kind>| out.iter().filter(|k| **k == Kind::Shaman).count();
    while budget > 0.0 {
        // The first of the team leads: about two in three are of its kind.
        let k = if rand() < 0.5 { team[0] } else { team[(rand() * team.len() as f32) as usize] };
        let k = if k == Kind::Shaman && shamans(&out) >= 3 { Kind::Melee } else { k };
        out.push(k);
        budget -= base_cost(k);
    }
    // Shuffle, then let any boss walk in the middle.
    for i in (1..out.len()).rev() {
        out.swap(i, (rand() * (i + 1) as f32) as usize);
    }
    out
}

/// Seconds between enemies.
pub fn gap(r: u32, count: usize) -> f32 {
    ((4.0 + r as f32 * 0.14).min(24.0) / count.max(1) as f32).clamp(0.3, 1.6)
}

/// Tech points for clearing round `r`. Boss rounds pay more.
pub fn points(r: u32) -> u32 {
    if r % 10 == 0 { 3 } else { 1 }
}
/// Gold for clearing round `r`. Together with the bounties this is all there is, apart from the casino.
pub fn purse(r: u32) -> f32 {
    ((34.0 + 1.0 * r as f32) * wealth(r)).round()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waves_grow_and_introduce_enemies_on_time() {
        let mut seed = 7u32;
        let mut rand = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / (1u32 << 24) as f32
        };
        for r in 1..=200 {
            let w = wave(r, &mut rand);
            assert!(!w.is_empty() && w.len() < 700, "round {r}: {}", w.len());
            assert!(w.iter().all(|k| unlocks(*k) <= r));
            assert_eq!(w.contains(&Kind::Boss), r % 10 == 0);
            for k in ENEMIES {
                assert!(unlocks(k) != r || w.contains(&k), "{k:?} missing from round {r}");
            }
            assert!(power(r + 1) > power(r));
        }
    }
}
