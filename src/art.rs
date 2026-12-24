//! All the pictures, built from simple outlined shapes. Nothing here changes the game.

use macroquad::prelude::*;
use sim::cards::{is_red, WHEEL};
use sim::{map, Class, Kind, Side, Sym, TowerKind};

pub const fn rgb(h: u32) -> Color {
    Color::new(((h >> 16) & 255) as f32 / 255.0, ((h >> 8) & 255) as f32 / 255.0, (h & 255) as f32 / 255.0, 1.0)
}
pub fn fade(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t)
}

pub const INK: Color = rgb(0x2a1218);
pub const CREAM: Color = rgb(0xfbeccb);
pub const GOLD: Color = rgb(0xf4b833);
pub const BRASS: Color = rgb(0xc98a2b);
pub const FELT: Color = rgb(0x5a1428);
pub const RED: Color = rgb(0xd8392f);
const SKIN: Color = rgb(0xe8a878);
const HAIR: Color = rgb(0x5b3320);
const WOOD: Color = rgb(0x9a6236);
const STEEL: Color = rgb(0xb9c3c9);
const BONE: Color = rgb(0xf5ead0);
const FUR: Color = rgb(0x9c5a35);
const STONE: Color = rgb(0x8d8078);

pub fn team(side: Side) -> Color {
    if side == Side::Player { rgb(0x2a9d9a) } else { rgb(0xcf3f34) }
}

enum Part {
    Cap(Vec2, Vec2, f32, Color),
    Poly(Vec<Vec2>, Color),
}

/// A character made of parts. Outlines are drawn under all the fills, like a sticker.
/// Local coordinates have y pointing up, feet at 0, facing right.
pub struct Fig {
    at: Vec2,
    dir: f32,
    s: f32,
    parts: Vec<Part>,
}

impl Fig {
    pub fn new(x: f32, y: f32, dir: f32, s: f32) -> Fig {
        Fig { at: vec2(x, y), dir, s, parts: vec![] }
    }
    /// A small figure with a beam under it, for things that hang on the castle wall.
    pub fn beam(x: f32, y: f32) -> Fig {
        let mut f = Fig::new(x, y, 1.0, 0.5);
        f.cap((-26.0, -3.0), (16.0, -3.0), 3.5, WOOD);
        f.cap((-24.0, -20.0), (4.0, -4.0), 2.5, WOOD);
        f
    }
    fn p(&self, x: f32, y: f32) -> Vec2 {
        self.at + vec2(x * self.dir, -y) * self.s
    }
    fn cap(&mut self, a: (f32, f32), b: (f32, f32), r: f32, c: Color) {
        self.parts.push(Part::Cap(self.p(a.0, a.1), self.p(b.0, b.1), r * self.s, c));
    }
    fn dot(&mut self, x: f32, y: f32, r: f32, c: Color) {
        self.cap((x, y), (x, y), r, c);
    }
    fn poly(&mut self, pts: &[(f32, f32)], c: Color) {
        let v = pts.iter().map(|p| self.p(p.0, p.1)).collect();
        self.parts.push(Part::Poly(v, c));
    }
    /// Only the outline, filled in, for enemies nobody has met yet.
    pub fn shadow(mut self) {
        for part in &mut self.parts {
            match part {
                Part::Cap(.., c) | Part::Poly(_, c) => *c = INK,
            }
        }
        self.draw(0.0, false);
    }
    /// `flash` turns the figure white; `alpha` below 1 greys it out for disabled buttons.
    pub fn draw(self, flash: f32, dim: bool) {
        let o = (1.8 * self.s).clamp(1.5, 3.5);
        for part in &self.parts {
            match part {
                Part::Cap(a, b, r, _) => capsule(*a, *b, r + o, INK),
                Part::Poly(v, _) => {
                    for i in 0..v.len() {
                        capsule(v[i], v[(i + 1) % v.len()], o, INK);
                    }
                }
            }
        }
        let tone = |c: Color| {
            let c = mix(c, WHITE, flash * 0.8);
            if dim { mix(c, rgb(0x9b8a78), 0.6) } else { c }
        };
        for part in &self.parts {
            match part {
                Part::Cap(a, b, r, c) => capsule(*a, *b, *r, tone(*c)),
                Part::Poly(v, c) => {
                    for i in 1..v.len() - 1 {
                        draw_triangle(v[0], v[i], v[i + 1], tone(*c));
                    }
                }
            }
        }
    }

    // ---- People ----

    fn legs(&mut self, walk: f32, c: Color) {
        let a = (walk * 0.16).sin() * 7.0;
        self.cap((-4.0, 16.0), (-4.0 + a, 3.0), 3.6, c);
        self.cap((4.0, 16.0), (4.0 - a, 3.0), 3.6, c);
    }
    fn face(&mut self, x: f32, y: f32, c: Color) {
        self.dot(x, y, 9.5, c);
    }
    fn eye(&mut self, x: f32, y: f32) {
        // Drawn as a poly-free capsule with no visible outline because it is ink on ink.
        self.cap((x, y - 1.2), (x, y + 1.2), 1.3, INK);
    }

    /// Olive clothes tinted with the team colour, for the modern age.
    fn drab(cloth: Color) -> Color {
        mix(rgb(0x6b7345), cloth, 0.35)
    }
    fn helmet(&mut self, x: f32, y: f32, cloth: Color) {
        self.poly(&[(x - 11.0, y), (x - 9.0, y + 9.0), (x, y + 13.0), (x + 9.0, y + 9.0), (x + 12.0, y)], Fig::drab(cloth));
        self.cap((x - 10.0, y + 1.0), (x + 12.0, y + 1.0), 1.4, cloth);
    }

    fn trooper(&mut self, cloth: Color, walk: f32, swing: f32) {
        let kick = if swing > 0.0 { (1.0 - (swing - 0.5).abs() * 2.0) * 8.0 } else { 0.0 };
        self.legs(walk, mix(Fig::drab(cloth), INK, 0.3));
        self.cap((-9.0, 20.0), (-9.0, 28.0), 5.0, mix(Fig::drab(cloth), INK, 0.35));
        self.cap((0.0, 18.0), (0.0, 28.0), 9.0, Fig::drab(cloth));
        self.cap((-6.0, 18.0), (7.0, 18.0), 1.8, cloth);
        self.face(2.0, 41.0, SKIN);
        self.eye(7.0, 41.0);
        self.helmet(1.0, 44.0, cloth);
        self.cap((-4.0 + kick, 24.0), (16.0 + kick, 28.0), 2.6, WOOD);
        self.cap((14.0 + kick, 27.5), (28.0 + kick, 30.5), 1.6, STEEL);
        self.cap((1.0, 28.0), (9.0 + kick, 26.0), 3.4, mix(Fig::drab(cloth), INK, 0.15));
    }
    fn rifleman(&mut self, cloth: Color, walk: f32, swing: f32) {
        let k = -5.0 * swing;
        self.legs(walk, mix(Fig::drab(cloth), INK, 0.3));
        self.cap((0.0, 18.0), (0.0, 28.0), 8.0, Fig::drab(cloth));
        self.face(1.0, 41.0, SKIN);
        self.eye(6.0, 40.5);
        // A beret, so he reads apart from the troopers.
        self.cap((-7.0, 48.0), (6.0, 50.0), 4.5, cloth);
        self.dot(4.0, 51.0, 1.6, GOLD);
        self.cap((-6.0 + k, 30.0), (6.0 + k, 33.0), 3.0, WOOD);
        self.cap((6.0 + k, 33.0), (32.0 + k, 34.0), 1.7, rgb(0x5d5864));
        self.cap((8.0 + k, 38.0), (15.0 + k, 38.0), 1.6, rgb(0x5d5864));
        self.cap((1.0, 27.0), (11.0 + k, 31.0), 3.2, mix(Fig::drab(cloth), INK, 0.15));
        if swing > 0.75 {
            self.poly(&[(33.0 + k, 34.0), (39.0 + k, 40.0), (47.0 + k, 34.0), (39.0 + k, 28.0)], GOLD);
        }
    }
    fn tank(&mut self, cloth: Color, walk: f32, swing: f32) {
        let body = Fig::drab(cloth);
        let k = -8.0 * swing;
        self.cap((-28.0, 11.0), (28.0, 11.0), 11.0, rgb(0x4a4650));
        for i in 0..4 {
            let x = -24.0 + i as f32 * 16.0;
            self.dot(x, 11.0, 6.0, STEEL);
            let a = walk * 0.12 + i as f32;
            self.dot(x + 3.0 * a.cos(), 11.0 + 3.0 * a.sin(), 1.5, INK);
        }
        self.poly(&[(-36.0, 20.0), (38.0, 20.0), (30.0, 36.0), (-32.0, 36.0)], body);
        self.cap((8.0 + k, 46.0), (52.0 + k, 50.0), 3.6, mix(body, INK, 0.25));
        self.cap((50.0 + k, 50.0), (55.0 + k, 50.5), 5.0, mix(body, INK, 0.25));
        self.poly(&[(-18.0, 35.0), (18.0, 35.0), (13.0, 56.0), (-14.0, 56.0)], body);
        self.cap((-8.0, 58.0), (4.0, 58.0), 3.0, mix(body, INK, 0.2));
        self.dot(-3.0, 45.0, 5.5, cloth);
        self.dot(-3.0, 45.0, 2.4, GOLD);
        if swing > 0.8 {
            self.poly(&[(56.0 + k, 51.0), (64.0 + k, 60.0), (76.0 + k, 51.0), (64.0 + k, 42.0)], GOLD);
        }
    }

    // ---- The player's later troops ----

    /// How far a thrust reaches, from 0 to 1 and back.
    fn thrust(swing: f32) -> f32 {
        if swing > 0.0 { (1.0 - (swing - 0.5).abs() * 2.0).max(0.0) } else { 0.0 }
    }

