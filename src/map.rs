//! The battlefield: a winding path between the two bases, and where towers may stand.
//! Troops only know how far along the path they are. This file turns that into a place.

use std::sync::LazyLock;

pub const MIDDLE: f32 = 640.0;
/// Half the width of the wild land in the middle: 30 percent of the field in all.
const WILD_HALF: f32 = 192.0;
/// Where the wild land begins on the player's side (-1) or the enemy's (1). It wanders like the edge of a forest.
pub fn wild_edge(y: f32, side: f32) -> f32 {
    let k = if side < 0.0 { 0.7 } else { 3.1 };
    MIDDLE + side * WILD_HALF + (y * 0.029 + k).sin() * 13.0 + (y * 0.083 + k * 2.0).sin() * 6.0
}
pub const PATH_HALF: f32 = 21.0;
const TOWER_HALF: f32 = 15.0;

/// The left half of the path. The right half mirrors it.
const BENDS: [(f32, f32); 14] = [
    (82.0, 290.0),
    (108.0, 380.0),
    (184.0, 428.0),
    (256.0, 372.0),
    (264.0, 240.0),
    (286.0, 116.0),
    (356.0, 68.0),
    (424.0, 122.0),
    (424.0, 250.0),
    (440.0, 380.0),
    (506.0, 430.0),
    (562.0, 366.0),
    (574.0, 250.0),
    (640.0, 205.0),
];

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Prop {
    Tree,
    Rock,
    Pond,
    Bush,
    Flowers,
}
/// What is in the way on the left half: kind, x, y, size. The right half mirrors it.
const LEFT: [(Prop, f32, f32, f32); 5] = [
    (Prop::Tree, 206.0, 128.0, 21.0),
    (Prop::Tree, 168.0, 172.0, 17.0),
    (Prop::Rock, 200.0, 345.0, 15.0),
    (Prop::Pond, 344.0, 396.0, 27.0),
    (Prop::Rock, 342.0, 146.0, 13.0),
];
pub static PROPS: LazyLock<Vec<(Prop, f32, f32, f32)>> =
    LazyLock::new(|| LEFT.iter().flat_map(|p| [*p, (p.0, 2.0 * MIDDLE - p.1, p.2, p.3)]).collect());

/// What grows in the wild land. Only for show, and never in the way of the path or the river.
pub static WILD: LazyLock<Vec<(Prop, f32, f32, f32)>> = LazyLock::new(|| {
    let mut seed = 9u32;
    let mut rand = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / (1u32 << 24) as f32
    };
    let mut out: Vec<(Prop, f32, f32, f32)> = vec![];
    // Trees first, then smaller things in the gaps between them.
    for (prop, tries, small, big) in
        [(Prop::Tree, 2400, 15.0, 24.0), (Prop::Rock, 120, 9.0, 14.0), (Prop::Bush, 1000, 8.0, 13.0), (Prop::Flowers, 520, 7.0, 9.0)]
    {
        for _ in 0..tries {
            let y = -420.0 + rand() * 862.0;
            let size = small + (big - small) * rand();
            let (l, r) = (wild_edge(y, -1.0) + size * 0.5, wild_edge(y, 1.0) - size * 0.5);
            let x = l + (r - l) * rand();
            // Its foot and its top both have to leave the path clear.
            let tall = if prop == Prop::Tree { size * 1.7 } else { 0.0 };
            let clear = |half: f32, at: (f32, f32)| PATH.iter().all(|q| dist(at, *q) > half + PATH_HALF);
            let room = |o: &(Prop, f32, f32, f32)| (o.1 - x).hypot((o.2 - y) * 1.3) > (o.3 + size) * 0.85;
            if (x - river(y)).abs() > RIVER_HALF + 6.0 + size * 0.7
                && clear(size * 0.8 + 5.0, (x, y))
                && clear(size + 3.0, (x, y - tall))
                && out.iter().all(room)
            {
                out.push((prop, x, y, size));
            }
        }
    }
    out
});

/// A river splits the field. The path crosses it on a bridge.
pub const RIVER_HALF: f32 = 23.0;
pub fn river(y: f32) -> f32 {
    MIDDLE + (y * 0.018 + 1.2).sin() * 15.0
}

