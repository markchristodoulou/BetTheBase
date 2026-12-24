//! All the pictures, built from simple outlined shapes. Nothing here changes the game.

use macroquad::prelude::*;
use sim::cards::{is_red, WHEEL};
use sim::{map, Class, Hero, Kind, Side, Sym, TowerKind, KINDS};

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
const BRONZE: Color = rgb(0xc17f3a);
const GUNMETAL: Color = rgb(0x5d5864);
const SUIT: Color = rgb(0xe9edf2);
const DARK: Color = rgb(0x26304a);

/// Light of the Space Age: teal for the player, red for the enemy.
fn glow(cloth: Color) -> Color {
    mix(cloth, WHITE, 0.4)
}
/// The colour for this age out of six, blending while one age turns into the next.
fn aged(era: f32, colours: [u32; 6]) -> Color {
    let i = (era.max(0.0) as usize).min(5);
    mix(rgb(colours[i]), rgb(colours[(i + 1).min(5)]), (era - i as f32).clamp(0.0, 1.0))
}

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
    pub fn beam(x: f32, y: f32, dir: f32) -> Fig {
        let mut f = Fig::new(x, y, dir, 0.5);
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
    /// A three-horned dinosaur that charges at walls.
    fn dinosaur(&mut self, cloth: Color, walk: f32, swing: f32) {
        let p = Fig::thrust(swing) * 12.0;
        let (skin, belly) = (rgb(0x7fa650), rgb(0xb9cf86));
        let dark = mix(skin, INK, 0.22);
        let g = (walk * 0.14).sin() * 6.0;
        // Tail, far legs, near legs
        self.cap((-24.0, 28.0), (-38.0, 20.0), 6.0, skin);
        self.cap((-38.0, 20.0), (-50.0, 17.0 + g * 0.4), 3.0, skin);
        for (x, d) in [(-12.0, -g), (13.0, g)] {
            self.cap((x, 18.0), (x + d, 5.0), 5.0, dark);
        }
        self.cap((-15.0, 28.0), (10.0, 28.0), 14.0, skin);
        self.cap((-13.0, 19.0), (9.0, 19.0), 5.0, belly);
        for (x, d) in [(-19.0, g), (6.0, -g)] {
            self.cap((x, 20.0), (x + d, 5.5), 5.5, skin);
            self.cap((x + d + 2.0, 2.5), (x + d + 5.0, 2.5), 1.6, BONE);
        }
        // Saddle cloth and spots
        self.poly(&[(-17.0, 43.0), (3.0, 43.0), (5.0, 25.0), (-19.0, 25.0)], cloth);
        self.cap((-18.0, 26.0), (4.0, 26.0), 1.5, GOLD);
        for (x, y) in [(-26.0, 33.0), (-24.0, 25.0), (-29.0, 27.0)] {
            self.dot(x, y, 2.0, dark);
        }
        // Frill with a row of points, then the head lowered for the charge
        let (x, y) = (22.0 + p, 34.0 - p * 0.35);
        let frill = rgb(0xd9793a);
        for (dx, dy) in [(-14.0, 6.0), (-12.0, 16.0), (-4.0, 22.0), (5.0, 22.0)] {
            self.dot(x + dx, y + dy, 3.2, BONE);
        }
        self.cap((x - 3.0, y + 6.0), (x, y + 9.0), 13.0, frill);
        self.cap((x - 2.0, y + 6.0), (x + 1.0, y + 8.0), 8.0, mix(frill, INK, 0.18));
        self.cap((x + 4.0, y), (x + 17.0, y - 6.0), 9.0, skin);
        self.poly(&[(x + 18.0, y - 1.0), (x + 29.0, y - 9.0), (x + 25.0, y - 17.0), (x + 15.0, y - 14.0)], BONE);
        self.cap((x + 9.0, y - 12.0), (x + 18.0, y - 12.0), 0.8, INK);
        self.eye(x + 10.0, y + 1.0);
        self.poly(&[(x + 3.0, y + 9.0), (x + 9.0, y + 6.0), (x + 29.0, y + 21.0)], BONE);
        self.poly(&[(x + 10.0, y + 7.0), (x + 15.0, y + 3.0), (x + 34.0, y + 15.0)], BONE);
        self.poly(&[(x + 18.0, y + 1.0), (x + 24.0, y - 4.0), (x + 29.0, y + 6.0)], BONE);
    }
    /// Turning wheels with a bolt in the middle.
    fn wheels(&mut self, at: &[f32], r: f32, walk: f32, rim: Color) {
        for x in at {
            self.dot(*x, r, r, rim);
            let (c, s) = ((walk * 0.12).cos() * r * 0.7, (walk * 0.12).sin() * r * 0.7);
            self.cap((x - c, r - s), (x + c, r + s), 1.2, INK);
            self.dot(*x, r, r * 0.3, STEEL);
        }
    }
    /// A dinosaur, then a siege tower, then a wrecking ball.
    fn ram(&mut self, age: usize, cloth: Color, walk: f32, swing: f32) {
        let hit = Fig::thrust(swing);
        if age == 0 {
            self.dinosaur(cloth, walk, swing);
        } else if age == 1 {
            // A tower on wheels, with a bridge that slams down on the wall
            let dark = mix(WOOD, INK, 0.25);
            self.poly(&[(-26.0, 8.0), (24.0, 8.0), (18.0, 62.0), (-20.0, 62.0)], WOOD);
            for y in [20.0, 33.0, 46.0] {
                self.cap((-23.0 + y * 0.09, y), (21.0 - y * 0.09, y), 1.2, dark);
            }
            self.poly(&[(-14.0, 48.0), (7.0, 48.0), (7.0, 26.0), (-3.5, 18.0), (-14.0, 26.0)], cloth);
            self.dot(-3.5, 35.0, 4.0, GOLD);
            for x in [-19.0, -7.0, 5.0, 16.0] {
                self.poly(&[(x - 4.0, 60.0), (x + 4.0, 60.0), (x + 4.0, 69.0), (x - 4.0, 69.0)], dark);
            }
            let a = 1.45 - 1.35 * hit;
            let tip = (20.0 + 30.0 * a.cos(), 34.0 + 30.0 * a.sin());
            self.cap((19.0, 60.0), tip, 0.9, STEEL);
            self.cap((20.0, 34.0), tip, 3.6, mix(WOOD, WHITE, 0.2));
            self.cap(tip, (tip.0 + 5.0 * a.cos() + 3.0, tip.1 + 5.0 * a.sin() - 3.0), 2.4, STEEL);
            self.wheels(&[-19.0, 0.0, 18.0], 8.0, walk, dark);
        } else {
            // A crane on tracks that swings a ball
            let iron = rgb(0x5d5864);
            self.cap((-26.0, 8.0), (10.0, 8.0), 8.0, rgb(0x4a4650));
            for i in 0..3 {
                let x = -25.0 + i as f32 * 17.0;
                self.dot(x, 8.0, 4.5, STEEL);
                let a = walk * 0.12;
                self.dot(x + 2.3 * a.cos(), 8.0 + 2.3 * a.sin(), 1.3, INK);
            }
            let top = (24.0, 68.0);
            self.cap((-2.0, 26.0), top, 3.2, iron);
            self.cap((-20.0, 42.0), top, 0.9, iron);
            self.poly(&[(-34.0, 17.0), (8.0, 17.0), (8.0, 32.0), (-34.0, 32.0)], GOLD);
            for x in [-30.0, -22.0] {
                self.poly(&[(x, 18.0), (x + 4.0, 18.0), (x + 8.0, 31.0), (x + 4.0, 31.0)], INK);
            }
            self.poly(&[(-14.0, 32.0), (8.0, 32.0), (4.0, 50.0), (-14.0, 50.0)], cloth);
            self.poly(&[(-7.0, 35.0), (5.0, 35.0), (2.5, 46.0), (-7.0, 46.0)], rgb(0xa9d3e2));
            // The ball sways on the way, and swings far out when it hits
            let a = (walk * 0.08).sin() * 0.12 + if swing > 0.0 { 1.25 * hit - 0.3 * (swing * 6.0).sin() } else { 0.0 };
            let ball = (top.0 + 40.0 * a.sin(), top.1 - 40.0 * a.cos());
            self.cap(top, ball, 1.1, iron);
            self.dot(ball.0, ball.1, 11.0, mix(iron, INK, 0.25));
            self.dot(ball.0 - 3.5, ball.1 + 4.0, 2.6, STEEL);
        }
    }

    // ---- Enemies only ----

    /// A sprinter with two knives, leaning into the run.
    fn raider(&mut self, age: usize, cloth: Color, walk: f32, swing: f32) {
        let trousers = [SKIN, rgb(0x8a5a34), rgb(0x6d4a33), rgb(0x55617a), rgb(0x4a4650), SUIT][age];
        let g = (walk * 0.17).sin() * 13.0;
        self.cap((-2.0, 17.0), (-4.0 + g, 4.0), 3.4, trousers);
        self.cap((1.0, 17.0), (1.0 - g, 4.0), 3.4, trousers);
        // Scarf streaming behind
        self.cap((3.0, 34.0), (-14.0, 37.0 + g * 0.15), 2.4, cloth);
        self.cap((-14.0, 37.0 + g * 0.15), (-24.0, 33.0 - g * 0.2), 2.0, cloth);
        self.cap((-1.0, 19.0), (5.0, 28.0), 7.5, [HAIR, BRONZE, rgb(0x4b5a48), DARK, rgb(0x3a3844), GUNMETAL][age]);
        self.face(10.0, 41.0, SKIN);
        self.cap((2.0, 47.0), (9.0, 50.0), 4.0, INK);
        self.cap((1.0, 45.0), (18.0, 45.0), 1.8, cloth);
        self.eye(15.0, 41.5);
        let stab = if swing > 0.0 { (1.0 - (swing - 0.5).abs() * 2.0) * 9.0 } else { 0.0 };
        let blade = [BONE, BRONZE, rgb(0xe4eaec), rgb(0xe4eaec), rgb(0xe4eaec), glow(cloth)][age];
        for (x, y, reach) in [(12.0, 22.0, stab), (15.0, 29.0, 9.0 - stab)] {
            self.cap((4.0, 28.0), (x + reach, y), 2.8, SKIN);
            self.cap((x + reach, y), (x + reach + 11.0, y + 4.0), 1.7, blade);
        }
    }
    fn brute(&mut self, age: usize, cloth: Color, walk: f32, swing: f32) {
        let push = if swing > 0.0 { (1.0 - (swing - 0.5).abs() * 2.0) * 9.0 } else { 0.0 };
        let shield = [WOOD, BRONZE, STEEL, mix(WOOD, INK, 0.25), GUNMETAL, glow(cloth)][age];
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
    /// A builder gone bad, with a hammer as big as he is.
    fn wrecker(&mut self, age: usize, cloth: Color, walk: f32, swing: f32) {
        let head = [STONE, BRONZE, STEEL, GUNMETAL, STEEL, glow(cloth)][age];
        self.legs(walk, rgb(0x5a4a3c));
        self.cap((0.0, 19.0), (0.0, 30.0), 9.5, rgb(0xd98a22));
        self.cap((-7.0, 34.0), (-3.0, 17.0), 1.7, cloth);
        self.cap((7.0, 34.0), (6.0, 17.0), 1.7, cloth);
        self.cap((-9.0, 17.0), (9.0, 17.0), 2.6, WOOD);
        self.face(2.0, 45.0, SKIN);
        self.cap((-2.0, 38.0), (7.0, 38.0), 2.6, HAIR);
        self.eye(7.5, 46.0);
        // A yellow helmet
        self.cap((-3.0, 53.0), (6.0, 53.0), 6.0, GOLD);
        self.cap((-8.0, 50.5), (15.0, 50.5), 1.8, GOLD);
        // The hammer goes from over the shoulder down to the ground
        let a = 2.1 - 1.9 * (1.0 - (swing - 0.4).abs() * 1.7).max(0.0) * if swing > 0.0 { 1.0 } else { 0.0 };
        let (c, s) = (a.cos(), a.sin());
        let (hx, hy) = (9.0, 28.0);
        let end = (hx + 30.0 * c, hy + 30.0 * s);
        self.cap((hx - 6.0 * c, hy - 6.0 * s), end, 1.9, WOOD);
        self.cap((end.0 - 8.0 * s, end.1 + 8.0 * c), (end.0 + 8.0 * s, end.1 - 8.0 * c), 6.0, head);
        self.cap((3.0, 30.0), (hx, hy), 3.2, SKIN);
    }
    fn shaman(&mut self, age: usize, cloth: Color, walk: f32, swing: f32) {
        self.legs(walk, SKIN);
        self.poly(&[(-11.0, 8.0), (11.0, 8.0), (7.0, 35.0), (-6.0, 35.0)], [rgb(0x5a3a7a), rgb(0x8a4a34), rgb(0x5a3a7a), DARK, rgb(0x4b5a48), GUNMETAL][age]);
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
        if age == 5 {
            // In space it is a saucer.
            let y = y + 6.0;
            self.cap((-9.0, y + 34.0), (9.0, y + 34.0), 13.0, rgb(0xa9d3e2));
            self.face(0.0, y + 36.0, rgb(0x8fce7a));
            self.eye(4.0, y + 37.0);
            self.cap((-30.0, y + 22.0), (30.0, y + 22.0), 9.0, GUNMETAL);
            self.cap((-34.0, y + 22.0), (34.0, y + 22.0), 3.0, cloth);
            for x in [-20.0, 0.0, 20.0] {
                self.dot(x, y + 15.0, 3.4, GOLD);
            }
        } else if age >= 3 {
            // By the Civil War it is an airship.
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
        let plate = [FUR, BRONZE, STEEL, DARK, GUNMETAL, rgb(0x8f9ab8)][age];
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
        // The Bronze Age, the Civil War and space dress everyone alike. The other ages have older pictures of their own.
        if let Some(a) = [1, 3, 5].iter().position(|a| *a == age).filter(|_| KINDS.contains(&kind)) {
            match kind {
                Kind::Heavy => self.rider(a, cloth, walk, swing),
                Kind::Ram => self.later_ram(a, cloth, walk, swing),
                Kind::Strong => self.giant(a, cloth, walk, swing),
                _ => self.soldier(kind, a, cloth, walk, swing),
            }
            return self;
        }
        let old = age / 2;
        match kind {
            Kind::Melee => self.melee(old, cloth, walk, swing),
            Kind::Ranged => self.ranged(old, cloth, walk, swing),
            Kind::Heavy => self.heavy(old, cloth, walk, swing),
            Kind::Scout => self.scout(old, cloth, walk, swing),
            Kind::Guard => self.guard(old, cloth, walk, swing),
            Kind::Healer => self.healer(old, cloth, walk, swing),
            Kind::Bomber => self.bomber(old, cloth, walk, swing),
            Kind::Strong => self.strong(old, cloth, walk, swing),
            Kind::Ram => self.ram(old, cloth, walk, swing),
            Kind::Runner => self.raider(age, cloth, walk, swing),
            Kind::Brute => self.brute(age, cloth, walk, swing),
            Kind::Shaman => self.shaman(age, cloth, walk, swing),
            Kind::Balloon => self.balloon(age, cloth, walk, swing),
            Kind::Boss => self.boss(age, cloth, walk, swing),
            Kind::Wrecker => self.wrecker(age, cloth, walk, swing),
        }
        self
    }

    // ---- The Bronze Age, the Civil War and space: `a` is 0, 1 or 2 ----

    /// Legs, body, head and hat. Returns the colour of the sleeves.
    fn dressed(&mut self, a: usize, cloth: Color, walk: f32, lean: f32) -> Color {
        let coat = mix(cloth, DARK, 0.45);
        match a {
            0 => {
                self.legs(walk, SKIN);
                self.poly(&[(-9.0, 12.0), (9.0, 12.0), (7.0 + lean, 24.0), (-7.0 + lean, 24.0)], cloth);
                self.cap((lean * 0.6, 23.0), (lean, 29.0), 8.5, BRONZE);
                self.face(2.0 + lean, 43.0, SKIN);
                self.eye(7.5 + lean, 42.5);
                let x = lean;
                self.poly(&[(x - 9.0, 36.0), (x - 9.0, 48.0), (x, 54.0), (x + 9.0, 50.0), (x + 11.0, 45.5), (x - 1.0, 45.5), (x - 3.0, 37.0)], BRONZE);
                // A crest from front to back
                self.cap((x + 6.0, 56.0), (x - 6.0, 57.0), 2.8, cloth);
                self.cap((x - 6.0, 57.0), (x - 12.0, 47.0), 2.8, cloth);
                SKIN
            }
            1 => {
                self.legs(walk, rgb(0x7f8ea6));
                self.poly(&[(-9.0, 11.0), (9.0, 11.0), (7.0 + lean, 24.0), (-7.0 + lean, 24.0)], coat);
                self.cap((lean * 0.6, 22.0), (lean, 29.0), 8.5, coat);
                self.cap((-6.0 + lean, 32.0), (7.0, 19.0), 1.5, CREAM);
                self.dot(7.0, 19.0, 1.9, GOLD);
                self.face(2.0 + lean, 43.0, SKIN);
                self.eye(7.5 + lean, 42.0);
                // A kepi, tipped forward
                let x = lean;
                self.poly(&[(x - 8.0, 47.0), (x + 10.0, 47.0), (x + 10.0, 55.0), (x - 5.0, 58.0)], coat);
                self.cap((x - 8.0, 48.0), (x + 10.0, 48.0), 1.3, GOLD);
                self.cap((x + 9.0, 46.5), (x + 15.0, 45.0), 1.6, INK);
                coat
            }
            _ => {
                self.legs(walk, SUIT);
                self.cap((-9.0 + lean, 20.0), (-9.0 + lean, 31.0), 4.5, GUNMETAL);
                self.cap((lean * 0.6, 20.0), (lean, 29.0), 9.0, SUIT);
                self.cap((-5.0 + lean, 22.0), (6.0 + lean, 22.0), 2.0, cloth);
                self.dot(1.0 + lean, 44.0, 12.0, SUIT);
                self.cap((3.0 + lean, 43.5), (8.0 + lean, 43.5), 6.0, DARK);
                self.cap((4.0 + lean, 46.5), (8.0 + lean, 46.5), 1.3, glow(cloth));
                self.cap((-4.0 + lean, 56.0), (-6.0 + lean, 63.0), 1.0, STEEL);
                self.dot(-6.0 + lean, 64.0, 2.0, cloth);
                SUIT
            }
        }
    }
    // ---- Heroes ----

    /// The figures from history. `act` runs from 1 to 0 after each shot.
    pub fn hero(mut self, hero: Hero, cloth: Color, act: f32) -> Fig {
        let up = 9.0 * act;
        let gold = GOLD;
        match hero {
            Hero::Otzi => {
                let fur = rgb(0x8a6340);
                // A grass cape, striped fur and a bearskin cap
                self.poly(&[(-15.0, 9.0), (4.0, 9.0), (4.0, 36.0), (-7.0, 36.0)], rgb(0xb79a55));
                self.legs(0.0, rgb(0x6f4c33));
                self.poly(&[(-10.0, 10.0), (10.0, 10.0), (8.0, 34.0), (-7.0, 34.0)], fur);
                for x in [-4.0, 4.0] {
                    self.cap((x, 13.0), (x, 30.0), 1.4, rgb(0xd9bd92));
                }
                self.cap((-8.0, 19.0), (9.0, 19.0), 1.8, cloth);
                self.face(2.0, 43.0, SKIN);
                self.poly(&[(-5.0, 40.0), (12.0, 40.0), (9.0, 30.0), (2.0, 27.0), (-3.0, 32.0)], HAIR);
                self.eye(7.5, 44.0);
                self.cap((-6.0, 51.0), (7.0, 52.0), 5.5, rgb(0x4d3324));
                // The copper axe
                self.cap((15.0, 17.0 + up), (20.0, 48.0 + up), 1.8, WOOD);
                self.poly(&[(17.0, 50.0 + up), (30.0, 54.0 + up), (31.0, 44.0 + up), (18.0, 45.0 + up)], rgb(0xd97b3f));
                self.cap((4.0, 28.0), (16.0, 26.0 + up), 3.2, fur);
            }
            Hero::Ramesses => {
                let skin = rgb(0xc98a55);
                self.legs(0.0, skin);
                self.poly(&[(-10.0, 10.0), (10.0, 10.0), (7.0, 23.0), (-7.0, 23.0)], CREAM);
                self.poly(&[(-3.0, 9.0), (4.0, 9.0), (3.0, 22.0), (-1.0, 22.0)], cloth);
                self.cap((0.0, 23.0), (0.0, 29.0), 8.0, skin);
                self.cap((-6.0, 33.0), (7.0, 33.0), 3.6, gold);
                // The striped headcloth with a cobra on the brow, and the false beard
                self.poly(&[(-13.0, 29.0), (-10.0, 50.0), (0.0, 57.0), (10.0, 52.0), (11.0, 47.0), (0.0, 46.0), (-3.0, 29.0)], rgb(0x2b5fa8));
                for (y, x) in [(34.0, -11.0), (40.0, -10.5), (46.0, -9.5)] {
                    self.cap((x, y), (x + 7.0, y), 1.3, gold);
                }
                self.face(3.0, 42.0, skin);
                self.cap((-7.0, 50.0), (10.0, 50.0), 1.9, gold);
                self.dot(11.0, 54.0, 2.4, gold);
                self.eye(8.0, 42.5);
                self.cap((9.0, 33.0), (10.0, 27.0), 1.8, rgb(0x2b5fa8));
                // The crook
                self.cap((17.0, 8.0 + up), (17.0, 46.0 + up), 1.7, gold);
                self.cap((17.0, 46.0 + up), (22.0, 51.0 + up), 1.7, gold);
                self.cap((22.0, 51.0 + up), (26.0, 46.0 + up), 1.7, gold);
                self.cap((5.0, 28.0), (17.0, 26.0 + up), 3.0, skin);
            }
            Hero::Joan => {
                // Her white banner flies behind her.
                self.cap((-13.0, 6.0), (-13.0, 70.0), 1.6, WOOD);
                self.poly(&[(-14.0, 69.0), (-14.0, 47.0), (-42.0, 52.0), (-35.0, 59.0), (-42.0, 66.0)], CREAM);
                self.cap((-24.0, 54.0), (-24.0, 63.0), 1.8, gold);
                self.cap((-28.0, 58.0), (-20.0, 58.0), 1.6, gold);
                self.legs(0.0, STEEL);
                self.poly(&[(-9.0, 12.0), (9.0, 12.0), (7.0, 23.0), (-7.0, 23.0)], cloth);
                self.cap((0.0, 23.0), (0.0, 29.0), 8.5, STEEL);
                self.cap((-2.0, 27.0), (5.0, 27.0), 1.2, WHITE);
                // Short hair cut like a page's
                self.cap((-6.0, 39.0), (-5.0, 48.0), 5.0, HAIR);
                self.face(2.0, 43.0, SKIN);
                self.cap((-5.0, 51.0), (7.0, 51.0), 4.0, HAIR);
                self.eye(7.5, 42.5);
                self.cap((-8.0, 28.0), (-13.0, 32.0), 3.0, STEEL);
                self.cap((16.0, 25.0 + up), (32.0, 45.0 + up), 1.8, rgb(0xe4eaec));
                self.cap((13.0, 30.0 + up), (20.0, 25.0 + up), 1.6, gold);
                self.cap((5.0, 28.0), (15.0, 24.0 + up), 3.1, STEEL);
            }
            Hero::Lincoln => {
                let black = rgb(0x2c2733);
                self.legs(0.0, black);
                self.poly(&[(-10.0, 7.0), (9.0, 7.0), (8.0, 32.0), (-7.0, 32.0)], black);
                self.poly(&[(1.0, 21.0), (8.0, 21.0), (7.0, 35.0), (3.0, 35.0)], CREAM);
                self.poly(&[(3.0, 32.0), (8.0, 34.0), (8.0, 29.0)], cloth);
                self.face(2.0, 45.0, SKIN);
                // A beard without a moustache, and the tall hat
                self.cap((-5.0, 43.0), (-1.0, 37.5), 2.6, HAIR);
                self.cap((-1.0, 37.0), (8.0, 36.5), 3.2, HAIR);
                self.eye(7.5, 46.0);
                self.poly(&[(-7.0, 52.0), (9.0, 52.0), (8.0, 76.0), (-6.0, 76.0)], black);
                self.cap((-11.0, 52.0), (13.0, 52.0), 1.8, black);
                self.cap((-5.5, 56.0), (7.5, 56.0), 1.6, cloth);
                // A speech in his hand
                self.poly(&[(14.0, 20.0 + up), (27.0, 23.0 + up), (25.0, 39.0 + up), (12.0, 36.0 + up)], CREAM);
                for y in [27.0, 31.0] {
                    self.cap((16.5, y + up), (22.0, y + 1.0 + up), 0.7, STONE);
                }
                self.cap((4.0, 29.0), (15.0, 25.0 + up), 3.2, black);
            }
            Hero::Turing => {
                // His machine, full of turning drums
                self.poly(&[(-34.0, 2.0), (-11.0, 2.0), (-11.0, 42.0), (-34.0, 42.0)], GUNMETAL);
                for i in 0..6 {
                    let (x, y) = (-28.0 + (i % 2) as f32 * 11.0, 10.0 + (i / 2) as f32 * 12.0);
                    self.dot(x, y, 3.6, [gold, cloth, rgb(0xd86a4a)][i / 2]);
                }
                let tweed = rgb(0x8a7552);
                self.legs(0.0, rgb(0x4c4a55));
                self.cap((0.0, 18.0), (0.0, 29.0), 8.5, tweed);
                self.poly(&[(2.0, 23.0), (8.0, 25.0), (7.0, 36.0), (3.0, 36.0)], CREAM);
                self.cap((6.0, 24.0), (6.0, 32.0), 1.3, cloth);
                self.face(2.0, 43.0, SKIN);
                // Dark hair with a neat parting
                self.cap((-6.0, 43.0), (-5.0, 50.0), 3.0, INK);
                self.cap((-4.0, 51.5), (9.0, 51.0), 3.4, rgb(0x3a2a2c));
                self.eye(7.5, 43.0);
                // A strip of code
                self.poly(&[(13.0, 24.0 + up), (36.0, 28.0 + up), (36.0, 35.0 + up), (13.0, 31.0 + up)], CREAM);
                for i in 0..4 {
                    self.dot(17.5 + i as f32 * 5.0, 28.4 + i as f32 * 0.9 + up, 0.9, INK);
                }
                self.cap((3.0, 28.0), (14.0, 26.0 + up), 3.1, tweed);
            }
            Hero::Armstrong => {
                // A flag on a stiff wire, since there is no wind up there
                self.cap((-17.0, 2.0), (-17.0, 66.0), 1.4, STEEL);
                self.poly(&[(-18.0, 65.0), (-18.0, 48.0), (-44.0, 48.0), (-44.0, 65.0)], cloth);
                self.dot(-31.0, 56.5, 4.0, WHITE);
                self.cap((-5.0, 15.0), (-6.0, 4.0), 5.0, SUIT);
                self.cap((5.0, 15.0), (6.0, 4.0), 5.0, SUIT);
                self.cap((-11.0, 20.0), (-11.0, 36.0), 5.5, STEEL);
                self.cap((0.0, 20.0), (0.0, 31.0), 11.0, SUIT);
                self.poly(&[(1.0, 20.0), (9.0, 20.0), (9.0, 28.0), (1.0, 28.0)], GUNMETAL);
                self.dot(3.5, 24.0, 1.4, rgb(0xd86a4a));
                self.dot(6.8, 24.0, 1.4, cloth);
                self.dot(2.0, 48.0, 13.0, SUIT);
                // The golden visor, with a glint
                self.cap((4.0, 48.0), (9.0, 48.0), 7.5, rgb(0xe0a030));
                self.cap((8.0, 52.0), (11.0, 51.0), 1.3, WHITE);
                self.cap((5.0, 30.0), (19.0, 29.0 + up), 4.6, SUIT);
                self.dot(20.0, 29.0 + up, 4.0, GUNMETAL);
            }
            Hero::Gilgamesh => {
                let skin = rgb(0xc98a55);
                self.legs(0.0, skin);
                self.poly(&[(-11.0, 9.0), (11.0, 9.0), (8.0, 24.0), (-8.0, 24.0)], rgb(0xb5603a));
                for x in [-7.0, 0.0, 7.0] {
                    self.cap((x, 9.0), (x, 6.0), 1.5, gold);
                }
                self.cap((-1.0, 24.0), (1.0, 32.0), 10.0, skin);
                self.cap((-9.0, 35.0), (8.0, 20.0), 2.6, cloth);
                self.face(2.0, 47.0, skin);
                // The long curled beard of a king of Uruk, and his horned crown
                self.poly(&[(-4.0, 45.0), (12.0, 45.0), (11.0, 28.0), (4.0, 24.0), (-2.0, 30.0)], INK);
                for y in [31.0, 36.0] {
                    self.cap((0.0, y), (9.0, y), 0.8, rgb(0x5a4a55));
                }
                self.eye(7.5, 49.0);
                self.poly(&[(-8.0, 53.0), (11.0, 53.0), (9.0, 66.0), (-6.0, 66.0)], gold);
                self.cap((-9.0, 56.0), (-14.0, 65.0), 1.9, BONE);
                self.cap((12.0, 56.0), (17.0, 65.0), 1.9, BONE);
                // A mace with a round head
                self.cap((17.0, 14.0 + up), (21.0, 40.0 + up), 1.9, WOOD);
                self.dot(22.0, 45.0 + up, 6.0, BRONZE);
                self.cap((6.0, 31.0), (18.0, 24.0 + up), 3.8, skin);
            }
            Hero::Leonidas => {
                // The red cloak
                self.poly(&[(-20.0, 5.0), (-3.0, 7.0), (4.0, 34.0), (-7.0, 35.0)], rgb(0xb3282a));
                self.legs(0.0, SKIN);
                self.poly(&[(-9.0, 11.0), (9.0, 11.0), (7.0, 23.0), (-7.0, 23.0)], rgb(0x7a4a2c));
                self.cap((0.0, 24.0), (0.0, 30.0), 8.5, SKIN);
                self.face(2.0, 44.0, SKIN);
                self.poly(&[(0.0, 41.0), (11.0, 41.0), (8.0, 31.0), (3.0, 32.0)], INK);
                self.eye(8.0, 44.5);
                self.poly(&[(-8.0, 37.0), (-8.0, 50.0), (0.0, 56.0), (9.0, 52.0), (11.0, 47.0), (0.0, 47.0), (-2.0, 37.0)], BRONZE);
                self.cap((8.0, 58.0), (-4.0, 60.0), 3.4, rgb(0xb3282a));
                self.cap((-4.0, 60.0), (-14.0, 48.0), 3.4, rgb(0xb3282a));
                // Spear and round shield
                self.cap((-12.0, 34.0 + up), (36.0, 40.0 + up), 1.6, WOOD);
                self.poly(&[(35.0, 43.5 + up), (46.0, 41.0 + up), (35.0, 37.0 + up)], STEEL);
                self.dot(14.0, 21.0, 12.0, BRONZE);
                self.dot(14.0, 21.0, 8.5, cloth);
                self.cap((10.0, 16.0), (14.0, 27.0), 1.3, CREAM);
                self.cap((14.0, 27.0), (18.0, 16.0), 1.3, CREAM);
            }
            Hero::Leonardo => {
                let robe = rgb(0x8a3a52);
                self.poly(&[(-12.0, 3.0), (12.0, 3.0), (8.0, 34.0), (-7.0, 34.0)], robe);
                self.cap((0.0, 5.0), (1.0, 30.0), 1.5, gold);
                self.cap((-8.0, 19.0), (9.0, 19.0), 1.8, cloth);
                let grey = rgb(0xd9d3cb);
                self.cap((-7.0, 34.0), (-6.0, 48.0), 4.6, grey);
                self.face(2.0, 45.0, SKIN);
                self.poly(&[(-3.0, 42.0), (12.0, 42.0), (9.0, 27.0), (3.0, 23.0), (-2.0, 30.0)], grey);
                self.eye(7.5, 46.0);
                self.cap((-6.0, 54.0), (6.0, 54.0), 5.0, rgb(0x5a2438));
                self.cap((-9.0, 52.0), (11.0, 51.0), 2.2, rgb(0x5a2438));
                // The flying screw he drew
                self.cap((24.0, 22.0 + up), (24.0, 48.0 + up), 1.5, WOOD);
                self.cap((15.0, 22.0 + up), (33.0, 22.0 + up), 1.7, WOOD);
                for (y, w) in [(32.0, 12.0), (40.0, 9.0), (47.0, 5.0)] {
                    self.poly(&[(24.0 - w, y + up), (24.0 + w, y + 3.0 + up), (24.0, y - 3.0 + up)], CREAM);
                }
                self.cap((5.0, 29.0), (18.0, 22.0 + up), 3.4, robe);
            }
            Hero::Napoleon => {
                let navy = rgb(0x2c3a66);
                self.legs(0.0, INK);
                self.cap((-3.0, 16.0), (4.0, 16.0), 5.0, CREAM);
                self.poly(&[(-15.0, 8.0), (-3.0, 12.0), (-1.0, 34.0), (-8.0, 34.0)], rgb(0x7d8288));
                self.cap((0.0, 22.0), (0.0, 29.0), 8.5, navy);
                self.poly(&[(1.0, 17.0), (8.0, 19.0), (7.0, 35.0), (2.0, 35.0)], CREAM);
                self.dot(-6.0, 33.0, 2.8, gold);
                self.face(2.0, 43.0, SKIN);
                self.cap((-5.0, 47.0), (-4.0, 42.0), 2.4, HAIR);
                self.eye(7.5, 43.0);
                // The hat, worn sideways, and a hand in the waistcoat
                self.poly(&[(-17.0, 49.0), (21.0, 49.0), (13.0, 58.0), (2.0, 64.0), (-9.0, 58.0)], INK);
                self.dot(5.0, 56.0, 3.0, cloth);
                self.dot(5.0, 56.0, 1.3, CREAM);
                self.cap((-3.0, 28.0), (4.0, 22.0), 2.8, navy);
                self.cap((5.0, 29.0), (16.0, 28.0 + up), 3.0, navy);
                self.cap((16.0, 28.0 + up), (36.0, 40.0 + up), 1.6, STEEL);
                self.cap((14.0, 31.0 + up), (19.0, 26.0 + up), 1.6, gold);
            }
            Hero::Roosevelt => {
                let khaki = rgb(0xb89a5e);
                self.legs(0.0, khaki);
                for x in [-4.0, 4.0] {
                    self.cap((x, 3.0), (x, 9.0), 3.9, HAIR);
                }
                self.cap((0.0, 19.0), (0.0, 30.0), 10.0, khaki);
                self.cap((-9.0, 19.0), (9.0, 19.0), 2.0, HAIR);
                self.poly(&[(1.0, 37.0), (10.0, 35.0), (5.0, 28.0)], cloth);
                self.face(2.0, 45.0, SKIN);
                // Glasses, moustache and the Rough Riders' hat
                self.dot(8.0, 46.5, 3.2, gold);
                self.dot(8.0, 46.5, 2.0, WHITE);
                self.eye(8.5, 46.5);
                self.cap((3.0, 40.0), (12.0, 40.0), 2.3, HAIR);
                self.cap((-13.0, 52.0), (17.0, 52.0), 2.2, rgb(0x9a7c48));
                self.poly(&[(-7.0, 53.0), (10.0, 53.0), (8.0, 64.0), (1.0, 62.0), (-5.0, 64.0)], rgb(0x9a7c48));
                self.cap((-7.0, 55.0), (10.0, 55.0), 1.4, HAIR);
                // Speak softly and carry a big stick
                self.cap((14.0, 10.0 + up), (25.0, 46.0 + up), 3.6, WOOD);
                self.dot(26.0, 49.0 + up, 5.0, WOOD);
                self.cap((6.0, 30.0), (17.0, 22.0 + up), 3.6, khaki);
            }
        }
        self
    }

    fn plus(&mut self, x: f32, y: f32, k: f32) {
        let green = rgb(0x3fbf74);
        self.cap((x - 4.0 * k, y), (x + 4.0 * k, y), 1.7 * k, green);
        self.cap((x, y - 4.0 * k), (x, y + 4.0 * k), 1.7 * k, green);
    }
    fn flash(&mut self, x: f32, y: f32, c: Color) {
        self.poly(&[(x, y), (x + 6.0, y + 6.0), (x + 14.0, y), (x + 6.0, y - 6.0)], c);
    }

    /// Everyone who walks on their own two feet and is of normal size.
    fn soldier(&mut self, kind: Kind, a: usize, cloth: Color, walk: f32, swing: f32) {
        let hit = Fig::thrust(swing);
        let light = glow(cloth);
        if kind == Kind::Scout && a == 2 {
            // Jets under the pack
            self.poly(&[(-13.0, 18.0), (-5.0, 18.0), (-13.0, 4.0)], GOLD);
        }
        let lean = if kind == Kind::Scout { 5.0 } else { 0.0 };
        let sleeve = self.dressed(a, cloth, walk, lean);
        let kick = -5.0 * swing;
        match (kind, a) {
            (Kind::Scout, 0) => {
                let x = 12.0 + hit * 10.0;
                self.cap((x - 16.0, 24.0), (x + 14.0, 29.0), 1.5, WOOD);
                self.poly(&[(x + 13.0, 32.5), (x + 23.0, 31.0), (x + 14.0, 26.0)], BRONZE);
                self.cap((5.0, 28.0), (x, 26.5), 3.0, sleeve);
            }
            (Kind::Scout, 1) => {
                // A satchel and a sabre
                self.poly(&[(-12.0, 12.0), (-1.0, 12.0), (-1.0, 22.0), (-12.0, 22.0)], WOOD);
                let x = 14.0 + hit * 9.0;
                self.cap((x, 25.0), (x + 9.0, 32.0), 1.7, rgb(0xe4eaec));
                self.cap((x + 9.0, 32.0), (x + 14.0, 41.0), 1.5, rgb(0xe4eaec));
                self.dot(x, 25.0, 2.8, GOLD);
                self.cap((5.0, 28.0), (x, 25.0), 3.0, sleeve);
            }
            (Kind::Scout, _) => {
                let x = 14.0 + hit * 9.0;
                for y in [22.0, 29.0] {
                    self.cap((x, y), (x + 13.0, y + 2.0), 1.8, light);
                }
                self.cap((5.0, 28.0), (x, 26.0), 3.2, sleeve);
            }
            (Kind::Guard, 0) => {
                let x = 11.0 + hit * 5.0;
                self.cap((-8.0 + hit * 8.0, 26.0), (30.0 + hit * 8.0, 36.0), 1.6, WOOD);
                self.poly(&[(29.0 + hit * 8.0, 40.0), (40.0 + hit * 8.0, 39.0), (31.0 + hit * 8.0, 32.0)], BRONZE);
                self.dot(x, 23.0, 14.0, BRONZE);
                self.dot(x, 23.0, 9.5, cloth);
                self.dot(x, 23.0, 3.5, GOLD);
            }
            (Kind::Guard, 1) => {
                // A wall of planks with a spade behind it
                let x = 13.0 + hit * 5.0;
                self.cap((-6.0, 20.0), (-10.0, 46.0), 1.7, WOOD);
                self.poly(&[(-15.0, 45.0), (-5.0, 47.0), (-8.0, 57.0), (-14.0, 55.0)], STEEL);
                for i in 0..3 {
                    let y = 11.0 + i as f32 * 11.0;
                    self.cap((x - 7.0, y), (x + 8.0, y), 5.0, mix(WOOD, INK, 0.08 * i as f32));
                }
                self.cap((x - 3.0, 9.0), (x - 3.0, 37.0), 1.8, GUNMETAL);
            }
            (Kind::Guard, _) => {
                let x = 17.0 + hit * 6.0;
                self.cap((3.0, 27.0), (x - 3.0, 27.0), 3.2, GUNMETAL);
                self.poly(&[(x - 4.0, 4.0), (x + 4.0, 10.0), (x + 8.0, 28.0), (x + 4.0, 46.0), (x - 4.0, 53.0), (x, 28.0)], light);
                self.cap((x - 1.0, 23.0), (x - 1.0, 32.0), 2.5, GUNMETAL);
            }
            (Kind::Ranged, 0) => {
                let x = if swing > 0.4 { 24.0 } else { 0.0 };
                if swing <= 0.4 {
                    self.cap((-18.0, 41.0), (24.0, 47.0), 1.5, WOOD);
                    self.poly(&[(23.0, 50.5), (33.0, 48.5), (24.0, 44.0)], BRONZE);
                }
                self.cap((1.0, 28.0), (-3.0 + x * 0.7, 43.0 - x * 0.5), 3.3, sleeve);
            }
            (Kind::Ranged, 1) => {
                self.cap((-6.0 + kick, 29.0), (6.0 + kick, 33.0), 3.0, WOOD);
                self.cap((6.0 + kick, 33.0), (24.0 + kick, 35.0), 2.2, WOOD);
                self.cap((10.0 + kick, 35.5), (36.0 + kick, 37.5), 1.4, STEEL);
                self.cap((1.0, 27.0), (12.0 + kick, 32.0), 3.2, sleeve);
                if swing > 0.7 {
                    self.flash(37.0 + kick, 37.5, CREAM);
                }
            }
            (Kind::Ranged, _) => {
                self.cap((-5.0 + kick, 30.0), (18.0 + kick, 32.0), 3.8, GUNMETAL);
                self.cap((18.0 + kick, 32.0), (30.0 + kick, 33.0), 2.0, light);
                self.cap((3.0 + kick, 36.0), (10.0 + kick, 36.5), 1.8, cloth);
                self.cap((1.0, 27.0), (10.0 + kick, 29.0), 3.2, sleeve);
                if swing > 0.7 {
                    self.flash(32.0 + kick, 33.0, light);
                }
            }
            (Kind::Healer, 0) => {
                self.poly(&[(-10.0, 9.0), (10.0, 9.0), (6.0, 32.0), (-6.0, 32.0)], CREAM);
                self.cap((-6.0, 31.0), (7.0, 14.0), 1.9, cloth);
                let up = 7.0 * swing;
                self.cap((3.0, 27.0), (14.0, 26.0 + up), 3.0, SKIN);
                self.poly(&[(7.0, 34.0 + up), (25.0, 34.0 + up), (20.0, 26.0 + up), (12.0, 26.0 + up)], GOLD);
                self.plus(16.0, 41.0 + up, 1.0);
            }
            (Kind::Healer, 1) => {
                self.poly(&[(-10.0, 8.0), (10.0, 8.0), (5.0, 30.0), (-5.0, 30.0)], CREAM);
                let up = 6.0 * swing;
                self.poly(&[(6.0, 10.0 + up), (24.0, 10.0 + up), (24.0, 23.0 + up), (6.0, 23.0 + up)], WOOD);
                self.dot(15.0, 16.5 + up, 6.0, CREAM);
                self.plus(15.0, 16.5 + up, 0.85);
                self.cap((2.0, 28.0), (14.0, 24.0 + up), 3.1, sleeve);
            }
            (Kind::Healer, _) => {
                let up = 5.0 * swing;
                self.cap((2.0, 28.0), (14.0, 28.0 + up), 3.1, sleeve);
                // A little helper floats above the hand.
                self.dot(20.0, 43.0 + up, 8.0, SUIT);
                self.cap((10.0, 51.0 + up), (30.0, 51.0 + up), 1.3, STEEL);
                self.plus(20.0, 43.0 + up, 0.95);
            }
            (Kind::Bomber, 2) => {
                self.cap((-10.0 + kick, 31.0), (20.0 + kick, 34.0), 5.6, GUNMETAL);
                self.dot(6.0 + kick, 33.0, 4.6, light);
                self.cap((21.0 + kick, 34.0), (25.0 + kick, 34.5), 7.0, cloth);
                self.cap((1.0, 26.0), (9.0 + kick, 28.0), 3.3, sleeve);
                if swing > 0.6 {
                    self.flash(29.0 + kick, 34.5, light);
                }
            }
            (Kind::Bomber, _) => {
                let t = 2.3 - 1.9 * hit;
                let hand = (3.0 + 15.0 * t.cos(), 29.0 + 15.0 * t.sin());
                if swing < 0.5 {
                    let (x, y) = (hand.0, hand.1 + 7.0);
                    if a == 0 {
                        self.cap((x, y - 3.0), (x, y + 2.0), 6.5, BRONZE);
                        self.cap((x - 4.0, y + 8.0), (x + 4.0, y + 8.0), 2.0, WOOD);
                    } else {
                        self.dot(x, y, 7.0, INK);
                        self.cap((x, y + 7.0), (x + 2.0, y + 9.0), 1.6, BONE);
                    }
                    self.poly(&[(x - 3.0, y + 10.0), (x + 5.0, y + 10.0), (x + 2.0, y + 21.0)], rgb(0xf0902c));
                }
                self.cap((1.0, 28.0), hand, 3.3, sleeve);
            }
            (_, 0) => {
                // Hoplite: a short sword and a round shield
                let t = 1.2 - 1.6 * hit;
                let hand = (4.0 + 13.0 * t.cos(), 28.0 + 13.0 * t.sin());
                self.cap(hand, (hand.0 + 19.0 * t.cos(), hand.1 + 19.0 * t.sin()), 2.4, BRONZE);
                self.cap((2.0, 28.0), hand, 3.4, sleeve);
                self.dot(7.0, 21.0, 9.5, cloth);
                self.dot(7.0, 21.0, 4.0, BRONZE);
            }
            (_, 1) => {
                // A musket used as a spear
                let x = hit * 12.0;
                self.cap((-10.0 + x, 23.0), (2.0 + x, 26.0), 3.0, WOOD);
                self.cap((2.0 + x, 26.0), (22.0 + x, 30.0), 1.9, WOOD);
                self.cap((22.0 + x, 31.0), (36.0 + x, 34.0), 1.3, rgb(0xe4eaec));
                self.cap((1.0, 28.0), (10.0 + x, 27.0), 3.3, sleeve);
            }
            _ => {
                let t = 1.5 - 2.0 * hit;
                let hand = (4.0 + 13.0 * t.cos(), 28.0 + 13.0 * t.sin());
                self.cap(hand, (hand.0 + 4.0 * t.cos(), hand.1 + 4.0 * t.sin()), 3.0, GUNMETAL);
                self.cap((hand.0 + 6.0 * t.cos(), hand.1 + 6.0 * t.sin()), (hand.0 + 27.0 * t.cos(), hand.1 + 27.0 * t.sin()), 2.5, light);
                self.cap((2.0, 28.0), hand, 3.5, sleeve);
            }
        }
    }

    fn horse(&mut self, x: f32, walk: f32, coat: Color) {
        let g = (walk * 0.13).sin() * 9.0;
        for (dx, d) in [(-18.0, g), (-12.0, -g), (12.0, -g), (18.0, g)] {
            self.cap((x + dx, 24.0), (x + dx + d, 4.0), 3.8, mix(coat, INK, 0.15));
        }
        self.cap((x - 27.0, 38.0), (x - 36.0, 20.0), 3.0, INK);
        self.cap((x - 15.0, 34.0), (x + 14.0, 35.0), 13.0, coat);
        self.cap((x + 18.0, 40.0), (x + 29.0, 60.0), 7.0, coat);
        self.cap((x + 29.0, 62.0), (x + 41.0, 55.0), 5.2, coat);
        self.cap((x + 17.0, 50.0), (x + 24.0, 68.0), 2.8, INK);
        self.eye(x + 33.0, 62.0);
    }
    /// Chariot, horseman and hover tank.
    fn rider(&mut self, a: usize, cloth: Color, walk: f32, swing: f32) {
        let push = Fig::thrust(swing);
        match a {
            0 => {
                self.horse(14.0, walk, rgb(0x8a5a34));
                // The driver stands behind, on two wheels.
                self.cap((-26.0, 28.0), (-26.0, 50.0), 7.5, cloth);
                self.face(-24.0, 64.0, SKIN);
                self.eye(-19.0, 64.0);
                self.poly(&[(-34.0, 62.0), (-34.0, 70.0), (-25.0, 75.0), (-15.0, 70.0), (-14.0, 67.0), (-26.0, 67.0)], BRONZE);
                self.cap((-19.0, 77.0), (-34.0, 75.0), 2.8, cloth);
                let x = push * 16.0;
                self.cap((-36.0 + x, 58.0), (18.0 + x, 50.0), 1.7, WOOD);
                self.poly(&[(18.0 + x, 54.0), (30.0 + x, 48.0), (17.0 + x, 46.0)], BRONZE);
                self.cap((-24.0, 48.0), (-8.0 + x * 0.6, 54.0), 3.2, SKIN);
                self.poly(&[(-42.0, 14.0), (-8.0, 14.0), (-4.0, 40.0), (-14.0, 38.0), (-24.0, 28.0), (-42.0, 28.0)], BRONZE);
                self.cap((-8.0, 24.0), (8.0, 30.0), 1.8, WOOD);
                self.dot(-24.0, 12.0, 12.0, WOOD);
                self.dot(-24.0, 12.0, 8.0, mix(WOOD, WHITE, 0.3));
                let t = walk * 0.1;
                for q in [0.0, 1.57] {
                    let (c, s) = ((t + q).cos() * 9.0, (t + q).sin() * 9.0);
                    self.cap((-24.0 - c, 12.0 - s), (-24.0 + c, 12.0 + s), 1.1, INK);
                }
            }
            1 => {
                let coat = mix(cloth, DARK, 0.45);
                self.horse(0.0, walk, rgb(0x6b452c));
                self.poly(&[(-16.0, 46.0), (10.0, 47.0), (12.0, 30.0), (-18.0, 30.0)], cloth);
                self.cap((-3.0, 44.0), (4.0, 24.0), 4.0, rgb(0x7f8ea6));
                self.cap((4.0, 24.0), (6.0, 19.0), 3.6, INK);
                self.cap((-4.0, 49.0), (-3.0, 62.0), 8.0, coat);
                self.cap((-9.0, 66.0), (4.0, 52.0), 1.5, CREAM);
                self.face(-1.0, 77.0, SKIN);
                self.eye(4.5, 76.5);
                self.cap((3.0, 71.5), (8.0, 72.0), 1.8, HAIR);
                self.cap((-11.0, 83.0), (12.0, 82.0), 1.8, INK);
                self.poly(&[(-8.0, 83.0), (7.0, 83.0), (5.0, 92.0), (-6.0, 92.0)], coat);
                let t = 1.5 - 1.7 * push;
                let hand = (2.0 + 15.0 * t.cos(), 60.0 + 15.0 * t.sin());
                self.cap(hand, (hand.0 + 27.0 * t.cos(), hand.1 + 27.0 * t.sin()), 2.0, rgb(0xe4eaec));
                self.dot(hand.0, hand.1, 3.4, GOLD);
                self.cap((-2.0, 62.0), hand, 3.6, coat);
            }
            _ => {
                let (light, k) = (glow(cloth), -8.0 * swing);
                let y = 4.0 + (walk * 0.08).sin() * 2.0;
                self.cap((-26.0, y + 2.0), (26.0, y + 2.0), 3.5, light);
                self.poly(&[(-40.0, y + 16.0), (-28.0, y + 6.0), (30.0, y + 6.0), (44.0, y + 16.0), (28.0, y + 30.0), (-30.0, y + 30.0)], SUIT);
                self.cap((-34.0, y + 16.0), (36.0, y + 16.0), 2.6, cloth);
                self.cap((6.0 + k, y + 42.0), (50.0 + k, y + 44.0), 4.0, GUNMETAL);
                self.cap((26.0 + k, y + 43.0), (52.0 + k, y + 44.2), 1.8, light);
                self.poly(&[(-20.0, y + 29.0), (18.0, y + 29.0), (10.0, y + 50.0), (-12.0, y + 50.0)], SUIT);
                self.cap((-6.0, y + 43.0), (6.0, y + 43.0), 4.5, DARK);
                if swing > 0.8 {
                    self.flash(56.0 + k, y + 44.0, light);
                }
            }
        }
    }
    /// Gladiator, sergeant and titan.
    fn giant(&mut self, a: usize, cloth: Color, walk: f32, swing: f32) {
        let hit = Fig::thrust(swing);
        let g = (walk * 0.13).sin() * 7.0;
        if a == 2 {
            let light = glow(cloth);
            for (x, d) in [(-10.0, g), (10.0, -g)] {
                self.cap((x, 30.0), (x + d, 7.0), 6.5, SUIT);
                self.cap((x - 3.0 + d, 4.0), (x + 7.0 + d, 4.0), 4.0, GUNMETAL);
            }
            self.poly(&[(-15.0, 28.0), (15.0, 28.0), (24.0, 62.0), (-24.0, 62.0)], SUIT);
            self.cap((-13.0, 31.0), (13.0, 31.0), 3.0, cloth);
            self.dot(3.0, 48.0, 7.0, light);
            self.dot(-23.0, 58.0, 8.5, cloth);
            self.cap((-1.0, 73.0), (5.0, 73.0), 9.5, SUIT);
            self.cap((4.0, 73.0), (11.0, 73.0), 3.0, light);
            let x = 26.0 + hit * 18.0;
            self.cap((20.0, 57.0), (x, 42.0), 5.5, GUNMETAL);
            self.dot(20.0, 58.0, 8.5, cloth);
            self.dot(x + 3.0, 41.0, 10.0, light);
            return;
        }
        let coat = mix(cloth, DARK, 0.45);
        let (skin, trousers) = if a == 0 { (SKIN, SKIN) } else { (coat, rgb(0x7f8ea6)) };
        for (x, d) in [(-7.0, g), (7.0, -g)] {
            self.cap((x, 20.0), (x + d, 5.0), 5.5, trousers);
            self.cap((x + d, 5.0), (x + d * 0.7, 10.0), 5.6, if a == 0 { BRONZE } else { INK });
        }
        self.cap((-3.0, 32.0), (3.0, 44.0), 16.0, skin);
        if a == 0 {
            self.cap((-11.0, 22.0), (11.0, 22.0), 6.0, cloth);
            self.cap((-12.0, 27.0), (13.0, 27.0), 2.8, GOLD);
            self.cap((-16.0, 45.0), (-13.0, 50.0), 7.5, BRONZE);
        } else {
            self.cap((-12.0, 25.0), (12.0, 25.0), 2.8, INK);
            self.dot(3.0, 25.0, 3.4, GOLD);
            self.cap((-14.0, 54.0), (12.0, 32.0), 2.4, CREAM);
            for y in [36.0, 43.0, 50.0] {
                self.dot(10.0, y, 1.6, GOLD);
            }
        }
        self.face(5.0, 66.0, SKIN);
        self.eye(10.0, 66.5);
        if a == 0 {
            // A wide brimmed helmet with a grille and a fin
            self.poly(&[(-7.0, 66.0), (-5.0, 77.0), (5.0, 81.0), (14.0, 77.0), (16.0, 69.0)], BRONZE);
            self.cap((-10.0, 69.0), (20.0, 69.0), 1.8, BRONZE);
            self.cap((-5.0, 82.0), (12.0, 83.0), 3.0, cloth);
        } else {
            self.poly(&[(-6.0, 70.0), (15.0, 70.0), (14.0, 79.0), (-3.0, 82.0)], coat);
            self.cap((-6.0, 71.0), (15.0, 71.0), 1.4, GOLD);
            self.cap((14.0, 69.5), (20.0, 68.0), 1.8, INK);
            self.cap((6.0, 60.5), (14.0, 60.5), 2.6, rgb(0xd8d2c4));
            self.cap((6.0, 60.0), (5.0, 68.0), 2.0, rgb(0xd8d2c4));
        }
        let ang = 1.7 - 2.1 * hit;
        let (c, s) = (ang.cos(), ang.sin());
        let hand = (13.0 + 11.0 * c, 42.0 + 11.0 * s);
        let tip = |d: f32, side: f32| (hand.0 + d * c - side * s, hand.1 + d * s + side * c);
        self.cap(tip(-10.0, 0.0), tip(30.0, 0.0), 2.6, WOOD);
        if a == 0 {
            // A trident
            self.cap(tip(30.0, -8.0), tip(30.0, 8.0), 2.0, BRONZE);
            for side in [-8.0, 0.0, 8.0] {
                self.cap(tip(30.0, side), tip(42.0, side), 1.9, BRONZE);
            }
        } else {
            self.cap(tip(32.0, -9.0), tip(32.0, 9.0), 6.5, GUNMETAL);
        }
        self.cap((8.0, 47.0), hand, 5.2, skin);
    }
    /// A Trojan horse, a war train and a star drill.
    fn later_ram(&mut self, a: usize, cloth: Color, walk: f32, swing: f32) {
        let hit = Fig::thrust(swing);
        let p = hit * 12.0;
        match a {
            0 => {
                // A wooden horse on wheels, with somebody looking out of its side
                let (wood, dark, pale) = (rgb(0xb87a45), rgb(0x7d4d2c), rgb(0xd39a60));
                self.cap((-26.0 + p, 41.0), (-35.0 + p, 24.0), 4.0, dark);
                for x in [-19.0, 14.0] {
                    self.poly(&[(x - 5.0 + p, 14.0), (x + 5.0 + p, 14.0), (x + 6.0 + p, 32.0), (x - 6.0 + p, 32.0)], dark);
                }
                self.poly(&[(6.0 + p, 34.0), (26.0 + p, 30.0), (34.0 + p, 58.0), (21.0 + p, 63.0)], wood);
                self.poly(&[(-28.0 + p, 27.0), (20.0 + p, 27.0), (24.0 + p, 47.0), (-25.0 + p, 48.0)], wood);
                for y in [33.0, 41.0] {
                    self.cap((-25.0 + p, y), (21.0 + p, y), 0.9, dark);
                }
                // Head, ears and a cropped mane
                self.poly(&[(23.0 + p, 65.0), (32.0 + p, 65.0), (48.0 + p, 52.0), (45.0 + p, 44.0), (27.0 + p, 52.0)], pale);
                self.poly(&[(23.0 + p, 64.0), (30.0 + p, 64.0), (25.0 + p, 73.0)], wood);
                for (x, y) in [(20.0, 63.0), (15.0, 56.0), (10.0, 49.0)] {
                    self.dot(x + p, y, 4.2, cloth);
                }
                self.eye(33.0 + p, 59.0);
                self.cap((41.0 + p, 48.0), (45.0 + p, 49.5), 0.9, INK);
                // The hatch
                self.poly(&[(-17.0 + p, 30.0), (-1.0 + p, 30.0), (-1.0 + p, 46.0), (-17.0 + p, 46.0)], INK);
                self.dot(-8.5 + p, 36.0, 5.0, SKIN);
                self.poly(&[(-14.0 + p, 37.0), (-3.0 + p, 37.0), (-5.0 + p, 43.0), (-12.0 + p, 43.0)], BRONZE);
                self.cap((-6.0 + p, 35.0), (-6.0 + p, 36.0), 0.9, INK);
                self.cap((-32.0 + p, 14.0), (28.0 + p, 14.0), 3.2, pale);
                self.wheels(&[-23.0 + p, 19.0 + p], 8.5, walk, dark);
            }
            1 => {
                self.cap((-22.0 + p, 24.0), (20.0 + p, 24.0), 12.0, DARK);
                self.cap((18.0 + p, 24.0), (21.0 + p, 24.0), 12.5, GUNMETAL);
                self.dot(23.0 + p, 26.0, 4.2, rgb(0xffe28a));
                for x in [-6.0, 8.0] {
                    self.cap((x + p, 13.0), (x + p, 35.0), 1.4, GOLD);
                }
                self.cap((12.0 + p, 36.0), (12.0 + p, 50.0), 4.0, GUNMETAL);
                self.cap((8.0 + p, 52.0), (16.0 + p, 52.0), 3.2, GUNMETAL);
                for n in 0..2 {
                    let puff = (walk * 0.05 + n as f32 * 0.5).fract();
                    self.dot(9.0 + p - puff * 16.0, 58.0 + puff * 9.0, 2.5 + puff * 3.5, rgb(0xd8d2c4));
                }
                self.poly(&[(-36.0 + p, 14.0), (-14.0 + p, 14.0), (-14.0 + p, 48.0), (-36.0 + p, 48.0)], cloth);
                self.poly(&[(-31.0 + p, 30.0), (-19.0 + p, 30.0), (-19.0 + p, 42.0), (-31.0 + p, 42.0)], CREAM);
                self.cap((-39.0 + p, 50.0), (-11.0 + p, 50.0), 2.8, INK);
                self.poly(&[(30.0 + p, 3.0), (47.0 + p, 3.0), (34.0 + p, 24.0), (30.0 + p, 24.0)], RED);
                for x in [36.0, 41.0] {
                    self.cap((x + p, 5.0), (x - 4.0 + p, 14.0), 1.0, CREAM);
                }
                self.wheels(&[-26.0 + p, -6.0 + p, 13.0 + p], 8.0, walk, RED);
            }
            _ => {
                // A hovering drill that spins faster in the wall
                let light = glow(cloth);
                let y = 5.0 + (walk * 0.08).sin() * 2.0;
                self.cap((-26.0, y), (2.0, y), 3.2, light);
                self.poly(&[(-38.0, y + 14.0), (-30.0, y + 6.0), (8.0, y + 6.0), (12.0, y + 38.0), (-24.0, y + 40.0), (-36.0, y + 30.0)], SUIT);
                self.cap((-30.0, y + 13.0), (6.0, y + 13.0), 2.4, cloth);
                self.cap((-16.0, y + 37.0), (-6.0, y + 37.0), 9.0, rgb(0x8fc6de));
                self.dot(-10.0, y + 36.0, 5.0, SKIN);
                self.eye(-7.0, y + 36.5);
                self.cap((12.0 + p * 0.5, y + 7.0), (12.0 + p * 0.5, y + 37.0), 4.0, GUNMETAL);
                let (base, tip, mid) = (15.0 + p * 0.5, 48.0 + p, y + 22.0);
                self.poly(&[(base, mid - 17.0), (tip, mid), (base, mid + 17.0)], STEEL);
                let turn = (walk * 0.03 + swing * 3.0).fract();
                for i in 0..4 {
                    let d = (i as f32 + turn) / 4.0;
                    let (x, h) = (base + (tip - base) * d, 15.5 * (1.0 - d));
                    self.cap((x, mid - h), (x + (tip - base) * 0.12 * (1.0 - d), mid + h * 0.8), 1.7, light);
                }
                if swing > 0.2 {
                    self.dot(tip + 3.0, mid, 3.0, WHITE);
                }
            }
        }
    }

    fn later_tower(&mut self, kind: TowerKind, a: usize, cloth: Color, kick: f32) {
        let light = glow(cloth);
        let k = -5.0 * kick;
        // What it stands on
        match a {
            0 => self.poly(&[(-17.0, 0.0), (17.0, 0.0), (14.0, 12.0), (-14.0, 12.0)], rgb(0xd9b27c)),
            1 => {
                for (x, y) in [(-12.0, 4.0), (0.0, 4.0), (12.0, 4.0)] {
                    self.cap((x - 4.0, y), (x + 4.0, y), 4.5, rgb(0xc9b07a));
                }
            }
            _ => {
                self.cap((-15.0, 4.0), (15.0, 4.0), 4.0, GUNMETAL);
                self.cap((-11.0, 9.0), (11.0, 9.0), 2.0, light);
            }
        }
        match (kind, a) {
            (TowerKind::Spear, 0) => {
                for x in [-10.0, 10.0] {
                    self.cap((x, 12.0), (x, 30.0), 3.2, rgb(0xeed6ab));
                }
                self.poly(&[(-15.0, 29.0), (15.0, 29.0), (15.0, 35.0), (-15.0, 35.0)], rgb(0xd9b27c));
                self.cap((0.0, 38.0), (0.0, 46.0), 6.5, cloth);
                self.dot(1.0, 57.0, 7.5, SKIN);
                self.cap((5.0, 56.0), (5.0, 58.0), 1.2, INK);
                self.cap((-6.0, 62.0), (7.0, 62.0), 3.4, BRONZE);
                let x = kick * 14.0;
                self.cap((-14.0 + x, 52.0), (20.0 + x, 48.0), 1.5, WOOD);
                self.cap((20.0 + x, 48.0), (25.0 + x, 47.4), 2.2, BRONZE);
            }
            (TowerKind::Spear, 1) => {
                self.cap((-4.0, 9.0), (0.0, 24.0), 2.6, WOOD);
                self.dot(-3.0, 13.0, 9.0, WOOD);
                self.dot(-3.0, 13.0, 3.0, cloth);
                for y in [25.0, 29.0, 33.0] {
                    self.cap((2.0 + k, y), (29.0 + k, y + 1.0), 1.6, BRONZE);
                }
                self.cap((-8.0 + k, 29.0), (4.0 + k, 29.0), 6.5, BRONZE);
                self.cap((-14.0 + k, 29.0), (-17.0 + k, 36.0), 1.6, INK);
                if kick > 0.5 {
                    self.flash(31.0, 30.0, GOLD);
                }
            }
            (TowerKind::Spear, _) => {
                self.cap((0.0, 11.0), (0.0, 26.0), 4.5, SUIT);
                self.cap((-8.0 + k, 36.0), (8.0 + k, 36.0), 8.5, SUIT);
                self.dot(-5.0 + k, 37.0, 4.0, cloth);
                self.cap((14.0 + k, 36.0), (31.0 + k, 36.0), 2.6, light);
                if kick > 0.5 {
                    self.flash(33.0, 36.0, light);
                }
            }
            (TowerKind::Boulder, 0) => {
                self.cap((-14.0, 14.0), (12.0, 14.0), 3.0, WOOD);
                self.cap((-6.0, 14.0), (0.0, 32.0), 2.6, WOOD);
                self.cap((8.0, 14.0), (0.0, 32.0), 2.6, WOOD);
                let t = 2.7 - 1.7 * kick;
                let end = (26.0 * t.cos(), 28.0 + 26.0 * t.sin());
                self.cap((-end.0 * 0.4, 28.0 - 10.0 * t.sin()), end, 2.4, WOOD);
                self.dot(end.0, end.1 + 3.0, 7.0, STONE);
                self.dot(0.0, 31.0, 4.0, BRONZE);
            }
            (TowerKind::Boulder, 1) => {
                self.cap((-22.0, 9.0), (-4.0, 16.0), 3.0, WOOD);
                self.cap((-10.0 + k, 18.0), (22.0 + k, 33.0), 6.5, GUNMETAL);
                self.cap((-12.0 + k, 17.0), (-4.0 + k, 21.0), 8.5, DARK);
                self.dot(-2.0, 12.0, 11.0, WOOD);
                self.dot(-2.0, 12.0, 4.0, cloth);
                if kick > 0.6 {
                    self.flash(28.0, 36.0, CREAM);
                }
            }
            (TowerKind::Boulder, _) => {
                self.cap((-6.0, 14.0), (6.0, 14.0), 7.0, SUIT);
                self.cap((-8.0 + k, 20.0), (14.0 + k, 42.0), 8.0, SUIT);
                self.cap((-1.0 + k, 27.0), (7.0 + k, 35.0), 4.5, light);
                self.cap((17.0 + k, 45.0), (18.0 + k, 46.0), 9.5, cloth);
                self.dot(19.0 + k, 47.0, 4.5 + 3.0 * kick, light);
            }
            (TowerKind::Tar, 0) => {
                for (x, c) in [(-9.0, BRONZE), (9.0, rgb(0xb5603a))] {
                    self.cap((x, 18.0), (x, 28.0), 8.0, c);
                    self.cap((x - 6.0, 23.0), (x + 6.0, 23.0), 1.8, cloth);
                    self.cap((x - 4.0, 38.0), (x + 4.0, 38.0), 2.6, rgb(0x3b2a35));
                }
                self.dot(-9.0, 42.0 + kick * 10.0, 3.0, rgb(0x3b2a35));
            }
            (TowerKind::Tar, 1) => {
                self.cap((-8.0, 18.0), (-8.0, 32.0), 9.5, BRONZE);
                self.cap((-16.0, 24.0), (0.0, 24.0), 1.8, INK);
                self.dot(-8.0, 33.0, 4.0, CREAM);
                self.cap((2.0, 28.0), (20.0, 32.0), 3.2, GUNMETAL);
                for i in 0..3 {
                    let d = i as f32;
                    self.dot(25.0 + d * (6.0 + kick * 4.0), 33.0 + d * 2.0, 3.0 + d * 1.4, rgb(0xe8eef0));
                }
            }
            (TowerKind::Tar, _) => {
                self.cap((-4.0, 14.0), (-4.0, 30.0), 8.5, SUIT);
                self.cap((-9.0, 22.0), (1.0, 22.0), 2.2, cloth);
                self.poly(&[(0.0, 30.0), (22.0, 24.0), (22.0, 46.0), (0.0, 40.0)], GUNMETAL);
                self.cap((22.0, 26.0), (22.0, 44.0), 3.0, rgb(0xbfeaff));
                for (x, y) in [(31.0, 40.0), (33.0, 28.0), (38.0, 35.0)] {
                    self.dot(x + kick * 6.0, y, 2.6, WHITE);
                }
            }
            // Storm towers. The helpers have pictures of their own.
            _ => {
                let spark = rgb(0x8fe3ff);
                let pole = [BRONZE, WOOD, SUIT][a];
                self.cap((0.0, 11.0), (0.0, 50.0), 3.4, pole);
                match a {
                    0 => self.poly(&[(-11.0, 40.0), (11.0, 40.0), (0.0, 26.0)], cloth),
                    1 => {
                        for y in [36.0, 45.0] {
                            self.cap((-14.0, y), (14.0, y), 2.0, WOOD);
                            for x in [-12.0, 12.0] {
                                self.dot(x, y + 4.0, 2.8, rgb(0xa9d3e2));
                            }
                        }
                    }
                    _ => {
                        for (y, w) in [(22.0, 13.0), (32.0, 10.0), (42.0, 7.0)] {
                            self.cap((-w, y), (w, y), 2.0, light);
                        }
                    }
                }
                self.dot(0.0, 56.0, 7.5 + kick * 2.0, mix(spark, WHITE, kick));
                if kick > 0.2 {
                    for (x, y) in [(-15.0, 64.0), (15.0, 62.0), (-12.0, 48.0), (13.0, 47.0)] {
                        self.cap((x * 0.55, 56.0 + (y - 56.0) * 0.55), (x, y), 1.1, spark);
                    }
                }
            }
        }
    }

    /// Towers that only help. They keep their shape and are rebuilt from the stuff of each age.
    fn helper(&mut self, kind: TowerKind, age: usize, cloth: Color) {
        let stuff = [WOOD, rgb(0xd9b27c), rgb(0xa9a39a), rgb(0xa8573c), rgb(0x8f929c), SUIT][age];
        let metal = [STONE, BRONZE, STEEL, GUNMETAL, STEEL, glow(cloth)][age];
        self.poly(&[(-19.0, 0.0), (19.0, 0.0), (16.0, 8.0), (-16.0, 8.0)], mix(stuff, INK, 0.2));
        match kind {
            TowerKind::Forge => {
                // A chimney over a fire, and an anvil with a hammer on it
                self.poly(&[(-17.0, 8.0), (0.0, 8.0), (-2.0, 32.0), (-15.0, 32.0)], stuff);
                self.poly(&[(-14.0, 30.0), (-5.0, 30.0), (-6.0, 52.0), (-13.0, 52.0)], stuff);
                self.cap((-14.0, 52.0), (-5.0, 52.0), 2.2, cloth);
                let fire = if age == 5 { glow(cloth) } else { rgb(0xf0802c) };
                self.poly(&[(-13.0, 10.0), (-4.0, 10.0), (-5.0, 18.0), (-8.5, 25.0), (-12.0, 18.0)], fire);
                self.dot(-8.5, 13.5, 2.5, GOLD);
                self.poly(&[(6.0, 8.0), (15.0, 8.0), (13.0, 16.0), (18.0, 22.0), (1.0, 22.0), (8.0, 16.0)], metal);
                self.cap((9.0, 28.0), (19.0, 42.0), 1.7, WOOD);
                self.cap((5.0, 31.0), (13.0, 25.5), 3.6, metal);
            }
            TowerKind::Drum => {
                // A flag over a drum
                self.cap((-13.0, 8.0), (-13.0, 66.0), 1.9, if age > 3 { metal } else { WOOD });
                self.poly(&[(-12.0, 65.0), (17.0, 60.0), (10.0, 53.0), (17.0, 45.0), (-12.0, 42.0)], cloth);
                self.dot(-1.0, 54.0, 4.4, GOLD);
                self.poly(&[(-7.0, 9.0), (17.0, 9.0), (18.0, 28.0), (-8.0, 28.0)], stuff);
                for x in [-4.0, 4.0, 12.0] {
                    self.cap((x, 11.0), (x + 3.0, 26.0), 0.9, metal);
                }
                self.cap((-7.0, 29.0), (17.0, 29.0), 3.0, CREAM);
                self.cap((-7.0, 9.0), (17.0, 9.0), 2.0, metal);
                self.cap((2.0, 33.0), (13.0, 41.0), 1.4, WOOD);
                self.dot(1.0, 32.5, 2.6, metal);
            }
            _ => {
                // A little shop under an awning, with gold in the window
                self.poly(&[(-15.0, 8.0), (15.0, 8.0), (15.0, 34.0), (-15.0, 34.0)], stuff);
                self.poly(&[(-10.0, 11.0), (10.0, 11.0), (10.0, 25.0), (-10.0, 25.0)], INK);
                for (x, y) in [(-5.0, 14.0), (0.0, 14.0), (5.0, 14.0), (-2.5, 19.0), (2.5, 19.0)] {
                    self.dot(x, y, 2.6, GOLD);
                }
                for i in 0..4 {
                    let x = -18.0 + i as f32 * 9.0;
                    self.poly(&[(x, 29.0), (x + 9.0, 29.0), (x * 0.8 + 7.0, 39.0), (x * 0.8, 39.0)], if i % 2 == 0 { cloth } else { CREAM });
                }
                self.cap((0.0, 39.0), (0.0, 45.0), 1.6, metal);
                self.dot(0.0, 52.0, 9.0, GOLD);
                self.dot(0.0, 52.0, 5.5, BRASS);
                self.poly(&[(0.0, 56.0), (3.0, 52.0), (0.0, 48.0), (-3.0, 52.0)], GOLD);
            }
        }
    }

    /// `kick` is 1 just after firing.
    pub fn tower(mut self, kind: TowerKind, level: usize, cloth: Color, kick: f32) -> Fig {
        let wall = rgb(0xa9a39a);
        if sim::helps(kind) {
            self.helper(kind, level, cloth);
            return self;
        }
        if level % 2 == 1 {
            self.later_tower(kind, level / 2, cloth, kick);
            return self;
        }
        let level = level / 2;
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
            // Storm towers. The helpers have pictures of their own.
            _ => {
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

/// A cut diamond, `r` wide to each side.
pub fn gem(x: f32, y: f32, r: f32) {
    for (r, light, mid, dark) in [(r + 2.5, INK, INK, INK), (r, rgb(0xc9f3ff), rgb(0x6fd0f5), rgb(0x3a9fd6))] {
        let (top, girdle, tip) = (y - r * 0.75, y - r * 0.2, y + r * 0.95);
        let p = |dx: f32, y: f32| vec2(x + dx * r, y);
        for (a, b, c, colour) in [
            (p(-0.55, top), p(-1.0, girdle), p(0.0, girdle), mid),
            (p(-0.55, top), p(0.55, top), p(0.0, girdle), light),
            (p(0.55, top), p(1.0, girdle), p(0.0, girdle), mid),
            (p(-1.0, girdle), p(-0.4, girdle), p(0.0, tip), mid),
            (p(-0.4, girdle), p(0.4, girdle), p(0.0, tip), light),
            (p(0.4, girdle), p(1.0, girdle), p(0.0, tip), dark),
        ] {
            draw_triangle(a, b, c, colour);
        }
    }
}

pub fn symbol(sym: Sym, x: f32, y: f32, s: f32, age: usize) {
    let mut f = Fig::new(x, y, 1.0, s);
    let later = age != 0 && age != 2;
    match sym {
        Sym::Coin => return coin(x, y, 32.0 * s),
        Sym::Club if age == 0 => {
            f.cap((-22.0, -24.0), (6.0, 6.0), 5.5, WOOD);
            f.cap((8.0, 8.0), (18.0, 19.0), 12.0, WOOD);
            for (a, b) in [(4.0, 18.0), (22.0, 8.0), (18.0, 24.0)] {
                f.dot(a, b, 3.0, BONE);
            }
        }
        // From the Civil War on, and in the Bronze Age, the reels show the troops themselves.
        Sym::Club if later => f = Fig::new(x - 6.0 * s, y + 38.0 * s, 1.0, s * 1.35).unit(Kind::Melee, age, team(Side::Player), 0.0, 0.0),
        Sym::Bow if later => f = Fig::new(x - 12.0 * s, y + 38.0 * s, 1.0, s * 1.35).unit(Kind::Ranged, age, team(Side::Player), 0.0, 0.0),
        Sym::Beast if later => f = Fig::new(x - 5.0 * s, y + 26.0 * s, 1.0, s * 0.88).unit(Kind::Heavy, age, team(Side::Player), 0.0, 0.0),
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
/// `s` is its size: 1 on the small table.
pub fn card(x: f32, y: f32, s: f32, kind: u8, face_up: bool) -> Color {
    let (w, h) = (CARD_W * s, CARD_H * s);
    rrect(x - 2.0, y - 2.0, w + 4.0, h + 4.0, 7.0 * s + 2.0, INK);
    rrect(x, y, w, h, 7.0 * s, if face_up { rgb(0xfffaf0) } else { CREAM });
    if !face_up {
        rrect(x + 5.0 * s, y + 5.0 * s, w - 10.0 * s, h - 10.0 * s, 4.0 * s, RED);
        for i in 0..3 {
            suit(2, x + w / 2.0, y + (21.0 + i as f32 * 22.0) * s, 9.0 * s, GOLD);
        }
        return INK;
    }
    let c = if kind == 1 || kind == 2 { rgb(0xc4261d) } else { INK };
    suit(kind, x + 15.0 * s, y + 42.0 * s, 8.0 * s, c);
    suit(kind, x + w - 22.0 * s, y + h - 24.0 * s, 15.0 * s, c);
    c
}

// ---- Scenery ----

/// The battlefield seen from above. `era` slides from 0 (savanna) over 1 (meadow) to 2 (cool modern fields).
pub fn field(l: f32, r: f32, top: f32, bottom: f32, era: f32, t: f32) {
    let (land, tuft, edge, road, rut) = (
        aged(era, [0xe2a356, 0xd2b268, 0x86b552, 0xa9ae58, 0x7fa38c, 0x8579a8]),
        aged(era, [0xcb8743, 0xb09247, 0x6b9c40, 0x86903f, 0x66897a, 0x6c6192]),
        aged(era, [0x9c5a2e, 0x94643a, 0x8a6a3c, 0x7a5a38, 0x4d4a55, 0x3f3a5c]),
        aged(era, [0xf6d596, 0xeedcae, 0xdcbf86, 0xcfa873, 0x9b98a0, 0xc3c6e0]),
        aged(era, [0xe8bf78, 0xdcc48e, 0xc9a86c, 0xb88f5c, 0x8b8892, 0xa9add0]),
    );
    draw_rectangle(l, top, r - l, bottom - top, land);
    // The enemy's land is scorched a little.
    draw_rectangle(map::MIDDLE, top, r - map::MIDDLE, bottom - top, fade(rgb(0xa8322a), 0.13));
    // Between the two lands nature has never been cleared: darker, greener ground with a ragged edge.
    let floor = aged(era, [0xb59a4a, 0x93a04a, 0x5f9a48, 0x7d9444, 0x5f8a74, 0x4d6a94]);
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
    let water = aged(era, [0x3f9fb0, 0x3fa0b8, 0x4a9fcf, 0x4d93b8, 0x4f86a0, 0x39c2b8]);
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
    let green = aged(era, [0x7f8f3c, 0x6f9440, 0x3f9150, 0x5f8f42, 0x3f8a5c, 0x3a9a9c]);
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
    if era > 4.5 {
        // Strange trees on a strange world
        f.cap((0.0, 0.0), (0.0, 24.0), 3.0, rgb(0x7f6fb0));
        f.dot(0.0, 32.0, 13.0, rgb(0x2fa39a));
        f.dot(-4.0, 37.0, 4.0, rgb(0x8ff0dc));
        f.dot(11.0, 16.0, 5.5, rgb(0xc071c9));
        f.cap((0.0, 10.0), (9.0, 15.0), 1.8, rgb(0x7f6fb0));
    } else if (0.5..1.5).contains(&era) {
        // Cypresses
        f.cap((0.0, 0.0), (0.0, 10.0), 3.0, rgb(0x7a4f33));
        f.cap((0.0, 14.0), (0.0, 30.0), 8.5, rgb(0x5f8a3f));
        f.cap((0.0, 30.0), (0.0, 42.0), 4.5, rgb(0x74a04a));
    } else if era < 0.5 {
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
    if age == 1 {
        // A palace of sun dried brick with bronze doors and painted columns
        let clay = rgb(0xd9a869);
        f.poly(&[(-1100.0, 0.0), (0.0, 0.0), (-8.0, 96.0), (-1100.0, 96.0)], clay);
        f.poly(&[(-1100.0, 96.0), (-30.0, 96.0), (-36.0, 134.0), (-1100.0, 134.0)], mix(clay, WHITE, 0.15));
        f.poly(&[(-1100.0, 134.0), (-94.0, 134.0), (-98.0, 160.0), (-1100.0, 160.0)], clay);
        for (x, y) in [(-16.0, 96.0), (-46.0, 134.0), (-72.0, 134.0)] {
            f.poly(&[(x - 11.0, y), (x + 9.0, y), (x - 1.0, y + 15.0)], BRONZE);
        }
        f.poly(&[(-84.0, 0.0), (-24.0, 0.0), (-28.0, 60.0), (-80.0, 60.0)], BRONZE);
        f.cap((-54.0, 0.0), (-54.0, 56.0), 1.4, INK);
        for y in [16.0, 38.0] {
            f.dot(-62.0, y, 3.4, GOLD);
            f.dot(-46.0, y, 3.4, GOLD);
        }
        for x in [-92.0, -16.0] {
            f.cap((x, 0.0), (x, 62.0), 5.0, c);
            f.cap((x - 5.0, 66.0), (x + 5.0, 66.0), 3.5, GOLD);
        }
    } else if age == 3 {
        // A brick fort with a white porch and gun ports
        let brick = rgb(0xa8573c);
        f.poly(&[(-1100.0, 0.0), (0.0, 0.0), (0.0, 118.0), (-1100.0, 118.0)], brick);
        for (i, y) in [18.0, 36.0, 54.0, 72.0, 90.0].iter().enumerate() {
            for n in 0..5 {
                let x = -10.0 - n as f32 * 40.0 - (i % 2) as f32 * 20.0;
                f.cap((x - 5.0, *y), (x + 5.0, *y), 1.1, mix(brick, INK, 0.2));
            }
        }
        f.poly(&[(-1100.0, 116.0), (4.0, 116.0), (4.0, 128.0), (-1100.0, 128.0)], CREAM);
        f.poly(&[(-186.0, 128.0), (-104.0, 128.0), (-108.0, 156.0), (-180.0, 156.0)], rgb(0x55617a));
        for x in [-168.0, -140.0] {
            f.poly(&[(x, 132.0), (x + 14.0, 132.0), (x + 14.0, 146.0), (x, 146.0)], rgb(0xffe28a));
        }
        f.poly(&[(-84.0, 0.0), (-22.0, 0.0), (-22.0, 58.0), (-84.0, 58.0)], door);
        for x in [-88.0, -68.0, -38.0, -18.0] {
            f.cap((x, 0.0), (x, 56.0), 3.4, CREAM);
        }
        f.poly(&[(-98.0, 58.0), (-8.0, 58.0), (-53.0, 80.0)], CREAM);
    } else if age == 5 {
        // A dome on a landing deck, lit from inside
        let hull = rgb(0xd5dbe6);
        f.cap((-120.0, 96.0), (-64.0, 96.0), 50.0, rgb(0x8fc6de));
        f.cap((-134.0, 118.0), (-100.0, 126.0), 7.0, WHITE);
        f.poly(&[(-1100.0, 0.0), (0.0, 0.0), (-14.0, 98.0), (-1100.0, 98.0)], hull);
        f.poly(&[(-1100.0, 92.0), (-4.0, 92.0), (-10.0, 108.0), (-1100.0, 108.0)], GUNMETAL);
        f.cap((-186.0, 84.0), (-18.0, 84.0), 2.4, glow(c));
        f.poly(&[(-86.0, 0.0), (-22.0, 0.0), (-30.0, 58.0), (-78.0, 58.0)], DARK);
        f.cap((-54.0, 4.0), (-54.0, 54.0), 1.8, glow(c));
        for y in [16.0, 34.0] {
            f.cap((-14.0, y), (-17.0, y + 8.0), 2.6, glow(c));
        }
    } else if age == 0 {
        f.poly(&[(-1100.0, 0.0), (0.0, 0.0), (-6.0, 60.0), (-22.0, 104.0), (-60.0, 140.0), (-120.0, 146.0), (-1100.0, 130.0)], STONE);
        f.poly(&[(-1100.0, 0.0), (-104.0, 0.0), (-120.0, 80.0), (-1100.0, 104.0)], mix(STONE, INK, 0.18));
        f.poly(&[(-28.0, 80.0), (-14.0, 60.0), (-26.0, 50.0), (-44.0, 66.0)], mix(STONE, WHITE, 0.2));
        f.poly(&[(-82.0, 0.0), (-24.0, 0.0), (-26.0, 44.0), (-40.0, 62.0), (-64.0, 62.0), (-80.0, 44.0)], door);
        f.cap((-88.0, 0.0), (-84.0, 58.0), 4.0, BONE);
        f.cap((-18.0, 0.0), (-20.0, 58.0), 4.0, BONE);
    } else if age == 4 {
        let wall = rgb(0x8f929c);
        f.poly(&[(-1100.0, 0.0), (0.0, 0.0), (-10.0, 112.0), (-1100.0, 112.0)], wall);
        f.poly(&[(-1100.0, 110.0), (0.0, 110.0), (-8.0, 128.0), (-1100.0, 128.0)], mix(wall, INK, 0.25));
        f.poly(&[(-1100.0, 128.0), (-96.0, 128.0), (-102.0, 158.0), (-1100.0, 158.0)], wall);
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
        f.poly(&[(-1100.0, 0.0), (0.0, 0.0), (0.0, 124.0), (-1100.0, 124.0)], wall);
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

/// The casino's sign for each age, about 100 by 36 around `x`, `y` when `k` is 1. `wild` while a bet runs.
/// The word itself is written on top by the caller.
pub fn sign(age: usize, x: f32, y: f32, k: f32, t: f32, wild: bool) {
    let t = if wild { t * 3.0 } else { t };
    let at = |a: f32, b: f32| vec2(x + a * k, y + b * k);
    let line = |a: (f32, f32), b: (f32, f32), r: f32, c: Color| capsule(at(a.0, a.1), at(b.0, b.1), r * k, c);
    let slab = |w: f32, h: f32, r: f32, c: Color| rrect(x - w * k, y - h * k, 2.0 * w * k, 2.0 * h * k, r * k, c);
    // Convex shapes with an outline
    let shape = |pts: &[(f32, f32)], c: Color| {
        let v: Vec<Vec2> = pts.iter().map(|p| at(p.0, p.1)).collect();
        for i in 0..v.len() {
            capsule(v[i], v[(i + 1) % v.len()], 2.2 * k, INK);
        }
        for i in 1..v.len() - 1 {
            draw_triangle(v[0], v[i], v[i + 1], c);
        }
    };
    let flame = |a: f32, b: f32, s: f32| {
        let f = (t * 9.0 + a).sin() * 1.5;
        draw_circle(at(a, b).x, at(a, b).y, 13.0 * s * k, fade(GOLD, 0.22));
        for (r, h, c) in [(5.0, 14.0 + f, rgb(0xe8622a)), (2.8, 8.0 + f * 0.6, rgb(0xffe28a))] {
            capsule(at(a, b), at(a, b), r * s * k, c);
            draw_triangle(at(a - r * s, b), at(a + r * s, b), at(a + f * 0.6 * s, b - h * s), c);
        }
    };
    match age {
        0 => {
            // A slab of rock on two bones, between torches
            for a in [-34.0, 34.0] {
                line((a, -24.0), (a, 20.0), 5.0, INK);
                line((a, -24.0), (a, 20.0), 2.8, BONE);
                for d in [-3.0, 3.0] {
                    line((a + d, -25.0), (a + d, -25.0), 5.0, INK);
                    line((a + d, -25.0), (a + d, -25.0), 3.0, BONE);
                }
            }
            shape(&[(-46.0, -8.0), (-36.0, -16.0), (8.0, -14.0), (38.0, -17.0), (47.0, -4.0), (43.0, 13.0), (10.0, 16.0), (-38.0, 14.0)], rgb(0xb9aa98));
            line((-40.0, 9.0), (-33.0, 11.0), 0.9, rgb(0x8d8078));
            line((36.0, -12.0), (41.0, -4.0), 0.9, rgb(0x8d8078));
            for a in [-50.0, 50.0] {
                line((a, 16.0), (a, -6.0), 4.2, INK);
                line((a, 16.0), (a, -6.0), 2.2, WOOD);
                flame(a, -11.0, 0.9);
            }
        }
        1 => {
            // A sun over a bronze plate, with palm leaves
            let sun = at(0.0, -14.0);
            draw_circle(sun.x, sun.y, 17.0 * k, INK);
            for i in 0..9 {
                let a = std::f32::consts::PI * (1.0 + i as f32 / 8.0);
                let far = 23.0 + (t * 3.0 + i as f32 * 2.0).sin() * 1.5;
                line((13.0 * a.cos(), -14.0 + 13.0 * a.sin()), (far * a.cos(), -14.0 + far * a.sin()), 3.2, INK);
                line((13.0 * a.cos(), -14.0 + 13.0 * a.sin()), (far * a.cos(), -14.0 + far * a.sin()), 1.5, GOLD);
            }
            draw_circle(sun.x, sun.y, 14.5 * k, GOLD);
            for d in [-1.0, 1.0] {
                for (a, b) in [(62.0, -10.0), (64.0, 0.0), (60.0, 10.0)] {
                    line((44.0 * d, 2.0), (a * d, b), 4.0, INK);
                    line((44.0 * d, 2.0), (a * d, b), 2.0, rgb(0x5f9a4c));
                }
            }
            shape(&[(-42.0, -15.0), (42.0, -15.0), (50.0, 0.0), (42.0, 15.0), (-42.0, 15.0), (-50.0, 0.0)], BRONZE);
            slab(39.0, 11.5, 2.0, rgb(0x1f6f78));
            for i in 0..10 {
                let a = -36.0 + i as f32 * 8.0;
                for b in [-13.2, 13.2] {
                    line((a, b), (a, b), 1.1, if (i + (t * 2.5) as i32) % 3 == 0 { rgb(0xfff3c4) } else { rgb(0x7a4a1c) });
                }
            }
        }
        2 => {
            // A crown over a royal banner on a pole, tails swaying
            let w = (t * 2.2).sin() * 1.8;
            for d in [-1.0, 1.0] {
                shape(&[(38.0 * d, -8.0), (60.0 * d, -4.0 + w), (53.0 * d, 7.0 + w), (60.0 * d, 18.0 + w), (38.0 * d, 14.0)], rgb(0x7f1c26));
            }
            shape(&[(-44.0, -15.0), (44.0, -15.0), (44.0, 11.0), (0.0, 17.0), (-44.0, 11.0)], rgb(0xc2323a));
            line((-40.0, 8.0), (0.0, 13.0), 1.0, GOLD);
            line((0.0, 13.0), (40.0, 8.0), 1.0, GOLD);
            line((-50.0, -17.0), (50.0, -17.0), 4.4, INK);
            line((-50.0, -17.0), (50.0, -17.0), 2.4, WOOD);
            for a in [-51.0, 51.0] {
                line((a, -17.0), (a, -17.0), 5.6, INK);
                line((a, -17.0), (a, -17.0), 3.6, GOLD);
            }
            for a in [-10.0, 0.0, 10.0] {
                shape(&[(a - 6.0, -21.0), (a + 6.0, -21.0), (a * 1.35, -36.0)], GOLD);
            }
            for (i, a) in [-13.5, 0.0, 13.5].into_iter().enumerate() {
                let lit = (t * 2.5) as usize % 3 == i;
                line((a, -36.0), (a, -36.0), 2.6, if lit { WHITE } else { [RED, rgb(0x7fd0f0), RED][i] });
            }
            line((-15.0, -21.0), (15.0, -21.0), 2.2, BRASS);
        }
        3 => {
            // A saloon front with bunting and two gas lamps
            shape(&[(-46.0, -13.0), (-24.0, -15.0), (-14.0, -26.0), (14.0, -26.0), (24.0, -15.0), (46.0, -13.0), (46.0, 14.0), (-46.0, 14.0)], rgb(0x2f6b4c));
            draw_circle(at(0.0, -18.0).x, at(0.0, -18.0).y, 5.6 * k, GOLD);
            suit(1, at(0.0, -18.0).x, at(0.0, -18.0).y, 4.0 * k, INK);
            slab(42.0, 11.0, 2.0, CREAM);
            for i in 0..6 {
                let a = -38.3 + i as f32 * 15.3;
                let c = at(a, 15.0);
                for (r, c2) in [(8.6, INK), (6.9, if i % 2 == 0 { RED } else { rgb(0x3a4f86) }), (3.2, CREAM)] {
                    for n in 0..8 {
                        let (u, v) = (n as f32 / 8.0 * std::f32::consts::PI, (n + 1) as f32 / 8.0 * std::f32::consts::PI);
                        draw_triangle(c, c + vec2(u.cos(), u.sin()) * r * k, c + vec2(v.cos(), v.sin()) * r * k, c2);
                    }
                }
            }
            line((-46.0, 14.5), (46.0, 14.5), 1.8, INK);
            for a in [-54.0, 54.0] {
                let glow = 0.24 + 0.08 * (t * 7.0 + a).sin();
                line((a, 18.0), (a, 4.0), 2.6, INK);
                draw_circle(at(a, -4.0).x, at(a, -4.0).y, 14.0 * k, fade(rgb(0xffe28a), glow));
                shape(&[(a - 4.0, 3.0), (a + 4.0, 3.0), (a + 5.5, -9.0), (a - 5.5, -9.0)], rgb(0xffe28a));
                line((a - 5.0, -11.0), (a + 5.0, -11.0), 2.0, INK);
            }
        }
        4 => {
            // Neon tubes, dice, and arrows that light up in turn
            slab(48.0, 18.0, 6.0, INK);
            slab(45.0, 15.0, 5.0, rgb(0x2a1038));
            let (pink, blue) = (rgb(0xff4fb0), rgb(0x4fe0ff));
            let on = |c: Color, phase: f32| if (t * 1.6 + phase).fract() < 0.75 { c } else { mix(c, INK, 0.6) };
            let tube = |pts: &[(f32, f32)], c: Color| {
                for (r, a) in [(4.0, 0.25), (1.3, 1.0)] {
                    for w in pts.windows(2) {
                        line(w[0], w[1], r, fade(c, a));
                    }
                }
            };
            tube(&[(-41.0, -11.0), (41.0, -11.0), (41.0, 11.0), (-41.0, 11.0), (-41.0, -11.0)], pink);
            for (i, a) in [54.0, 61.0, 68.0].into_iter().enumerate() {
                let c = on(GOLD, 1.0 - i as f32 * 0.25);
                line((a - 2.0, -8.0), (a + 4.0, 0.0), 3.4, INK);
                line((a - 2.0, 8.0), (a + 4.0, 0.0), 3.4, INK);
                tube(&[(a - 2.0, -8.0), (a + 4.0, 0.0), (a - 2.0, 8.0)], c);
            }
            for (i, (a, b)) in [(-9.0, -28.0), (10.0, -29.0)].into_iter().enumerate() {
                shape(&[(a - 7.0, b - 6.0), (a + 6.0, b - 8.0), (a + 8.0, b + 5.0), (a - 5.0, b + 7.0)], on(blue, i as f32 * 0.5));
                for (u, v) in [(-3.0, -2.5), (3.5, 2.0), (0.3, -0.2)] {
                    line((a + u, b + v), (a + u, b + v), 1.4, INK);
                }
            }
        }
        _ => {
            // Light hanging in the air above two emitters, with a planet going round
            let light = rgb(0x7ff0ff);
            let turn = t * 1.4;
            let ring = |front: bool| {
                for i in 0..36 {
                    let (u, v) = (i as f32 / 36.0 * std::f32::consts::TAU, (i + 1) as f32 / 36.0 * std::f32::consts::TAU);
                    if (u.sin() >= 0.0) == front {
                        line((58.0 * u.cos(), 23.0 * u.sin()), (58.0 * v.cos(), 23.0 * v.sin()), 1.1, fade(GOLD, 0.9));
                    }
                }
                if (turn.sin() >= 0.0) == front {
                    let at2 = (58.0 * turn.cos(), 23.0 * turn.sin());
                    line(at2, at2, 7.0, INK);
                    line(at2, at2, 5.2, rgb(0xff8a4f));
                    line((at2.0 - 1.5, at2.1 - 1.5), (at2.0 - 1.5, at2.1 - 1.5), 1.6, CREAM);
                }
            };
            ring(false);
            slab(50.0, 19.0, 8.0, fade(light, 0.18));
            slab(46.0, 15.0, 6.0, rgb(0x232a6c));
            let sweep = ((t * 0.7).fract() * 2.0 - 1.0) * 13.0;
            line((-43.0, sweep), (43.0, sweep), 1.0, fade(light, 0.45));
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                line((45.0 * a, 14.0 * b), (34.0 * a, 14.0 * b), 1.5, light);
                line((45.0 * a, 14.0 * b), (45.0 * a, 6.0 * b), 1.5, light);
            }
            ring(true);
        }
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