    /// Runs bent forward with a short spear, dagger or carbine.
    fn scout(&mut self, age: usize, cloth: Color, walk: f32, swing: f32) {
        let g = (walk * 0.17).sin() * 12.0;
        let trousers = [SKIN, rgb(0x4d5a3c), mix(Fig::drab(cloth), INK, 0.3)][age];
        self.cap((-2.0, 17.0), (-4.0 + g, 4.0), 3.4, trousers);
        self.cap((1.0, 17.0), (1.0 - g, 4.0), 3.4, trousers);
        self.cap((-1.0, 19.0), (4.0, 28.0), 7.0, if age == 2 { Fig::drab(cloth) } else { cloth });
        self.face(8.0, 40.0, SKIN);
        match age {
            0 => {
                // A headband with two tall feathers
                self.cap((-2.0, 50.0), (-10.0, 62.0), 2.2, BONE);
                self.cap((2.0, 50.0), (-2.0, 65.0), 2.2, GOLD);
                self.cap((0.0, 46.0), (7.0, 49.0), 4.0, HAIR);
                self.cap((-1.0, 44.0), (16.0, 45.0), 1.6, cloth);
            }
            1 => self.poly(&[(-8.0, 28.0), (-4.0, 46.0), (6.0, 54.0), (17.0, 45.0), (9.0, 45.0), (3.0, 30.0)], rgb(0x4d5a3c)),
            _ => {
                self.cap((0.0, 46.0), (14.0, 47.0), 4.5, INK);
                self.cap((0.0, 45.0), (-9.0, 41.0), 1.8, cloth);
            }
        }
        self.eye(13.0, 40.5);
        let hand = (13.0 + Fig::thrust(swing) * 10.0, 25.0);
        self.cap((3.0, 28.0), hand, 2.8, if age == 0 { SKIN } else { mix(cloth, INK, 0.2) });
        match age {
            0 => {
                self.cap((hand.0 - 10.0, hand.1 - 3.0), (hand.0 + 14.0, hand.1 + 4.0), 1.5, WOOD);
                self.poly(&[(hand.0 + 13.0, hand.1 + 7.0), (hand.0 + 22.0, hand.1 + 6.0), (hand.0 + 15.0, hand.1 + 1.0)], STONE);
            }
            1 => self.cap(hand, (hand.0 + 14.0, hand.1 + 5.0), 1.8, rgb(0xe4eaec)),
            _ => {
                self.cap((hand.0 - 6.0, hand.1), (hand.0 + 6.0, hand.1 + 3.0), 2.6, rgb(0x5d5864));
                self.cap((hand.0 + 6.0, hand.1 + 3.0), (hand.0 + 14.0, hand.1 + 5.0), 1.4, STEEL);
            }
        }
    }
    /// Mostly shield, with a face looking over it.
    fn guard(&mut self, age: usize, cloth: Color, walk: f32, swing: f32) {
        let p = Fig::thrust(swing) * 8.0;
        let coat = [rgb(0x9c6b45), cloth, rgb(0x3a4658)][age];
        self.legs(walk, if age == 0 { SKIN } else { mix(coat, INK, 0.3) });
        self.cap((-3.0, 18.0), (-2.0, 30.0), 10.0, coat);
        self.face(0.0, 45.0, SKIN);
        match age {
            0 => {
                self.cap((-7.0, 50.0), (3.0, 54.0), 5.0, HAIR);
                self.cap((-9.0, 42.0), (-8.0, 50.0), 3.5, HAIR);
            }
            1 => {
                self.poly(&[(-11.0, 43.0), (-10.0, 53.0), (-1.0, 58.0), (8.0, 53.0), (10.0, 47.0)], STEEL);
                self.cap((-2.0, 58.0), (-9.0, 62.0), 2.4, cloth);
            }
            _ => {
                self.poly(&[(-11.0, 42.0), (-10.0, 53.0), (0.0, 58.0), (9.0, 53.0), (11.0, 46.0)], rgb(0x2f3b4c));
                self.cap((-10.0, 48.0), (9.0, 48.0), 1.6, cloth);
            }
        }
        self.eye(5.0, 44.5);
        // The weapon shows behind the shield.
        self.cap((-8.0 + p, 24.0), (26.0 + p, 34.0), 1.8, if age == 2 { INK } else { WOOD });
        if age < 2 {
            self.poly(&[(25.0 + p, 38.0), (35.0 + p, 37.0), (28.0 + p, 30.0)], [STONE, STEEL][age]);
        }
        let x = 11.0 + p * 0.5;
        match age {
            0 => {
                self.cap((x, 16.0), (x, 34.0), 10.0, WOOD);
                self.cap((x, 12.0), (x, 38.0), 3.0, mix(WOOD, WHITE, 0.25));
                self.dot(x, 25.0, 4.0, cloth);
            }
            1 => {
                self.poly(&[(x - 10.0, 42.0), (x + 10.0, 42.0), (x + 10.0, 20.0), (x, 5.0), (x - 10.0, 20.0)], STEEL);
                self.poly(&[(x - 5.0, 37.0), (x + 5.0, 37.0), (x + 5.0, 22.0), (x, 13.0), (x - 5.0, 22.0)], cloth);
            }
            _ => {
                self.poly(&[(x - 8.0, 4.0), (x + 8.0, 4.0), (x + 9.0, 50.0), (x - 9.0, 50.0)], rgb(0xa9d3e2));
                self.cap((x - 5.0, 24.0), (x + 5.0, 24.0), 3.0, rgb(0x2f3b4c));
            }
        }
    }
    /// A staff or a bag with a green plus, and hands that glow when they help.
    fn healer(&mut self, age: usize, cloth: Color, walk: f32, swing: f32) {
        let (robe, green) = ([rgb(0x6f9a4a), rgb(0x7a5638), rgb(0xf0f0ea)][age], rgb(0x3fbf74));
        if age == 2 {
            self.legs(walk, mix(Fig::drab(cloth), INK, 0.25));
            self.cap((0.0, 18.0), (0.0, 28.0), 8.5, robe);
            self.cap((-7.0, 28.0), (7.0, 17.0), 1.4, cloth);
        } else {
            self.legs(walk, SKIN);
            self.poly(&[(-11.0, 7.0), (11.0, 7.0), (6.0, 35.0), (-6.0, 35.0)], robe);
            self.cap((-7.0, 20.0), (7.0, 20.0), 1.8, cloth);
        }
        self.face(1.0, 43.0, SKIN);
        match age {
            0 => {
                // Long grey hair with a wreath of leaves
                self.cap((-6.0, 34.0), (-6.0, 48.0), 4.0, rgb(0xd8d2c4));
                for x in [-8.0, -2.0, 4.0, 10.0] {
                    self.dot(x, 52.0 - (x - 1.0).abs() * 0.3, 3.4, green);
                }
            }
            1 => {
                self.cap((-8.0, 46.0), (-6.0, 50.0), 3.2, HAIR);
                self.cap((-6.0, 49.0), (8.0, 49.0), 1.8, HAIR);
                self.cap((-6.0, 34.0), (6.0, 34.0), 4.0, mix(robe, INK, 0.2));
            }
            _ => self.helmet(0.0, 46.0, WHITE),
        }
        self.eye(6.0, 43.0);
        let up = 7.0 * swing;
        let plus = |f: &mut Fig, x: f32, y: f32, k: f32| {
            f.cap((x - 4.0 * k, y), (x + 4.0 * k, y), 1.7 * k, green);
            f.cap((x, y - 4.0 * k), (x, y + 4.0 * k), 1.7 * k, green);
        };
        if age == 2 {
            self.poly(&[(6.0, 8.0 + up), (24.0, 8.0 + up), (24.0, 22.0 + up), (6.0, 22.0 + up)], CREAM);
            plus(self, 15.0, 15.0 + up, 1.0);
            self.cap((1.0, 28.0), (14.0, 23.0 + up), 3.2, robe);
        } else {
            self.cap((15.0, 3.0 + up), (15.0, 48.0 + up), 1.8, WOOD);
            self.dot(15.0, 53.0 + up, 7.0, [BONE, CREAM][age]);
            plus(self, 15.0, 53.0 + up, 0.9);
            self.cap((2.0, 29.0), (14.0, 29.0 + up), 3.0, if age == 0 { SKIN } else { robe });
        }
    }
    /// Throws fire pots, then bombs, then fires rockets.
    fn bomber(&mut self, age: usize, cloth: Color, walk: f32, swing: f32) {
        if age == 2 {
            let k = -6.0 * swing;
            self.legs(walk, mix(Fig::drab(cloth), INK, 0.3));
            self.cap((0.0, 18.0), (0.0, 28.0), 8.5, Fig::drab(cloth));
            self.face(2.0, 42.0, SKIN);
            self.helmet(1.0, 45.0, cloth);
            self.eye(7.0, 41.5);
            self.cap((-20.0 + k, 35.0), (22.0 + k, 39.0), 4.6, rgb(0x5a6a48));
            self.cap((-8.0 + k, 36.0), (-6.0 + k, 36.4), 4.8, cloth);
            if swing < 0.3 {
                self.poly(&[(24.0 + k, 44.0), (34.0 + k, 40.0), (25.0 + k, 34.5)], RED);
            } else {
                self.poly(&[(-24.0 + k, 40.0), (-38.0 + k, 34.0), (-23.0 + k, 30.0)], GOLD);
            }
            self.cap((2.0, 27.0), (10.0 + k, 34.0), 3.2, mix(Fig::drab(cloth), INK, 0.15));
            return;
        }
        self.legs(walk, if age == 0 { SKIN } else { rgb(0x4a4650) });
        self.cap((0.0, 19.0), (0.0, 28.0), 9.0, if age == 0 { rgb(0xb5563a) } else { cloth });
        self.cap((-7.0, 28.0), (7.0, 18.0), 1.8, if age == 0 { cloth } else { WOOD });
        self.face(2.0, 43.0, SKIN);
        if age == 0 {
            // Hair on end, and soot
            for (x, y) in [(-9.0, 56.0), (-2.0, 60.0), (6.0, 58.0)] {
                self.poly(&[(x * 0.5 - 4.0, 48.0), (x * 0.5 + 5.0, 48.0), (x, y)], rgb(0xd0522a));
            }
        } else {
            self.poly(&[(-14.0, 48.0), (16.0, 48.0), (7.0, 58.0), (-6.0, 58.0)], INK);
            self.cap((-6.0, 51.0), (7.0, 51.0), 1.5, GOLD);
            self.cap((4.0, 37.0), (9.0, 36.5), 2.4, HAIR);
        }
        self.eye(7.0, 43.5);
        let a = 2.3 - 1.9 * Fig::thrust(swing);
        let hand = (3.0 + 15.0 * a.cos(), 29.0 + 15.0 * a.sin());
        if swing < 0.5 {
            let (x, y) = (hand.0, hand.1 + 7.0);
            self.dot(x, y, 7.0, if age == 0 { rgb(0xb5703a) } else { rgb(0x3a3844) });
            self.cap((x, y + 7.0), (x + 3.0, y + 11.0), 1.2, BONE);
            self.poly(&[(x, y + 11.0), (x + 7.0, y + 11.0), (x + 4.0, y + 21.0)], rgb(0xf0902c));
        }
        self.cap((1.0, 28.0), hand, 3.4, if age == 0 { SKIN } else { mix(cloth, INK, 0.2) });
    }
    /// Twice as wide as anyone else, and later a walking machine.
    fn strong(&mut self, age: usize, cloth: Color, walk: f32, swing: f32) {
        let hit = Fig::thrust(swing);
        let a = (walk * 0.13).sin() * 7.0;
        if age == 2 {
            let body = Fig::drab(cloth);
            for (x, d) in [(-9.0, a), (9.0, -a)] {
                self.cap((x, 30.0), (x - 5.0 + d * 0.5, 17.0), 4.5, STEEL);
                self.cap((x - 5.0 + d * 0.5, 17.0), (x + d, 4.0), 4.5, STEEL);
                self.cap((x - 4.0 + d, 3.0), (x + 7.0 + d, 3.0), 3.5, rgb(0x4a4650));
            }
            self.poly(&[(-20.0, 32.0), (18.0, 32.0), (24.0, 50.0), (14.0, 70.0), (-14.0, 70.0), (-24.0, 52.0)], body);
            self.poly(&[(0.0, 52.0), (19.0, 52.0), (12.0, 65.0), (0.0, 65.0)], rgb(0xa9d3e2));
            self.dot(8.0, 58.0, 4.0, SKIN);
            self.dot(-10.0, 50.0, 5.0, cloth);
            let x = 26.0 + hit * 18.0;
            self.cap((6.0, 42.0), (x, 38.0), 5.0, STEEL);
            self.cap((x, 38.0), (x + 6.0, 38.0), 9.0, RED);
            return;
        }
        for (x, d) in [(-7.0, a), (7.0, -a)] {
            self.cap((x, 20.0), (x + d, 5.0), 5.5, if age == 0 { SKIN } else { rgb(0x6d4a33) });
        }
        self.cap((-3.0, 32.0), (3.0, 44.0), 16.0, SKIN);
        self.cap((-12.0, 22.0), (12.0, 22.0), 6.0, if age == 0 { FUR } else { cloth });
        self.cap((-13.0, 52.0), (12.0, 30.0), 2.6, cloth);
        self.face(5.0, 66.0, SKIN);
        if age == 0 {
            self.cap((-1.0, 73.0), (8.0, 75.0), 4.0, HAIR);
            self.cap((4.0, 59.0), (12.0, 60.0), 3.2, HAIR);
        } else {
            self.poly(&[(-7.0, 67.0), (-5.0, 77.0), (5.0, 81.0), (14.0, 76.0), (16.0, 69.0)], STEEL);
            for x in [-6.0, 14.0] {
                self.poly(&[(x - 3.0, 74.0), (x + 4.0, 74.0), (x + if x < 0.0 { -7.0 } else { 7.0 }, 87.0)], BONE);
            }
            self.cap((6.0, 54.0), (10.0, 60.0), 5.0, rgb(0xc8642c));
        }
        self.eye(10.0, 66.5);
        // Both fists on something far too big
        let ang = 1.7 - 2.1 * hit;
        let (c, s) = (ang.cos(), ang.sin());
        let hand = (13.0 + 11.0 * c, 42.0 + 11.0 * s);
        let tip = |d: f32, side: f32| (hand.0 + d * c - side * s, hand.1 + d * s + side * c);
        if age == 0 {
            self.cap(hand, tip(22.0, 0.0), 3.4, WOOD);
            self.cap(tip(24.0, 0.0), tip(32.0, 0.0), 10.0, STONE);
        } else {
            self.cap(hand, tip(36.0, 0.0), 2.6, WOOD);
            self.poly(&[tip(22.0, 0.0), tip(18.0, -16.0), tip(29.0, -19.0), tip(40.0, -16.0), tip(35.0, 0.0)], rgb(0xe4eaec));
        }
        self.cap((8.0, 47.0), hand, 5.4, SKIN);
    }
    /// A log between two runners, then a ram under a roof, then a bulldozer.
    fn ram(&mut self, age: usize, cloth: Color, walk: f32, swing: f32) {
        let p = Fig::thrust(swing) * 14.0;
        if age == 0 {
            for x in [-20.0, 10.0] {
                let g = (walk * 0.16 + x).sin() * 7.0;
                self.cap((x - 3.0, 16.0), (x - 3.0 + g, 3.0), 3.6, SKIN);
                self.cap((x + 3.0, 16.0), (x + 3.0 - g, 3.0), 3.6, SKIN);
                self.cap((x, 19.0), (x, 30.0), 8.5, cloth);
                self.face(x + 2.0, 46.0, SKIN);
                self.cap((x - 5.0, 52.0), (x + 4.0, 54.0), 4.5, HAIR);
                self.eye(x + 7.0, 46.5);
            }
            self.cap((-34.0 + p, 25.0), (34.0 + p, 25.0), 7.5, WOOD);
            self.cap((33.0 + p, 25.0), (39.0 + p, 25.0), 8.5, STONE);
            for x in [-20.0, 10.0] {
                self.cap((x, 31.0), (x + 4.0 + p, 24.0), 3.2, SKIN);
            }
        } else if age == 1 {
            self.cap((-30.0 + p, 22.0), (36.0 + p, 22.0), 5.5, WOOD);
            self.cap((36.0 + p, 22.0), (42.0 + p, 22.0), 7.5, STEEL);
            for x in [-22.0, 22.0] {
                self.cap((x, 12.0), (x, 40.0), 2.6, mix(WOOD, INK, 0.2));
            }
            self.poly(&[(-36.0, 36.0), (36.0, 36.0), (22.0, 58.0), (-22.0, 58.0)], mix(WOOD, INK, 0.12));
            self.poly(&[(-9.0, 36.0), (9.0, 36.0), (6.0, 58.0), (-6.0, 58.0)], cloth);
            for x in [-20.0, 20.0] {
                self.dot(x, 9.0, 9.0, WOOD);
                let a = walk * 0.12;
                self.cap((x - 6.0 * a.cos(), 9.0 - 6.0 * a.sin()), (x + 6.0 * a.cos(), 9.0 + 6.0 * a.sin()), 1.2, INK);
                self.dot(x, 9.0, 2.6, STEEL);
            }
        } else {
            self.cap((-22.0, 9.0), (16.0, 9.0), 9.0, rgb(0x4a4650));
            for i in 0..3 {
                let x = -20.0 + i as f32 * 17.0;
                self.dot(x, 9.0, 5.0, STEEL);
                let a = walk * 0.12;
                self.dot(x + 2.5 * a.cos(), 9.0 + 2.5 * a.sin(), 1.3, INK);
            }
            self.poly(&[(-28.0, 18.0), (22.0, 18.0), (20.0, 34.0), (-28.0, 34.0)], GOLD);
            self.poly(&[(-24.0, 34.0), (0.0, 34.0), (-3.0, 56.0), (-22.0, 56.0)], cloth);
            self.poly(&[(-16.0, 38.0), (-4.0, 38.0), (-6.0, 51.0), (-16.0, 51.0)], rgb(0xa9d3e2));
            self.cap((12.0, 36.0), (12.0, 48.0), 2.0, rgb(0x5d5864));
            self.cap((8.0, 14.0), (32.0 + p, 14.0), 2.6, rgb(0x5d5864));
            self.poly(&[(31.0 + p, 2.0), (42.0 + p, 0.0), (37.0 + p, 16.0), (40.0 + p, 34.0), (32.0 + p, 32.0)], STEEL);
        }
    }