const GAP: f32 = 4.0;

/// Points along the path, `GAP` apart.
pub static PATH: LazyLock<Vec<(f32, f32)>> = LazyLock::new(|| {
    let mut knots = BENDS.to_vec();
    knots.extend(BENDS.iter().rev().skip(1).map(|p| (2.0 * MIDDLE - p.0, p.1)));
    let knot = |i: i32| knots[i.clamp(0, knots.len() as i32 - 1) as usize];
    let mut out = vec![knots[0]];
    let (mut last, mut walked) = (knots[0], 0.0);
    for i in 0..knots.len() as i32 - 1 {
        let (a, b, c, d) = (knot(i - 1), knot(i), knot(i + 1), knot(i + 2));
        for n in 1..=400 {
            let t = n as f32 / 400.0;
            // Catmull-Rom: a smooth curve through every bend.
            let f = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)
            };
            let p = (f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1));
            walked += dist(p, last);
            last = p;
            if walked >= GAP {
                walked -= GAP;
                out.push(p);
            }
        }
    }
    out
});

pub fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

pub fn length() -> f32 {
    (PATH.len() - 1) as f32 * GAP
}

/// The place `along` the path, measured from the player's door.
pub fn at(along: f32) -> (f32, f32) {
    let k = (along / GAP).clamp(0.0, (PATH.len() - 1) as f32);
    let i = (k as usize).min(PATH.len() - 2);
    let (a, b, t) = (PATH[i], PATH[i + 1], k - i as f32);
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

/// How far the land goes on past the edges of the map, for windows of other shapes.
pub const BEYOND: f32 = 430.0;

/// Whether a tower can stand here: anywhere but on the path, in water or on a castle. Trees and rocks make way.
pub fn buildable(p: (f32, f32)) -> bool {
    let in_field = (-BEYOND..2.0 * MIDDLE + BEYOND).contains(&p.0) && (-BEYOND..440.0).contains(&p.1);
    let from_edge = p.0.min(2.0 * MIDDLE - p.0);
    let on_base = from_edge < 136.0 && (165.0..312.0).contains(&p.1);
    in_field
        && !on_base
        && (p.0 - river(p.1)).abs() > RIVER_HALF + TOWER_HALF
        && PROPS.iter().all(|q| q.0 != Prop::Pond || dist(p, (q.1, q.2)) > q.3 + TOWER_HALF)
        && PATH.iter().all(|q| dist(p, *q) > PATH_HALF + TOWER_HALF)
}
/// Whether something growing at `plant` would hide or touch a tower.
pub fn hides(plant: (f32, f32), size: f32, tower: (f32, f32)) -> bool {
    let (dx, dy) = ((plant.0 - tower.0).abs(), plant.1 - tower.1);
    dx < size * 0.8 + 12.0 && dy > -12.0 && dy < size * 1.8 + 12.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_path_is_smooth_and_fair() {
        println!("path length {}", length());
        for w in PATH.windows(2) {
            assert!(dist(w[0], w[1]) < GAP * 1.5);
        }
        let mid = at(length() / 2.0);
        assert!((mid.0 - MIDDLE).abs() < 6.0, "{mid:?}");
    }

    #[test]
    fn towers_fit_anywhere_dry_beside_the_path() {
        assert!(!buildable(at(500.0)), "on the path");
        assert!(!buildable((river(60.0), 60.0)), "in the river");
        assert!(!buildable((60.0, 240.0)) && !buildable((1220.0, 240.0)), "on a castle");
        for spot in [(345.0, 230.0), (200.0, 230.0), (500.0, 230.0), (900.0, 220.0), (206.0, 128.0), (-90.0, 60.0), (1000.0, -60.0)] {
            assert!(buildable(spot), "{spot:?}");
        }
        let wide = (0..440).map(|y| wild_edge(y as f32, 1.0) - wild_edge(y as f32, -1.0)).sum::<f32>() / 440.0;
        assert!((wide / (2.0 * MIDDLE) - 0.3).abs() < 0.01, "{wide}");
        // The path climbs most of the field, which ends at 466.
        let ys = || PATH.iter().map(|p| p.1);
        assert!(ys().fold(0.0, f32::max) - ys().fold(999.0, f32::min) > 360.0);
    }
}