    // ---- Enemies only ----

    /// A sprinter with two knives, leaning into the run.
    fn raider(&mut self, age: usize, cloth: Color, walk: f32, swing: f32) {
        let trousers = [SKIN, rgb(0x6d4a33), rgb(0x4a4650)][age];
        let g = (walk * 0.17).sin() * 13.0;
        self.cap((-2.0, 17.0), (-4.0 + g, 4.0), 3.4, trousers);
        self.cap((1.0, 17.0), (1.0 - g, 4.0), 3.4, trousers);
        // Scarf streaming behind
        self.cap((3.0, 34.0), (-14.0, 37.0 + g * 0.15), 2.4, cloth);
        self.cap((-14.0, 37.0 + g * 0.15), (-24.0, 33.0 - g * 0.2), 2.0, cloth);
        self.cap((-1.0, 19.0), (5.0, 28.0), 7.5, [HAIR, rgb(0x4b5a48), rgb(0x3a3844)][age]);
        self.face(10.0, 41.0, SKIN);
        self.cap((2.0, 47.0), (9.0, 50.0), 4.0, INK);
        self.cap((1.0, 45.0), (18.0, 45.0), 1.8, cloth);
        self.eye(15.0, 41.5);
        let stab = if swing > 0.0 { (1.0 - (swing - 0.5).abs() * 2.0) * 9.0 } else { 0.0 };
        let blade = if age == 0 { BONE } else { rgb(0xe4eaec) };
        for (x, y, reach) in [(12.0, 22.0, stab), (15.0, 29.0, 9.0 - stab)] {
            self.cap((4.0, 28.0), (x + reach, y), 2.8, SKIN);
            self.cap((x + reach, y), (x + reach + 11.0, y + 4.0), 1.7, blade);
        }
    }
    fn brute(&mut self, age: usize, cloth: Color, walk: f32, swing: f32) {
        let push = if swing > 0.0 { (1.0 - (swing - 0.5).abs() * 2.0) * 9.0 } else { 0.0 };
        let shield = [WOOD, STEEL, rgb(0x5d5864)][age];
        self.legs(walk, mix(SKIN, INK, 0.12));
        self.cap((-2.0, 22.0), (0.0, 34.0), 14.0, SKIN);
        self.cap((-10.0, 20.0), (9.0, 20.0), 6.0, cloth);
        self.face(2.0, 54.0, SKIN);
        self.cap((-4.0, 60.0), (3.0, 62.0), 3.5, INK);
        self.cap((3.0, 57.5), (9.0, 56.0), 1.3, INK);
        self.eye(7.0, 53.5);
        self.poly(&[(10.0 + push, 6.0), (24.0 + push, 10.0), (26.0 + push, 44.0), (12.0 + push, 50.0), (8.0 + push, 28.0)], shield);
        self.dot(17.0 + push, 29.0, 5.0, cloth);
        self.dot(17.0 + push, 29.0, 2.0, GOLD);
    }
    fn shaman(&mut self, cloth: Color, walk: f32, swing: f32) {
        self.legs(walk, SKIN);
        self.poly(&[(-11.0, 8.0), (11.0, 8.0), (7.0, 35.0), (-6.0, 35.0)], rgb(0x5a3a7a));
        self.cap((-8.0, 16.0), (8.0, 16.0), 1.6, cloth);
        // A mask with feathers
        for (x, c) in [(-8.0, RED), (0.0, GOLD), (8.0, rgb(0x3c8f55))] {
            self.cap((x * 0.5 + 1.0, 52.0), (x * 1.3, 66.0), 2.6, c);
        }
        self.cap((2.0, 40.0), (2.0, 47.0), 9.5, BONE);
        self.cap((6.0, 46.0), (6.0, 47.0), 2.2, INK);
        self.cap((0.0, 46.0), (0.0, 47.0), 1.8, INK);
        self.cap((1.0, 37.0), (7.0, 37.0), 1.2, INK);
        let up = 6.0 * swing;
        self.cap((17.0, 4.0 + up), (17.0, 50.0 + up), 1.8, WOOD);
        self.dot(17.0, 54.0 + up, 6.0, rgb(0x54d08a));
        self.dot(15.5, 56.0 + up, 1.8, WHITE);
        self.cap((3.0, 29.0), (16.0, 30.0 + up), 3.0, SKIN);
    }
    fn balloon(&mut self, age: usize, cloth: Color, walk: f32, swing: f32) {
        let y = 34.0 + (walk * 0.05).sin() * 4.0;
        if age == 2 {
            // By the modern age it is an airship.
            self.poly(&[(-34.0, y + 50.0), (-46.0, y + 62.0), (-46.0, y + 28.0), (-34.0, y + 40.0)], mix(cloth, INK, 0.3));
            self.cap((-20.0, y + 45.0), (20.0, y + 45.0), 17.0, cloth);
            self.cap((-22.0, y + 45.0), (24.0, y + 45.0), 2.0, CREAM);
            self.cap((-9.0, y + 22.0), (11.0, y + 22.0), 6.0, rgb(0x5d5864));
        } else {
            self.cap((-9.0, y + 14.0), (-14.0, y + 34.0), 0.8, WOOD);
            self.cap((9.0, y + 14.0), (14.0, y + 34.0), 0.8, WOOD);
            self.dot(0.0, y + 50.0, 24.0, cloth);
            self.cap((0.0, y + 32.0), (0.0, y + 70.0), 5.0, CREAM);
            self.poly(&[(-11.0, y), (11.0, y), (13.0, y + 14.0), (-13.0, y + 14.0)], WOOD);
            self.face(1.0, y + 20.0, SKIN);
            self.eye(5.0, y + 21.0);
        }
        if swing > 0.3 {
            self.dot(2.0, y - 34.0 * (1.0 - swing), 5.0, INK);
        }
    }
    fn boss(&mut self, age: usize, cloth: Color, walk: f32, swing: f32) {
        let hit = if swing > 0.0 { (1.0 - (swing - 0.5).abs() * 2.0).max(0.0) } else { 0.0 };
        let plate = [FUR, STEEL, rgb(0x5d5864)][age];
        let a = (walk * 0.1).sin() * 8.0;
        for (x, d) in [(-15.0, a), (15.0, -a)] {
            self.cap((x, 30.0), (x + d, 8.0), 10.0, mix(plate, INK, 0.25));
        }
        self.poly(&[(-24.0, 70.0), (-46.0, 14.0), (-14.0, 26.0)], mix(cloth, INK, 0.2));
        self.cap((0.0, 42.0), (0.0, 64.0), 27.0, plate);
        self.cap((-22.0, 38.0), (22.0, 38.0), 5.0, GOLD);
        self.dot(0.0, 38.0, 8.0, BONE);
        self.dot(-3.0, 39.0, 2.0, INK);
        self.dot(3.0, 39.0, 2.0, INK);
        for x in [-25.0, 25.0] {
            self.dot(x, 82.0, 11.0, cloth);
            self.poly(&[(x - 5.0, 90.0), (x + 5.0, 90.0), (x, 104.0)], BONE);
        }
        self.dot(4.0, 98.0, 16.0, SKIN);
        self.cap((-2.0, 86.0), (14.0, 87.0), 6.0, HAIR);
        self.cap((8.0, 104.0), (18.0, 101.0), 1.8, INK);
        self.cap((13.0, 97.0), (13.0, 100.0), 2.0, INK);
        self.poly(&[(-13.0, 106.0), (18.0, 108.0), (20.0, 124.0), (11.0, 116.0), (3.0, 128.0), (-5.0, 115.0), (-15.0, 122.0)], GOLD);
        let ang = 1.5 - 1.9 * hit;
        let (c, s) = (ang.cos(), ang.sin());
        let hand = (24.0 + 18.0 * c, 64.0 + 18.0 * s);
        self.cap(hand, (hand.0 + 34.0 * c, hand.1 + 34.0 * s), 4.0, WOOD);
        self.cap((hand.0 + 34.0 * c, hand.1 + 34.0 * s), (hand.0 + 48.0 * c, hand.1 + 48.0 * s), 12.0, STONE);
        self.cap((20.0, 74.0), hand, 8.0, SKIN);
    }

    fn melee(&mut self, age: usize, cloth: Color, walk: f32, swing: f32) {
        if age == 2 {
            return self.trooper(cloth, walk, swing);
        }
        // Arm sweeps from raised to forward as `swing` falls from 1 to 0.
        let ang = if swing > 0.0 { 1.9 - (1.0 - (swing - 0.5).abs() * 2.0) * 2.1 } else { 1.0 };
        let (c, s) = (ang.cos(), ang.sin());
        let hand = (4.0 + 13.0 * c, 28.0 + 13.0 * s);
        let tip = |d: f32| (hand.0 + d * c, hand.1 + d * s);
        if age == 0 {
            self.legs(walk, SKIN);
            self.cap((0.0, 19.0), (0.0, 28.0), 10.0, cloth);
            self.dot(-4.0, 23.0, 2.0, mix(cloth, INK, 0.35));
            self.dot(3.0, 18.0, 2.0, mix(cloth, INK, 0.35));
            self.face(2.0, 44.0, SKIN);
            self.cap((-5.0, 50.0), (4.0, 53.0), 5.0, HAIR);
            self.cap((-6.0, 44.0), (-6.0, 50.0), 4.0, HAIR);
            self.cap((3.0, 37.0), (8.0, 37.5), 3.2, HAIR);
            self.eye(6.5, 45.5);
            self.cap(hand, tip(14.0), 3.0, WOOD);
            self.cap(tip(15.0), tip(21.0), 5.5, WOOD);
        } else {
            self.legs(walk, STEEL);
            self.cap((0.0, 18.0), (0.0, 28.0), 9.5, cloth);
            self.face(2.0, 43.0, SKIN);
            self.eye(7.0, 42.0);
            self.poly(&[(-9.0, 43.0), (-8.0, 52.0), (1.0, 57.0), (10.0, 51.0), (11.0, 45.5), (-1.0, 46.0)], STEEL);
            self.cap((11.5, 46.0), (11.5, 40.0), 1.2, STEEL);
            self.cap(hand, tip(26.0), 2.2, rgb(0xe4eaec));
            self.cap(
                (hand.0 + 4.0 * c - 5.0 * s, hand.1 + 4.0 * s + 5.0 * c),
                (hand.0 + 4.0 * c + 5.0 * s, hand.1 + 4.0 * s - 5.0 * c),
                1.8,
                GOLD,
            );
            self.dot(8.0, 22.0, 8.5, WOOD);
            self.dot(8.0, 22.0, 3.0, STEEL);
        }
        self.cap((2.0, 29.0), hand, 3.6, if age == 0 { SKIN } else { mix(cloth, INK, 0.2) });
    }

    fn ranged(&mut self, age: usize, cloth: Color, walk: f32, swing: f32) {
        if age == 2 {
            self.rifleman(cloth, walk, swing);
        } else if age == 0 {
            self.legs(walk, SKIN);
            self.cap((0.0, 19.0), (0.0, 28.0), 8.0, cloth);
            self.face(2.0, 42.0, SKIN);
            self.cap((-4.0, 48.0), (4.0, 50.0), 4.0, rgb(0xb5562a));
            self.cap((-8.0, 40.0), (-7.0, 46.0), 3.0, rgb(0xb5562a));
            self.cap((-9.0, 47.0), (9.0, 47.0), 1.3, cloth);
            self.eye(6.5, 43.0);
            let a = if swing > 0.0 { swing * 9.0 } else { walk * 0.2 + 1.2 };
            let hand = (6.0, 36.0 + 8.0 * swing);
            let end = (hand.0 + 15.0 * a.cos(), hand.1 + 9.0 + 10.0 * a.sin());
            self.cap(hand, end, 0.8, WOOD);
            self.dot(end.0, end.1, 3.8, STONE);
            self.cap((1.0, 28.0), hand, 3.3, SKIN);
        } else {
            self.legs(walk, rgb(0x6d4a33));
            self.cap((0.0, 18.0), (0.0, 28.0), 8.0, cloth);
            self.cap((-9.0, 34.0), (-13.0, 20.0), 2.8, WOOD);
            self.face(2.0, 41.0, SKIN);
            self.poly(&[(-10.0, 34.0), (-9.0, 47.0), (0.0, 53.0), (9.0, 48.0), (4.0, 45.0), (-1.0, 34.0)], mix(cloth, INK, 0.25));
            self.eye(7.0, 41.5);
            let bow = |t: f32| (11.0 + 7.0 * t.cos(), 28.0 + 17.0 * t.sin());
            for i in 0..6 {
                let t = -1.4 + i as f32 * 2.8 / 6.0;
                self.cap(bow(t), bow(t + 2.8 / 6.0), 1.6, WOOD);
            }
            let pull = (12.0 - 9.0 * (1.0 - swing).clamp(0.0, 1.0), 28.0);
            self.cap(bow(-1.4), pull, 0.5, BONE);
            self.cap(bow(1.4), pull, 0.5, BONE);
            self.cap(pull, (24.0, 28.0), 0.9, BONE);
            self.cap((0.0, 27.0), pull, 3.0, mix(cloth, INK, 0.15));
        }
    }

    fn heavy(&mut self, age: usize, cloth: Color, walk: f32, swing: f32) {
        if age == 2 {
            return self.tank(cloth, walk, swing);
        }
        let push = (1.0 - (swing - 0.5).abs() * 2.0).max(0.0) * if swing > 0.0 { 1.0 } else { 0.0 };
        let a = (walk * 0.13).sin() * 6.0;
        if age == 0 {
            for (x, d) in [(-20.0, a), (-10.0, -a), (10.0, a), (20.0, -a)] {
                self.cap((x, 20.0), (x + d, 5.0), 6.5, mix(FUR, INK, 0.18));
            }
            self.cap((-15.0, 34.0), (14.0, 36.0), 18.0, FUR);
            self.cap((-34.0, 34.0), (-38.0, 22.0), 2.0, FUR);
            // Rider
            self.cap((-4.0, 56.0), (-4.0, 64.0), 6.5, cloth);
            self.face(-2.0, 76.0, SKIN);
            self.cap((-8.0, 81.0), (0.0, 84.0), 4.0, HAIR);
            self.eye(2.5, 77.0);
            self.cap((-2.0, 64.0), (14.0 + push * 10.0, 66.0 - push * 6.0), 2.8, SKIN);
            self.cap((4.0 + push * 10.0, 74.0 - push * 6.0), (30.0 + push * 10.0, 56.0 - push * 8.0), 1.6, WOOD);
            self.poly(&[(-18.0, 52.0), (8.0, 54.0), (6.0, 30.0), (-16.0, 30.0)], cloth);
            // Head
            let h = push * 7.0;
            self.dot(28.0 + h, 44.0, 14.0, FUR);
            self.cap((24.0 + h, 57.0), (30.0 + h, 58.0), 5.0, HAIR);
            self.cap((38.0 + h, 40.0), (43.0 + h, 26.0), 4.8, FUR);
            self.cap((43.0 + h, 26.0), (41.0 + h, 13.0 + push * 16.0), 3.8, FUR);
            self.cap((34.0 + h, 32.0), (46.0 + h, 24.0), 2.8, BONE);
            self.cap((46.0 + h, 24.0), (54.0 + h, 33.0 + push * 5.0), 2.0, BONE);
            self.cap((18.0 + h, 48.0), (19.0 + h, 38.0), 6.0, mix(FUR, INK, 0.15));
            self.eye(33.0 + h, 47.0);
        } else {
            let horse = rgb(0x7a4a2e);
            let g = (walk * 0.13).sin() * 9.0;
            for (x, d) in [(-18.0, g), (-12.0, -g), (12.0, -g), (18.0, g)] {
                self.cap((x, 24.0), (x + d, 4.0), 3.8, mix(horse, INK, 0.15));
            }
            self.cap((-27.0, 38.0), (-36.0, 20.0), 3.0, INK);
            self.cap((-15.0, 34.0), (14.0, 35.0), 13.5, horse);
            self.cap((18.0, 40.0), (29.0, 60.0), 7.5, horse);
            self.cap((29.0, 62.0), (41.0, 55.0), 5.5, STEEL);
            self.cap((17.0, 50.0), (24.0, 68.0), 2.8, INK);
            self.eye(33.0, 62.0);
            self.poly(&[(-27.0, 44.0), (18.0, 46.0), (22.0, 20.0), (8.0, 25.0), (-4.0, 19.0), (-16.0, 25.0), (-28.0, 19.0)], cloth);
            for x in [-18.0, -4.0, 10.0] {
                self.dot(x, 34.0, 2.2, GOLD);
            }
            self.cap((-4.0, 48.0), (-3.0, 62.0), 8.0, STEEL);
            self.dot(-1.0, 77.0, 9.0, STEEL);
            self.cap((3.0, 77.0), (7.0, 77.0), 1.3, INK);
            self.poly(&[(-3.0, 86.0), (-14.0, 92.0), (-18.0, 82.0), (-10.0, 80.0)], cloth);
            let l = push * 16.0;
            self.cap((-14.0 + l, 57.0), (44.0 + l, 52.0), 2.2, BONE);
            self.poly(&[(44.0 + l, 56.0), (57.0 + l, 51.0), (44.0 + l, 48.0)], STEEL);
            self.cap((-2.0, 62.0), (8.0 + l * 0.4, 55.0), 3.8, mix(STEEL, INK, 0.2));
        }
    }

    pub fn unit(mut self, kind: Kind, age: usize, cloth: Color, walk: f32, swing: f32) -> Fig {
        match kind {
            Kind::Melee => self.melee(age, cloth, walk, swing),
            Kind::Ranged => self.ranged(age, cloth, walk, swing),
            Kind::Heavy => self.heavy(age, cloth, walk, swing),
            Kind::Scout => self.scout(age, cloth, walk, swing),
            Kind::Guard => self.guard(age, cloth, walk, swing),
            Kind::Healer => self.healer(age, cloth, walk, swing),
            Kind::Bomber => self.bomber(age, cloth, walk, swing),
            Kind::Strong => self.strong(age, cloth, walk, swing),
            Kind::Ram => self.ram(age, cloth, walk, swing),
            Kind::Runner => self.raider(age, cloth, walk, swing),
            Kind::Brute => self.brute(age, cloth, walk, swing),
            Kind::Shaman => self.shaman(cloth, walk, swing),
            Kind::Balloon => self.balloon(age, cloth, walk, swing),
            Kind::Boss => self.boss(age, cloth, walk, swing),
        }
        self
    }

    /// `kick` is 1 just after firing.
    pub fn tower(mut self, kind: TowerKind, level: usize, cloth: Color, kick: f32) -> Fig {
        let wall = rgb(0xa9a39a);
        match (kind, level) {
            (TowerKind::Spear, 0) => {
                self.poly(&[(-15.0, 0.0), (15.0, 0.0), (11.0, 26.0), (-11.0, 26.0)], WOOD);
                self.cap((0.0, 28.0), (0.0, 40.0), 7.5, cloth);
                self.dot(1.0, 52.0, 8.0, SKIN);
                self.cap((-5.0, 57.0), (4.0, 59.0), 4.0, HAIR);
                self.cap((5.0, 51.5), (5.0, 53.5), 1.2, INK);
                self.cap((-12.0 + kick * 14.0, 46.0), (20.0 + kick * 14.0, 42.0), 1.6, BONE);
                self.cap((0.0, 38.0), (6.0 + kick * 6.0, 43.0), 2.8, SKIN);
                self.poly(&[(-15.0, 22.0), (15.0, 22.0), (13.0, 31.0), (-13.0, 31.0)], mix(WOOD, INK, 0.2));
            }
            (TowerKind::Spear, 2) => {
                let k = -5.0 * kick;
                for i in -2..=2 {
                    self.cap((i as f32 * 8.0 - 3.0, 5.0), (i as f32 * 8.0 + 3.0, 5.0), 5.0, rgb(0xc9b07a));
                }
                self.cap((-9.0, 13.0), (9.0, 13.0), 5.0, rgb(0xc9b07a));
                self.cap((0.0, 16.0), (0.0, 26.0), 4.0, rgb(0x5d5864));
                self.cap((8.0 + k, 34.0), (30.0 + k, 35.0), 1.8, STEEL);
                self.cap((8.0 + k, 28.0), (30.0 + k, 29.0), 1.8, STEEL);
                self.cap((-9.0 + k * 0.4, 31.0), (7.0 + k * 0.4, 32.0), 8.0, cloth);
                if kick > 0.6 {
                    self.poly(&[(31.0, 32.0), (37.0, 39.0), (44.0, 32.0), (37.0, 25.0)], GOLD);
                }
            }
            (TowerKind::Spear, _) => {
                self.poly(&[(-14.0, 0.0), (14.0, 0.0), (12.0, 34.0), (-12.0, 34.0)], wall);
                for x in [-11.0, 0.0, 11.0] {
                    self.poly(&[(x - 4.0, 32.0), (x + 4.0, 32.0), (x + 4.0, 40.0), (x - 4.0, 40.0)], wall);
                }
                self.poly(&[(-4.0, 10.0), (4.0, 10.0), (4.0, 20.0), (-4.0, 20.0)], cloth);
                let k = -6.0 * kick;
                self.cap((8.0, 58.0), (15.0, 48.0), 2.2, STEEL);
                self.cap((8.0, 38.0), (15.0, 48.0), 2.2, STEEL);
                self.cap((-12.0, 48.0), (17.0, 48.0), 3.0, WOOD);
                self.cap((-4.0 + k, 50.0), (24.0 + k, 50.0), 1.3, BONE);
            }
            (TowerKind::Boulder, 0) => {
                self.poly(&[(-18.0, 0.0), (18.0, 0.0), (11.0, 14.0), (-11.0, 14.0)], WOOD);
                let a = 2.5 - 1.7 * kick;
                let end = (28.0 * a.cos(), 14.0 + 28.0 * a.sin());
                self.cap((0.0, 14.0), end, 3.0, WOOD);
                self.dot(end.0, end.1, 7.5, STONE);
                self.dot(0.0, 14.0, 4.5, cloth);
            }
            (TowerKind::Boulder, 2) => {
                let k = -5.0 * kick;
                self.cap((-14.0, 4.0), (14.0, 4.0), 5.0, rgb(0x5d5864));
                self.cap((2.0, 6.0), (12.0, 26.0), 2.4, STEEL);
                self.cap((-9.0, 9.0 + k), (9.0, 42.0 + k), 7.0, Fig::drab(cloth));
                self.cap((8.0, 40.0 + k), (10.0, 44.0 + k), 8.5, mix(Fig::drab(cloth), INK, 0.2));
                self.dot(-6.0, 14.0, 4.0, cloth);
                for x in [-20.0, -27.0] {
                    self.cap((x, 4.0), (x, 12.0), 3.0, GOLD);
                }
            }
            (TowerKind::Boulder, _) => {
                let k = -6.0 * kick;
                self.poly(&[(-20.0, 0.0), (14.0, 0.0), (8.0, 16.0), (-14.0, 16.0)], WOOD);
                self.cap((-12.0 + k, 18.0), (18.0 + k, 28.0), 8.0, rgb(0x4a4650));
                self.cap((20.0 + k, 28.5), (21.0 + k, 29.0), 9.0, rgb(0x5d5864));
                self.dot(-4.0, 9.0, 9.0, WOOD);
                self.dot(-4.0, 9.0, 3.5, cloth);
            }
            (TowerKind::Tar, 2) => {
                for x in [-9.0, 9.0] {
                    self.cap((x, 8.0), (x, 30.0), 7.5, if x < 0.0 { RED } else { cloth });
                    self.cap((x - 5.0, 19.0), (x + 5.0, 19.0), 1.6, CREAM);
                }
                self.cap((0.0, 36.0), (0.0, 42.0), 2.5, STEEL);
                self.cap((0.0, 42.0), (18.0, 45.0), 3.2, STEEL);
                self.poly(&[(21.0, 45.0), (29.0 + kick * 10.0, 53.0 + kick * 4.0), (40.0 + kick * 12.0, 46.0), (29.0 + kick * 10.0, 40.0)], rgb(0xf0802c));
            }
            (TowerKind::Tar, _) => {
                let (pot, brew) = if level == 0 { (rgb(0xb5603a), rgb(0x3b2a35)) } else { (rgb(0x4a4650), rgb(0xf0a02c)) };
                for x in [-9.0, 0.0, 9.0] {
                    self.poly(&[(x - 5.0, 0.0), (x + 5.0, 0.0), (x, 11.0)], rgb(0xf0802c));
                }
                self.cap((-6.0, 20.0), (6.0, 20.0), 12.0, pot);
                self.cap((-9.0, 24.0), (9.0, 24.0), 2.5, cloth);
                self.cap((-12.0, 32.0), (12.0, 32.0), 4.0, brew);
                self.dot(-4.0, 36.0 + kick * 8.0, 4.0, brew);
                self.dot(6.0, 35.0 + kick * 12.0, 3.0, brew);
            }
            (TowerKind::Storm, _) => {
                let spark = rgb(0x8fe3ff);
                let (foot, pole) = [(STONE, WOOD), (wall, STEEL), (rgb(0x5d5864), rgb(0xc9803a))][level];
                self.poly(&[(-16.0, 0.0), (16.0, 0.0), (9.0, 14.0), (-9.0, 14.0)], foot);
                self.cap((0.0, 14.0), (0.0, 46.0), 3.6, pole);
                for i in 0..=level {
                    let y = 22.0 + i as f32 * 9.0;
                    self.cap((-8.0 + i as f32 * 1.6, y), (8.0 - i as f32 * 1.6, y), 2.4, if level == 2 { pole } else { cloth });
                }
                self.dot(0.0, 52.0, 8.0 + kick * 2.0, mix(spark, WHITE, kick));
                for (x, y) in [(-15.0, 60.0), (15.0, 58.0), (-12.0, 44.0), (13.0, 43.0)] {
                    if kick > 0.2 {
                        self.cap((x * 0.55, 52.0 + (y - 52.0) * 0.55), (x, y), 1.1, spark);
                    }
                }
            }
        }
        self
    }
}

pub fn capsule(a: Vec2, b: Vec2, r: f32, c: Color) {
    // Enough sides to look round at any size without wasting triangles on the tiny ones.
    let n = (10.0 + r * 0.8).min(36.0) as u8;
    draw_poly(a.x, a.y, n, r, 0.0, c);
    if a.distance_squared(b) > 0.01 {
        draw_line(a.x, a.y, b.x, b.y, r * 2.0, c);
        draw_poly(b.x, b.y, n, r, 0.0, c);
    }
}

/// Rounded box drawn as one fan, so see-through colours stay even.
pub fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    let r = r.min(w / 2.0).min(h / 2.0);
    let mid = vec2(x + w / 2.0, y + h / 2.0);
    let corners = [(x + w - r, y + h - r), (x + r, y + h - r), (x + r, y + r), (x + w - r, y + r)];
    let edge = |i: usize| {
        let i = i % 28;
        let (cx, cy) = corners[i / 7];
        let a = ((i / 7) as f32 + (i % 7) as f32 / 6.0) * std::f32::consts::FRAC_PI_2;
        vec2(cx + r * a.cos(), cy + r * a.sin())
    };
    for i in 0..28 {
        draw_triangle(mid, edge(i), edge(i + 1), c);
    }
}

/// The sign of a troop type: a fist, an arrow or a weight, each in its own colour.
pub fn badge(class: Class, x: f32, y: f32, r: f32) {
    let c = [rgb(0xe8762c), rgb(0x3f8fe0), rgb(0x8a56c2)][class as usize];
    draw_poly(x, y, 28, r + r * 0.12 + 1.0, 0.0, INK);
    draw_poly(x, y, 28, r, 0.0, c);
    let at = |a: f32, b: f32| vec2(x + a * r, y + b * r);
    let tri = |a, b, d| draw_triangle(a, b, d, CREAM);
    match class {
        Class::Fighter => {
            // Fist
            rrect(x - r * 0.5, y - r * 0.42, r, r * 0.62, r * 0.22, CREAM);
            rrect(x - r * 0.3, y + r * 0.1, r * 0.66, r * 0.5, r * 0.1, CREAM);
            for i in [-0.22, 0.02, 0.26] {
                let (a, b) = (at(i, -0.36), at(i, 0.0));
                draw_line(a.x, a.y, b.x, b.y, r * 0.09, c);
            }
        }
        Class::Shooter => {
            let (a, b) = (at(-0.6, 0.0), at(0.3, 0.0));
            draw_line(a.x, a.y, b.x, b.y, r * 0.24, CREAM);
            tri(at(0.1, -0.45), at(0.1, 0.45), at(0.72, 0.0));
        }
        Class::Heavy => {
            tri(at(-0.32, -0.2), at(0.32, -0.2), at(0.6, 0.52));
            tri(at(-0.32, -0.2), at(0.6, 0.52), at(-0.6, 0.52));
            draw_poly(x, y - r * 0.36, 16, r * 0.27, 0.0, CREAM);
            draw_poly(x, y - r * 0.36, 16, r * 0.12, 0.0, c);
        }
    }
}

pub fn coin(x: f32, y: f32, r: f32) {
    draw_poly(x, y, 32, r + r * 0.12 + 1.0, 0.0, INK);
    draw_poly(x, y, 32, r, 0.0, BRASS);
    draw_poly(x, y - r * 0.05, 32, r * 0.88, 0.0, GOLD);
    draw_poly(x, y, 32, r * 0.62, 0.0, BRASS);
    draw_poly(x, y + r * 0.04, 32, r * 0.55, 0.0, rgb(0xffd666));
    draw_poly(x, y, 4, r * 0.32, 90.0, BRASS);
}

pub fn symbol(sym: Sym, x: f32, y: f32, s: f32, age: usize) {
    let mut f = Fig::new(x, y, 1.0, s);
    match sym {
        Sym::Coin => return coin(x, y, 32.0 * s),
        Sym::Club if age == 0 => {
            f.cap((-22.0, -24.0), (6.0, 6.0), 5.5, WOOD);
            f.cap((8.0, 8.0), (18.0, 19.0), 12.0, WOOD);
            for (a, b) in [(4.0, 18.0), (22.0, 8.0), (18.0, 24.0)] {
                f.dot(a, b, 3.0, BONE);
            }
        }
        // The modern reels show the troops themselves.
        Sym::Club if age == 2 => f = Fig::new(x - 6.0 * s, y + 38.0 * s, 1.0, s * 1.35).unit(Kind::Melee, 2, team(Side::Player), 0.0, 0.0),
        Sym::Bow if age == 2 => f = Fig::new(x - 12.0 * s, y + 38.0 * s, 1.0, s * 1.35).unit(Kind::Ranged, 2, team(Side::Player), 0.0, 0.0),
        Sym::Beast if age == 2 => f = Fig::new(x - 5.0 * s, y + 26.0 * s, 1.0, s * 0.88).unit(Kind::Heavy, 2, team(Side::Player), 0.0, 0.0),
        Sym::Club => {
            f.cap((-16.0, -17.0), (24.0, 26.0), 5.0, rgb(0xe4eaec));
            f.cap((-26.0, -28.0), (-16.0, -17.0), 4.0, WOOD);
            f.cap((-24.0, -8.0), (-7.0, -25.0), 4.0, GOLD);
        }
        Sym::Bow => {
            let bow = |t: f32| (-6.0 + 24.0 * t.cos(), 32.0 * t.sin());
            for i in 0..10 {
                let t = -1.4 + i as f32 * 0.28;
                f.cap(bow(t), bow(t + 0.28), 3.6, if age == 0 { BONE } else { WOOD });
            }
            f.cap(bow(-1.4), (-14.0, 0.0), 0.9, CREAM);
            f.cap(bow(1.4), (-14.0, 0.0), 0.9, CREAM);
            f.cap((-22.0, 0.0), (24.0, 0.0), 2.0, WOOD);
            f.poly(&[(22.0, 8.0), (36.0, 0.0), (22.0, -8.0)], STEEL);
            f.poly(&[(-28.0, 7.0), (-17.0, 0.0), (-28.0, -7.0)], RED);
        }
        Sym::Beast if age == 0 => {
            f.cap((-6.0, 6.0), (-2.0, 10.0), 21.0, FUR);
            f.cap((-12.0, 28.0), (2.0, 31.0), 6.0, HAIR);
            f.cap((14.0, 4.0), (20.0, -14.0), 7.0, FUR);
            f.cap((20.0, -14.0), (16.0, -28.0), 5.5, FUR);
            f.cap((6.0, -8.0), (22.0, -18.0), 4.0, BONE);
            f.cap((22.0, -18.0), (33.0, -4.0), 3.0, BONE);
            f.cap((-19.0, 12.0), (-18.0, -6.0), 8.5, mix(FUR, INK, 0.18));
            f.cap((5.0, 11.0), (5.0, 14.0), 2.0, INK);
        }
        Sym::Beast => {
            f.poly(&[(-20.0, -30.0), (18.0, -30.0), (12.0, -8.0), (2.0, 4.0), (-16.0, 8.0)], rgb(0x7a4a2e));
            f.cap((-8.0, -8.0), (0.0, 16.0), 13.0, rgb(0x7a4a2e));
            f.cap((2.0, 18.0), (24.0, 4.0), 9.5, STEEL);
            f.cap((-18.0, -10.0), (-12.0, 26.0), 5.0, INK);
            f.poly(&[(-8.0, 26.0), (-3.0, 38.0), (4.0, 26.0)], rgb(0x7a4a2e));
            f.cap((7.0, 17.0), (7.0, 19.0), 2.0, INK);
        }
        Sym::Meteor => {
            f.poly(&[(-10.0, 10.0), (34.0, 34.0), (8.0, -14.0)], RED);
            f.poly(&[(-14.0, 6.0), (16.0, 34.0), (6.0, -4.0)], rgb(0xf0802c));
            f.poly(&[(-6.0, -10.0), (34.0, 14.0), (8.0, 2.0)], GOLD);
            f.dot(-9.0, -9.0, 17.0, if age == 0 { STONE } else { rgb(0xf0802c) });
            f.dot(-14.0, -5.0, 3.5, mix(STONE, INK, 0.3));
            f.dot(-4.0, -14.0, 4.5, mix(STONE, INK, 0.3));
        }
        Sym::Skull => {
            f.cap((-7.0, -18.0), (7.0, -18.0), 9.0, BONE);
            f.cap((-5.0, 8.0), (5.0, 8.0), 21.0, BONE);
            f.dot(-9.0, 5.0, 5.5, INK);
            f.dot(9.0, 5.0, 5.5, INK);
            f.poly(&[(-3.0, -7.0), (3.0, -7.0), (0.0, -1.0)], INK);
            for x in [-5.0, 0.0, 5.0] {
                f.cap((x, -20.0), (x, -24.0), 0.4, INK);
            }
        }
    }
    f.draw(0.0, false);
}

/// Card suits in deck order: spades, hearts, diamonds, clubs. `s` is about half the height.
fn suit(kind: u8, x: f32, y: f32, s: f32, c: Color) {
    let dot = |dx: f32, dy: f32, r: f32| draw_poly(x + dx * s, y + dy * s, 20, r * s, 0.0, c);
    let tri = |a: (f32, f32), b: (f32, f32), d: (f32, f32)| {
        let v = |p: (f32, f32)| vec2(x + p.0 * s, y + p.1 * s);
        draw_triangle(v(a), v(b), v(d), c);
    };
    match kind {
        0 => {
            dot(-0.42, 0.2, 0.46);
            dot(0.42, 0.2, 0.46);
            tri((-0.82, 0.0), (0.82, 0.0), (0.0, -1.0));
            tri((-0.38, 1.0), (0.38, 1.0), (0.0, 0.1));
        }
        1 => {
            dot(-0.42, -0.4, 0.48);
            dot(0.42, -0.4, 0.48);
            tri((-0.86, -0.2), (0.86, -0.2), (0.0, 1.0));
        }
        2 => {
            tri((-0.75, 0.0), (0.75, 0.0), (0.0, -1.0));
            tri((-0.75, 0.0), (0.75, 0.0), (0.0, 1.0));
        }
        _ => {
            dot(0.0, -0.5, 0.46);
            dot(-0.48, 0.2, 0.46);
            dot(0.48, 0.2, 0.46);
            tri((-0.38, 1.0), (0.38, 1.0), (0.0, -0.2));
        }
    }
}

pub const CARD_W: f32 = 62.0;
pub const CARD_H: f32 = 86.0;
/// A playing card without its rank, which the caller writes. Returns the ink colour to use.
pub fn card(x: f32, y: f32, kind: u8, face_up: bool) -> Color {
    rrect(x - 2.0, y - 2.0, CARD_W + 4.0, CARD_H + 4.0, 9.0, INK);
    rrect(x, y, CARD_W, CARD_H, 7.0, if face_up { rgb(0xfffaf0) } else { CREAM });
    if !face_up {
        rrect(x + 5.0, y + 5.0, CARD_W - 10.0, CARD_H - 10.0, 4.0, RED);
        for i in 0..3 {
            suit(2, x + CARD_W / 2.0, y + 21.0 + i as f32 * 22.0, 9.0, GOLD);
        }
        return INK;
    }
    let c = if kind == 1 || kind == 2 { rgb(0xc4261d) } else { INK };
    suit(kind, x + 15.0, y + 42.0, 8.0, c);
    suit(kind, x + CARD_W - 22.0, y + CARD_H - 24.0, 15.0, c);
    c
}

// ---- Scenery ----

/// The battlefield seen from above. `era` slides from 0 (savanna) over 1 (meadow) to 2 (cool modern fields).
pub fn field(l: f32, r: f32, top: f32, bottom: f32, era: f32, t: f32) {
    let m = |a: u32, b: u32, c: u32| {
        if era < 1.0 { mix(rgb(a), rgb(b), era) } else { mix(rgb(b), rgb(c), (era - 1.0).min(1.0)) }
    };
    let (land, tuft, edge, road, rut) = (
        m(0xe2a356, 0x86b552, 0x7fa38c),
        m(0xcb8743, 0x6b9c40, 0x66897a),
        m(0x9c5a2e, 0x8a6a3c, 0x4d4a55),
        m(0xf6d596, 0xdcbf86, 0x9b98a0),
        m(0xe8bf78, 0xc9a86c, 0x8b8892),
    );
    draw_rectangle(l, top, r - l, bottom - top, land);
    // The enemy's land is scorched a little.
    draw_rectangle(map::MIDDLE, top, r - map::MIDDLE, bottom - top, fade(rgb(0xa8322a), 0.13));
    // Between the two lands nature has never been cleared: darker, greener ground with a ragged edge.
    let floor = m(0xb59a4a, 0x5f9a48, 0x5f8a74);
    for (grow, c) in [(11.0, mix(land, floor, 0.45)), (0.0, floor)] {
        let mut y = top;
        while y < bottom {
            let (from, to) = (map::wild_edge(y, -1.0) - grow, map::wild_edge(y, 1.0) + grow);
            draw_rectangle(from, y, to - from, 3.5, c);
            y += 3.0;
        }
    }
    let noise = |x: f32, y: f32| ((x * 12.9898 + y * 78.233).sin() * 43758.547).fract().abs();
    let mut y = (top / 46.0).floor() * 46.0;
    while y < bottom {
        let mut x = (l / 58.0).floor() * 58.0;
        while x < r {
            let k = noise(x, y);
            let (px, py) = (x + k * 50.0, y + noise(y, x) * 40.0);
            if k < 0.25 {
                draw_poly(px, py, 14, 9.0 + k * 40.0, 0.0, fade(tuft, 0.35));
            } else if k < 0.7 {
                for d in [-4.0, 0.0, 4.0] {
                    draw_line(px, py, px + d, py - 8.0, 2.0, tuft);
                }
            }
            x += 58.0;
        }
        y += 46.0;
    }
    // The river, with foam drifting down it
    let water = m(0x3f9fb0, 0x4a9fcf, 0x4f86a0);
    for (half, c) in [(map::RIVER_HALF + 5.0, edge), (map::RIVER_HALF, water), (map::RIVER_HALF * 0.55, mix(water, WHITE, 0.14))] {
        let mut y = top - 8.0;
        while y < bottom {
            draw_line(map::river(y), y, map::river(y + 9.0), y + 9.0, half * 2.0, c);
            y += 8.0;
        }
    }
    for i in 0..12 {
        let y = top + (i as f32 * 41.0 + t * 26.0) % (bottom - top);
        let x = map::river(y) + (noise(i as f32, 3.0) - 0.5) * 24.0;
        draw_line(x - 5.0, y, x + 5.0, y, 2.0, fade(WHITE, 0.55));
    }
    for (half, c) in [(map::PATH_HALF + 4.0, edge), (map::PATH_HALF, road), (map::PATH_HALF * 0.45, rut)] {
        for p in map::PATH.iter().step_by(2) {
            draw_poly(p.0, p.1, 24, half, 0.0, c);
        }
    }
    // The bridge: planks across the river where the path meets it
    let y = map::at(map::length() / 2.0).1;
    let (wide, deep) = (map::RIVER_HALF + 13.0, map::PATH_HALF + 3.0);
    let x = map::river(y);
    draw_rectangle(x - wide, y - deep, wide * 2.0, deep * 2.0, mix(WOOD, INK, 0.45));
    for i in 0..8 {
        let w = wide * 2.0 / 8.0;
        draw_rectangle(x - wide + i as f32 * w + 1.0, y - deep, w - 2.0, deep * 2.0, if i % 2 == 0 { WOOD } else { mix(WOOD, WHITE, 0.1) });
    }
    for side in [-1.0, 1.0] {
        let y = y + side * deep;
        capsule(vec2(x - wide, y), vec2(x + wide, y), 5.0, INK);
        capsule(vec2(x - wide, y), vec2(x + wide, y), 3.0, mix(WOOD, INK, 0.2));
    }
}

/// A rock or a pond on the battlefield, sized to the ground it blocks.
pub fn rock(x: f32, y: f32, size: f32) {
    let k = size / 15.0;
    draw_ellipse(x, y + 5.0 * k, 19.0 * k, 7.0 * k, 0.0, fade(INK, 0.25));
    let mut f = Fig::new(x, y + 7.0 * k, 1.0, k);
    f.poly(&[(-16.0, 0.0), (16.0, 0.0), (13.0, 13.0), (3.0, 21.0), (-9.0, 17.0)], STONE);
    f.poly(&[(-9.0, 17.0), (3.0, 21.0), (1.0, 9.0), (-8.0, 7.0)], mix(STONE, WHITE, 0.25));
    f.poly(&[(9.0, 0.0), (21.0, 0.0), (18.0, 8.0), (11.0, 8.0)], mix(STONE, INK, 0.15));
    f.draw(0.0, false);
}
pub fn bush(x: f32, y: f32, size: f32, era: f32) {
    let k = size / 12.0;
    let green = if era < 0.5 { rgb(0x7f8f3c) } else { rgb(0x3f9150) };
    draw_ellipse(x, y + 2.0 * k, 15.0 * k, 5.0 * k, 0.0, fade(INK, 0.22));
    let mut f = Fig::new(x, y + 4.0 * k, 1.0, k);
    f.dot(-8.0, 6.0, 6.5, mix(green, INK, 0.12));
    f.dot(8.0, 6.0, 6.5, mix(green, INK, 0.12));
    f.dot(0.0, 9.0, 8.5, green);
    f.draw(0.0, false);
    draw_poly(x - 2.0 * k, y - 8.0 * k, 12, 2.6 * k, 0.0, mix(green, WHITE, 0.3));
}
pub fn flowers(x: f32, y: f32, size: f32) {
    let c = [CREAM, rgb(0xf08a7a), rgb(0xf6cf5a)][(x as usize) % 3];
    for (dx, dy) in [(-0.9, 0.1), (0.0, -0.6), (0.8, 0.2), (0.1, 0.7)] {
        let (px, py) = (x + dx * size, y + dy * size);
        draw_poly(px, py, 10, 3.6, 0.0, fade(INK, 0.55));
        draw_poly(px, py, 10, 2.6, 0.0, c);
        draw_poly(px, py, 8, 1.1, 0.0, BRASS);
    }
}
pub fn pond(x: f32, y: f32, size: f32, t: f32) {
    let k = size / 27.0;
    draw_ellipse(x, y, 34.0 * k, 21.0 * k, 0.0, rgb(0x8a6a3c));
    draw_ellipse(x, y + 1.0, 30.0 * k, 17.0 * k, 0.0, rgb(0x4a9fbf));
    let ring = (t * 0.35).fract();
    draw_ellipse_lines(x - 6.0 * k, y, 16.0 * k * ring, 8.0 * k * ring, 0.0, 1.5, fade(WHITE, 0.7 * (1.0 - ring)));
    for (dx, dy) in [(14.0, 5.0), (8.0, -7.0)] {
        draw_ellipse(x + dx * k, y + dy * k, 5.5 * k, 3.5 * k, 0.0, rgb(0x3c8f55));
    }
    let mut f = Fig::new(x - 25.0 * k, y + 6.0 * k, 1.0, k);
    for (dx, h) in [(-3.0, 20.0), (2.0, 27.0), (7.0, 17.0)] {
        f.cap((dx, 0.0), (dx, h), 0.9, rgb(0x5c7a38));
        f.cap((dx, h), (dx, h + 5.0), 2.2, WOOD);
    }
    f.draw(0.0, false);
}

/// A tree on the battlefield, sized to the ground it blocks.
pub fn tree(x: f32, y: f32, size: f32, era: f32) {
    let k = size / 20.0;
    draw_ellipse(x, y + 4.0 * k, 18.0 * k, 7.0 * k, 0.0, fade(INK, 0.25));
    let mut f = Fig::new(x, y + 5.0 * k, 1.0, k);
    if era < 0.5 {
        f.cap((0.0, 0.0), (3.0, 26.0), 3.0, rgb(0x7a4327));
        f.cap((-14.0, 30.0), (18.0, 30.0), 7.0, rgb(0x7d8238));
        f.cap((-4.0, 39.0), (10.0, 39.0), 6.0, rgb(0x98973f));
    } else {
        f.cap((0.0, 0.0), (0.0, 14.0), 3.5, rgb(0x7a4f33));
        f.dot(-9.0, 22.0, 10.0, rgb(0x2f7a48));
        f.dot(9.0, 22.0, 10.0, rgb(0x2f7a48));
        f.dot(0.0, 33.0, 12.0, rgb(0x3c8f55));
    }
    f.draw(0.0, false);
}

/// A roulette wheel. `turn` is its rotation, `ball` the ball's angle and distance out (1 is the rim).
pub fn wheel(x: f32, y: f32, rad: f32, turn: f32, ball: Option<(f32, f32)>) {
    draw_poly(x, y, 48, rad + 3.0, 0.0, INK);
    draw_poly(x, y, 48, rad, 0.0, rgb(0x8a4a26));
    draw_poly(x, y, 48, rad * 0.86, 0.0, GOLD);
    let slice = std::f32::consts::TAU / WHEEL.len() as f32;
    let at = |a: f32, d: f32| vec2(x + a.cos() * d, y + a.sin() * d);
    for (i, n) in WHEEL.iter().enumerate() {
        let a = turn + (i as f32 - 0.5) * slice;
        let c = if *n == 0 { rgb(0x1f8a56) } else if is_red(*n) { rgb(0xc4261d) } else { rgb(0x26161c) };
        draw_triangle(vec2(x, y), at(a, rad * 0.83), at(a + slice * 0.96, rad * 0.83), c);
    }
    draw_poly(x, y, 40, rad * 0.52, 0.0, GOLD);
    draw_poly(x, y, 40, rad * 0.48, 0.0, rgb(0x8a4a26));
    if let Some((a, d)) = ball {
        let p = at(a, rad * d);
        draw_poly(p.x, p.y, 16, 5.5, 0.0, INK);
        draw_poly(p.x, p.y, 16, 4.2, 0.0, WHITE);
    }
}

/// `front` is where the base meets the lane. The player's base is a casino.
pub fn base(side: Side, age: usize, front: f32, ground: f32, size: f32, hurt: f32, t: f32) {
    let d = side.dir();
    let mut f = Fig::new(front, ground, d, size);
    let c = team(side);
    let door = rgb(0x3a1a1c);
    if age == 0 {
        f.poly(&[(-190.0, 0.0), (0.0, 0.0), (-6.0, 60.0), (-22.0, 104.0), (-60.0, 140.0), (-120.0, 146.0), (-190.0, 130.0)], STONE);
        f.poly(&[(-190.0, 0.0), (-104.0, 0.0), (-120.0, 80.0), (-190.0, 104.0)], mix(STONE, INK, 0.18));
        f.poly(&[(-28.0, 80.0), (-14.0, 60.0), (-26.0, 50.0), (-44.0, 66.0)], mix(STONE, WHITE, 0.2));
        f.poly(&[(-82.0, 0.0), (-24.0, 0.0), (-26.0, 44.0), (-40.0, 62.0), (-64.0, 62.0), (-80.0, 44.0)], door);
        f.cap((-88.0, 0.0), (-84.0, 58.0), 4.0, BONE);
        f.cap((-18.0, 0.0), (-20.0, 58.0), 4.0, BONE);
    } else if age == 2 {
        let wall = rgb(0x8f929c);
        f.poly(&[(-190.0, 0.0), (0.0, 0.0), (-10.0, 112.0), (-190.0, 112.0)], wall);
        f.poly(&[(-190.0, 110.0), (0.0, 110.0), (-8.0, 128.0), (-190.0, 128.0)], mix(wall, INK, 0.25));
        f.poly(&[(-190.0, 128.0), (-96.0, 128.0), (-102.0, 158.0), (-190.0, 158.0)], wall);
        for x in [-176.0, -152.0, -128.0] {
            f.poly(&[(x, 136.0), (x + 15.0, 136.0), (x + 15.0, 148.0), (x, 148.0)], rgb(0xffe28a));
        }
        f.poly(&[(-86.0, 0.0), (-20.0, 0.0), (-20.0, 56.0), (-86.0, 56.0)], door);
        for y in [14.0, 28.0, 42.0] {
            f.cap((-82.0, y), (-24.0, y), 1.6, STEEL);
        }
        for x in [-80.0, -58.0, -36.0] {
            f.poly(&[(x, 58.0), (x + 9.0, 58.0), (x + 16.0, 66.0), (x + 7.0, 66.0)], GOLD);
        }
    } else {
        let wall = rgb(0xa9a39a);
        f.poly(&[(-190.0, 0.0), (0.0, 0.0), (0.0, 124.0), (-190.0, 124.0)], wall);
        for i in 0..6 {
            let x = -12.0 - i as f32 * 32.0;
            f.poly(&[(x - 9.0, 124.0), (x + 9.0, 124.0), (x + 9.0, 142.0), (x - 9.0, 142.0)], wall);
        }
        for (x, y) in [(-12.0, 30.0), (-20.0, 88.0), (-104.0, 104.0), (-112.0, 52.0), (-100.0, 18.0)] {
            f.poly(&[(x - 8.0, y), (x + 8.0, y), (x + 8.0, y + 8.0), (x - 8.0, y + 8.0)], mix(wall, INK, 0.12));
        }
        f.poly(&[(-82.0, 0.0), (-24.0, 0.0), (-24.0, 44.0), (-38.0, 62.0), (-68.0, 62.0), (-82.0, 44.0)], door);
        for x in [-68.0, -53.0, -38.0] {
            f.cap((x, 0.0), (x, 56.0), 1.4, STEEL);
        }
    }
    // Flag
    let wave = (t * 3.0).sin() * 4.0;
    f.cap((-112.0, 140.0), (-112.0, 205.0), 2.2, WOOD);
    f.poly(&[(-110.0, 203.0), (-70.0, 194.0 + wave), (-110.0, 180.0)], c);
    f.draw(hurt * 0.5, false);
    if side == Side::Enemy {
        symbol(Sym::Skull, front + 53.0 * size, ground - 90.0 * size, 0.62 * size, age);
    }
}

/// Chasing light bulbs along a rectangle.
pub fn bulbs(x: f32, y: f32, w: f32, h: f32, gap: f32, t: f32, wild: bool) {
    let (nx, ny) = ((w / gap).round() as i32, (h / gap).round() as i32);
    let mut pts = vec![];
    for i in 0..nx {
        pts.push((x + w * i as f32 / nx as f32, y));
    }
    for i in 0..ny {
        pts.push((x + w, y + h * i as f32 / ny as f32));
    }
    for i in 0..nx {
        pts.push((x + w - w * i as f32 / nx as f32, y + h));
    }
    for i in 0..ny {
        pts.push((x, y + h - h * i as f32 / ny as f32));
    }
    let speed = if wild { 12.0 } else { 2.5 };
    for (i, (px, py)) in pts.iter().enumerate() {
        let lit = (i as i32 + (t * speed) as i32) % 3 == 0;
        if lit {
            draw_poly(*px, *py, 14, 8.0, 0.0, fade(rgb(0xffe28a), 0.3));
        }
        draw_poly(*px, *py, 12, 4.2, 0.0, if lit { rgb(0xfff3c4) } else { rgb(0xb06a2a) });
    }
}
