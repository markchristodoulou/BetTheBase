//! The casino room: the pop-up casino, which fills the window while the battle waits.
//! It has a slot machine with a lever, a big card table and a full roulette layout.

use super::*;

/// The roulette layout: where number 3 starts, and the size of one number.
const GRID: (f32, f32) = (482.0, 150.0);
const CELL: (f32, f32) = (56.0, 66.0);
pub const CHIPS: [f32; 6] = [1.0, 5.0, 25.0, 100.0, 500.0, 2500.0];
/// The strip along the bottom with the bet and the buttons.
const BAR: f32 = 606.0;

/// The number in this column and row of the layout. The top row holds 3, 6, 9 and so on.
fn number(c: usize, r: usize) -> u8 {
    (c * 3 + 3 - r) as u8
}
fn cell(c: usize, r: usize) -> Rect {
    Rect::new(GRID.0 + c as f32 * CELL.0, GRID.1 + r as f32 * CELL.1, CELL.0, CELL.1)
}
/// The fields around the numbers.
fn fields() -> Vec<(Spot, Rect, String)> {
    let (right, below) = (GRID.0 + CELL.0 * 12.0, GRID.1 + CELL.1 * 3.0);
    let mut out = vec![(Spot::Zero, Rect::new(GRID.0 - 48.0, GRID.1, 48.0, CELL.1 * 3.0), "0".to_string())];
    for r in 0..3 {
        out.push((Spot::Row(2 - r), Rect::new(right, GRID.1 + r as f32 * CELL.1, 74.0, CELL.1), "2 to 1".into()));
    }
    for d in 0..3 {
        let name = format!("{} to {}", d * 12 + 1, d * 12 + 12);
        out.push((Spot::Dozen(d), Rect::new(GRID.0 + d as f32 * CELL.0 * 4.0, below, CELL.0 * 4.0, 50.0), name));
    }
    let even = [(Spot::Low, "1 to 18"), (Spot::Even, "Even"), (Spot::Red, "Red"), (Spot::Black, "Black"), (Spot::Odd, "Odd"), (Spot::High, "19 to 36")];
    for (i, (spot, name)) in even.into_iter().enumerate() {
        out.push((spot, Rect::new(GRID.0 + i as f32 * CELL.0 * 2.0, below + 50.0, CELL.0 * 2.0, 50.0), name.into()));
    }
    out
}
/// The bet under the mouse. On a line between numbers it covers both sides, on a corner all four.
fn spot_at(m: Vec2) -> Option<Spot> {
    let (fx, fy) = ((m.x - GRID.0) / CELL.0, (m.y - GRID.1) / CELL.1);
    if !(0.0..12.0).contains(&fx) || !(0.0..3.0).contains(&fy) {
        return fields().into_iter().find(|f| f.1.contains(m)).map(|f| f.0);
    }
    let (mut c, mut r) = (fx as usize, fy as usize);
    let (dx, dy) = (fx.fract(), fy.fract());
    const NEAR: f32 = 0.2;
    // Move to the left and upper one of the numbers that share the line.
    let beside = if dx < NEAR && c > 0 {
        c -= 1;
        true
    } else {
        dx > 1.0 - NEAR && c < 11
    };
    if r == 2 && dy > 1.0 - NEAR {
        return Some(if beside { Spot::Six(c as u8) } else { Spot::Street(c as u8) });
    }
    let below = if dy < NEAR && r > 0 {
        r -= 1;
        true
    } else {
        dy > 1.0 - NEAR && r < 2
    };
    let n = number(c, r);
    Some(match (beside, below) {
        (true, true) => Spot::Corner(n - 1),
        (true, false) => Spot::Split(n, n + 3),
        (false, true) => Spot::Split(n - 1, n),
        _ => Spot::Number(n),
    })
}
/// Where a chip on this bet lies.
fn chip_at(spot: Spot) -> Vec2 {
    let middle = |n: u8| cell((n as usize - 1) / 3, 2 - (n as usize - 1) % 3).center();
    let foot = GRID.1 + CELL.1 * 3.0;
    match spot {
        Spot::Number(n) => middle(n),
        Spot::Split(a, b) => (middle(a) + middle(b)) / 2.0,
        Spot::Corner(n) => (middle(n) + middle(n + 4)) / 2.0,
        Spot::Street(s) => vec2(GRID.0 + (s as f32 + 0.5) * CELL.0, foot),
        Spot::Six(s) => vec2(GRID.0 + (s as f32 + 1.0) * CELL.0, foot),
        _ => {
            // Beside the word, so it can still be read
            let off = match spot {
                Spot::Zero => vec2(0.0, 40.0),
                Spot::Row(_) => vec2(0.0, 21.0),
                Spot::Dozen(_) => vec2(66.0, 0.0),
                _ => vec2(43.0, 9.0),
            };
            fields().into_iter().find(|f| f.0 == spot).map_or(Vec2::ZERO, |f| f.1.center() + off)
        }
    }
}
fn told(spot: Spot) -> String {
    match spot {
        Spot::Zero => "Zero".into(),
        Spot::Number(n) => format!("Number {n}"),
        Spot::Split(a, b) => format!("{a} and {b}"),
        Spot::Street(s) => format!("{} to {}", s * 3 + 1, s * 3 + 3),
        Spot::Six(s) => format!("{} to {}", s * 3 + 1, s * 3 + 6),
        Spot::Corner(n) => format!("{n}, {}, {} and {}", n + 1, n + 3, n + 4),
        Spot::Row(r) => format!("Row of {}, {}, {}...", r + 1, r + 4, r + 7),
        Spot::Dozen(d) => format!("{} to {}", d * 12 + 1, d * 12 + 12),
        Spot::Red => "Red".into(),
        Spot::Black => "Black".into(),
        Spot::Odd => "Odd numbers".into(),
        Spot::Even => "Even numbers".into(),
        Spot::Low => "1 to 18".into(),
        Spot::High => "19 to 36".into(),
    }
}
/// The round side of the card table, from right to left.
fn curve(rx: f32, ry: f32) -> Vec<Vec2> {
    (0..=72).map(|i| i as f32 / 72.0 * std::f32::consts::PI).map(|a| vec2(640.0 + a.cos() * rx, 280.0 + a.sin() * ry)).collect()
}
fn chip_colour(worth: f32) -> Color {
    let i = CHIPS.iter().rposition(|c| worth >= *c).unwrap_or(0);
    rgb([0xe9edf2, 0xc4261d, 0x1f8a56, 0x3a3844, 0x7a3f9c, 0xd98a22][i])
}

impl App {
    pub fn draw_room(&mut self) {
        let f = self.fit;
        let (frame, inside, name) = CASINOS[self.game.age()];
        let (frame, inside) = (rgb(frame), rgb(inside));
        let busy = self.game.betting();
        // Striped wallpaper, a carpet and a row of lamps
        draw_rectangle(f.l, f.t, f.r - f.l, f.b - f.t, mix(inside, INK, 0.25));
        let first = (f.l / 80.0).floor() as i32;
        for i in first..=(f.r / 80.0) as i32 {
            draw_rectangle(i as f32 * 80.0, f.t, 40.0, f.b - f.t, mix(inside, INK, 0.38));
        }
        match self.parlor {
            Parlor::Slots => self.room_slots(name, frame),
            Parlor::Roulette => self.room_wheel(),
            _ => self.room_cards(frame),
        }
        if self.phone {
            self.room_column(frame);
        } else if self.parlor != Parlor::Slots {
            self.room_bar(frame);
        }
        draw_rectangle(f.l, f.t, f.r - f.l, 70.0 - f.t, INK);
        draw_rectangle(f.l, f.t, f.r - f.l, 66.0 - f.t, frame);
        draw_rectangle(f.l, 66.0, f.r - f.l, 4.0, BRASS);

        coin(f.l + 34.0, 34.0, 14.0);
        self.loud(&format!("{} gold", num(self.game.gold.floor())), f.l + 56.0, 44.0, 28.0, rgb(0xffd666), 0.0);
        let r = if self.phone { Rect::new(f.r - 216.0, 9.0, 204.0, 48.0) } else { Rect::new(f.r - 236.0, 14.0, 216.0, 40.0) };
        let live = self.screen == Screen::Play;
        let (leave, lift) = self.button(r, CREAM, !busy);
        self.text("Back to battle (Esc)", r.x + r.w / 2.0, r.y + r.h / 2.0 + 7.0 + lift, if self.phone { 24.0 } else { 19.0 }, INK, 0.5);
        for (i, (p, label)) in PARLORS.iter().enumerate() {
            let r = if self.phone {
                Rect::new(f.l + (f.r - f.l) / 2.0 - 324.0 + i as f32 * 158.0, 8.0, 150.0, 52.0)
            } else {
                Rect::new(W / 2.0 - 308.0 + i as f32 * 156.0, 13.0, 148.0, 42.0)
            };
            let open = self.parlor == *p;
            let hot = !busy && !open && self.over(r);
            rrect(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0, 13.0, INK);
            rrect(r.x, r.y, r.w, r.h, 10.0, if open { GOLD } else if hot { mix(inside, WHITE, 0.25) } else { inside });
            self.text(label, r.x + r.w / 2.0, r.y + r.h / 2.0 + 8.0, if self.phone { 26.0 } else { 23.0 }, if open { INK } else { fade(CREAM, if busy { 0.45 } else { 1.0 }) }, 0.5);
            if hot && self.click && live {
                self.click = false;
                self.open(*p);
                self.chips.clear();
            }
        }
        self.draw_sparks(true);
        if leave && live && !self.game.betting() {
            self.click = false;
            self.chips.clear();
            self.visit(false);
        }
    }

    /// What the last result was, on a dark display.
    pub fn display(&self, r: Rect, size: f32) {
        rrect(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0, 11.0, BRASS);
        rrect(r.x, r.y, r.w, r.h, 8.0, INK);
        let table = self.game.table.as_ref();
        let line = match table.filter(|t| t.stage == Stage::YourTurn) {
            Some(t) if t.played.len() + t.waiting.len() > 0 => format!("Hand {} of {}: your move", t.played.len() + 1, t.played.len() + t.waiting.len() + 1),
            Some(_) => "Your move".into(),
            None => self.board.0.clone(),
        };
        let c = [rgb(0xff8a78), CREAM, GOLD, rgb(0xffe28a)][(self.board.2 + 1).clamp(0, 3) as usize];
        // Long lines get smaller letters.
        let size = size.min(r.w * 1.75 / line.len().max(1) as f32);
        self.text(&line, r.x + r.w / 2.0, r.y + r.h / 2.0 + size * 0.35, size, c, 0.5);
    }

    /// Chips to pick a bet from, the bar for any other bet, and all in.
    fn bet_box(&mut self, x: f32, y: f32) {
        let (busy, live) = (self.game.betting(), self.screen == Screen::Play);
        let purse = self.game.gold.floor().max(0.0);
        let running = match (&self.game.spin, &self.game.table) {
            (Some(s), _) => Some(s.bet),
            (_, Some(t)) if busy => Some(t.bet),
            _ => None,
        };
        let wheel = self.parlor == Parlor::Roulette;
        let stake = running.unwrap_or(self.game.stake());
        let word = if wheel && !busy { "Chip" } else { "Bet" };
        self.text(&format!("{word} {}", num(stake)), x, y + 24.0, 26.0, rgb(0xffd666), 0.0);
        self.drag_bar(Rect::new(x + 8.0, y + 38.0, 150.0, 18.0), stake, purse, live && !busy);
        let r = Rect::new(x, y + 64.0, 166.0, 28.0);
        let (hit, lift) = self.button(r, if self.game.all_in { GOLD } else { CREAM }, !busy && purse >= 1.0);
        self.text("All in (B)", r.x + r.w / 2.0, r.y + 20.0 + lift, 18.0, INK, 0.5);
        if hit && live {
            self.game.all_in = !self.game.all_in;
            self.click = false;
        }
        for (i, worth) in CHIPS.into_iter().enumerate() {
            let at = vec2(x + 206.0 + (i % 3) as f32 * 52.0, y + 23.0 + (i / 3) as f32 * 50.0);
            let on = !busy && worth <= purse;
            let hot = on && self.mouse.distance(at) < 23.0;
            self.chip(at, worth, if hot { 24.0 } else { 21.0 }, on);
            if hot && self.click && live {
                self.click = false;
                self.game.bet = worth;
                self.game.all_in = false;
                self.audio.play_casino(&self.audio.tick, 0.3);
            }
        }
    }
    /// A chip with its worth on it.
    pub fn chip(&self, at: Vec2, worth: f32, r: f32, on: bool) {
        let c = if on { chip_colour(worth) } else { mix(chip_colour(worth), rgb(0x9b8a78), 0.65) };
        draw_poly(at.x, at.y + 2.0, 32, r + 2.0, 0.0, INK);
        draw_poly(at.x, at.y, 32, r + 1.5, 0.0, INK);
        draw_poly(at.x, at.y, 32, r, 0.0, c);
        for i in 0..6 {
            let a = i as f32 * std::f32::consts::TAU / 6.0;
            let d = vec2(a.cos(), a.sin());
            let (p, q) = (at + d * r * 0.78, at + d * r * 0.97);
            draw_line(p.x, p.y, q.x, q.y, r * 0.3, CREAM);
        }
        draw_poly(at.x, at.y, 28, r * 0.7, 0.0, CREAM);
        let s = if worth >= 1000.0 { format!("{}k", num((worth / 100.0).floor() / 10.0)) } else { num(worth.floor()) };
        self.text(&s, at.x, at.y + r * 0.24, r * if s.len() > 3 { 0.52 } else { 0.68 }, INK, 0.5);
    }

    /// The strip along the bottom of the card and roulette tables.
    fn room_bar(&mut self, frame: Color) {
        let f = self.fit;
        let (busy, live) = (self.game.betting(), self.screen == Screen::Play);
        draw_rectangle(f.l, BAR - 6.0, f.r - f.l, f.b - BAR + 6.0, INK);
        draw_rectangle(f.l, BAR - 2.0, f.r - f.l, f.b - BAR + 2.0, frame);
        self.bet_box(24.0, BAR + 8.0);
        self.display(Rect::new(394.0, BAR + 14.0, 440.0, 46.0), 25.0);
        let r = Rect::new(394.0, BAR + 70.0, 440.0, 32.0);
        let (hit, lift) = self.button(r, BRASS, true);
        self.text("Odds and prizes (O)", r.x + r.w / 2.0, r.y + 22.0 + lift, 19.0, INK, 0.5);
        if hit && live {
            self.click = false;
            return self.show(Screen::Odds);
        }
        let turn = self.game.table.as_ref().filter(|t| t.stage == Stage::YourTurn).map(|t| num(t.stake));
        if let Some(more) = turn {
            let split = self.game.can_split();
            let moves = [
                ("Hit (H)".to_string(), RED, true),
                ("Stand (S)".to_string(), team(Side::Player), true),
                (format!("Double +{more} (D)"), GOLD, self.game.can_double()),
                (format!("Split +{more} (V)"), GOLD, split),
            ];
            for (i, (label, c, on)) in moves.into_iter().enumerate() {
                let r = Rect::new(856.0 + (i % 2) as f32 * 204.0, BAR + 9.0 + (i / 2) as f32 * 50.0, 196.0, 42.0);
                let (hit, lift) = self.button(r, c, on);
                self.text(&label, r.x + r.w / 2.0, r.y + 29.0 + lift, if i < 2 { 25.0 } else { 18.0 }, if i < 2 { CREAM } else { INK }, 0.5);
                if hit && live {
                    self.click = false;
                    match i {
                        0 => self.game.hit(),
                        1 => self.game.stand(),
                        2 => self.game.double(),
                        _ => self.game.split(),
                    };
                }
            }
            return;
        }
        let wheel = self.parlor == Parlor::Roulette;
        let on = if wheel { !busy && !self.chips.is_empty() } else { self.game.can_bet() };
        let r = Rect::new(856.0, BAR + 9.0, 400.0, 92.0);
        let (hit, lift) = self.button(r, RED, on);
        let c = if on { CREAM } else { rgb(0xc9b3a8) };
        self.text(if wheel { "SPIN" } else { "DEAL" }, r.x + 200.0, r.y + 55.0 + lift, 52.0, c, 0.5);
        self.text(if wheel && !busy && !on { "Put a chip on the table first" } else if self.touch { "" } else { "Space bar" }, r.x + 200.0, r.y + 80.0 + lift, 18.0, c, 0.5);
        if hit && live {
            self.click = false;
            self.bet();
        }
    }

    // ---- The slot machine ----

    fn room_slots(&mut self, name: &str, frame: Color) {
        let (busy, live) = (self.game.betting(), self.screen == Screen::Play);
        let party = busy || (self.board.2 == 2 && self.board.1 < 2.5);
        let steel = rgb(0xb9c3c9);
        // The lever, on the right side of the cabinet. It goes down when pulled and swings back.
        let pull = self.game.spin.as_ref().map_or(0.0, |s| (1.0 - (s.t / 0.55 - 0.45).abs() * 1.9).clamp(0.0, 1.0));
        let (px, py) = (972.0, 404.0);
        let knob = vec2(px + 26.0, py - 170.0 + 250.0 * pull);
        rrect(932.0, py - 34.0, 54.0, 68.0, 12.0, INK);
        rrect(936.0, py - 30.0, 46.0, 60.0, 9.0, BRASS);
        capsule(vec2(px, py), knob, 10.0, INK);
        capsule(vec2(px, py), knob, 7.0, steel);
        let on = self.game.can_bet();
        let grab = on && (self.mouse.distance(knob) < 34.0 || self.over(Rect::new(960.0, 230.0, 60.0, 200.0)));
        draw_poly(knob.x, knob.y, 32, 25.0, 0.0, INK);
        draw_poly(knob.x, knob.y, 32, 22.0, 0.0, if grab { rgb(0xff5a4c) } else { RED });
        draw_poly(knob.x - 7.0, knob.y - 8.0, 16, 5.5, 0.0, fade(WHITE, 0.75));
        // The cabinet: a sign on top, the window, the buttons and a tray for coins
        rrect(388.0, 78.0, 504.0, 96.0, 44.0, INK);
        rrect(393.0, 83.0, 494.0, 90.0, 40.0, RED);
        bulbs(414.0, 96.0, 452.0, 54.0, 24.0, self.clock, party);
        self.loud(name, W / 2.0, 135.0, 36.0, rgb(0xffd666), 0.5);
        rrect(335.0, 160.0, 610.0, 584.0, 34.0, INK);
        rrect(341.0, 166.0, 598.0, 584.0, 30.0, frame);
        rrect(352.0, 172.0, 576.0, 16.0, 8.0, fade(WHITE, 0.16));
        rrect(364.0, 192.0, 552.0, 282.0, 18.0, INK);
        rrect(369.0, 197.0, 542.0, 272.0, 14.0, rgb(0x3a1a24));
        for i in 0..3 {
            self.draw_reel(i, Rect::new(388.0 + i as f32 * 172.0, 212.0, 160.0, 242.0), 112.0, 1.32);
        }
        // The line that counts
        let y = 333.0;
        draw_line(378.0, y - 58.0, 902.0, y - 58.0, 2.0, fade(RED, 0.55));
        draw_line(378.0, y + 58.0, 902.0, y + 58.0, 2.0, fade(RED, 0.55));
        for (x, d) in [(371.0, 1.0), (909.0, -1.0)] {
            draw_triangle(vec2(x, y - 13.0), vec2(x, y + 13.0), vec2(x + 15.0 * d, y), GOLD);
        }
        self.display(Rect::new(372.0, 488.0, 536.0, 44.0), 27.0);
        // The desk. On a phone it is in the column.
        let mut hit = false;
        if !self.phone {
            rrect(352.0, 544.0, 576.0, 112.0, 16.0, mix(frame, INK, 0.45));
            self.bet_box(368.0, 551.0);
            let r = Rect::new(722.0, 555.0, 190.0, 86.0);
            let (pressed, lift) = self.button(r, RED, on);
            hit = pressed;
            let c = if on { CREAM } else { rgb(0xc9b3a8) };
            self.text("SPIN", r.x + 95.0, r.y + 53.0 + lift, 48.0, c, 0.5);
            self.text(if self.touch { "" } else { "Space bar" }, r.x + 95.0, r.y + 76.0 + lift, 16.0, c, 0.5);
        }
        // Coins of the last win lie in the tray.
        rrect(430.0, 666.0, 420.0, 46.0, 18.0, INK);
        rrect(436.0, 670.0, 408.0, 38.0, 14.0, rgb(0x2b1420));
        let coins = if self.board.2 > 0 && !busy { 6 + self.board.2 * 8 } else { 3 };
        for i in 0..coins {
            let x = 640.0 + ((i * 47 % 31) as f32 - 15.0) * (3.0 + coins as f32 * 0.42);
            coin(x, 699.0 - (i * 13 % 5) as f32 * 3.0, 9.0);
        }
        if live && ((grab && self.click) || hit) {
            self.click = false;
            self.bet();
        }

        // What it pays, on a board to the left
        let (x, y) = (22.0, 92.0);
        let step = if self.phone { 47.0 } else { 58.0 };
        let high = step * 9.0 + if self.phone { 74.0 } else { 84.0 };
        rrect(x - 4.0, y - 4.0, 298.0, high + 8.0, 18.0, INK);
        rrect(x, y, 290.0, high, 15.0, CREAM);
        let bet = self.game.stake().max(1.0);
        self.text("What it pays", x + 145.0, y + 34.0, 25.0, rgb(0xa92a2c), 0.5);
        self.text(&format!("for a bet of {}", num(bet)), x + 145.0, y + 53.0, 15.0, INK, 0.5);
        let landed = (!busy && self.board.1 < 3.0).then(|| read_reels(self.reels));
        let pays = slots::odds(self.game.techs.level(tech::Tech::Charm));
        for (i, (o, p)) in pays.iter().filter(|(o, _)| *o != Outcome::Nothing).enumerate() {
            let ly = y + 66.0 + i as f32 * step;
            let won = landed == Some(*o);
            rrect(x + 10.0, ly, 270.0, step - 5.0, 9.0, if won { GOLD } else { rgb(0xf0d6a2) });
            let (s, n) = pictures(*o);
            for k in 0..n {
                symbol(s, x + 34.0 + k as f32 * 34.0, ly + 20.0, 0.4, self.symbol_age(s));
            }
            self.text(&format!("{p}%"), x + 272.0, ly + 20.0, 15.0, rgb(0x1c6b52), 1.0);
            let line = prize_text(*o, self.game.prize_age(*o), bet);
            self.text(&line, x + 272.0, ly + step - 13.0 + if self.phone { 3.0 } else { 0.0 }, 15.5f32.min(420.0 / line.len() as f32), INK, 1.0);
        }

        if self.phone {
            return;
        }
        // The last spins, to the right
        let x = 1034.0;
        rrect(x - 4.0, y - 4.0, 232.0, 400.0, 18.0, INK);
        rrect(x, y, 224.0, 392.0, 15.0, CREAM);
        self.text("Last spins", x + 112.0, y + 34.0, 25.0, rgb(0xa92a2c), 0.5);
        if self.spins.is_empty() {
            self.text("Pull the lever!", x + 112.0, y + 66.0, 17.0, INK, 0.5);
        }
        for (i, (line, mood)) in self.spins.iter().enumerate() {
            let c = if *mood > 0 { rgb(0x1c6b52) } else if *mood < 0 { rgb(0xa3261e) } else { rgb(0x7d5a50) };
            self.text(line, x + 112.0, y + 66.0 + i as f32 * 36.0, 18.0f32.min(370.0 / line.len() as f32), c, 0.5);
        }
        let r = Rect::new(x, 510.0, 224.0, 44.0);
        let (hit, lift) = self.button(r, BRASS, true);
        self.text("All odds (O)", r.x + 112.0, r.y + 30.0 + lift, 21.0, INK, 0.5);
        if hit && live {
            self.click = false;
            self.show(Screen::Odds);
        }
    }

    // ---- Cards ----

    fn room_cards(&mut self, frame: Color) {
        let (felt, line) = (rgb(0x1f6147), rgb(0x2f7d5c));
        let bj = self.parlor == Parlor::Blackjack;
        // A table shaped like a half moon, with a padded edge
        for (grow, c) in [(24.0, INK), (19.0, mix(frame, INK, 0.3)), (4.0, BRASS), (0.0, felt)] {
            rrect(70.0 - grow, 92.0 - grow, 1140.0 + grow * 2.0, 200.0 + grow * 2.0, 26.0 + grow, c);
            let p = curve(570.0 + grow, 292.0 + grow);
            p.windows(2).for_each(|w| draw_triangle(vec2(640.0, 270.0), w[0], w[1], c));
        }
        curve(530.0, 256.0).windows(2).for_each(|w| draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 3.0, line));
        let rules = if bj { "Blackjack pays 3 to 2. The dealer stands on 17" } else { "Banker pays 0.95 to 1. Tie pays 8 to 1" };
        self.text(rules, 640.0, 306.0, 21.0, mix(line, CREAM, 0.45), 0.5);
        // The shoe that cards come from, and the tray with the house's chips
        rrect(1058.0, 104.0, 112.0, 76.0, 12.0, INK);
        rrect(1062.0, 108.0, 104.0, 68.0, 9.0, rgb(0x3a3844));
        card(1072.0, 116.0, 0.62, 0, false);
        if !self.phone {
            rrect(110.0, 104.0, 190.0, 58.0, 12.0, INK);
            rrect(114.0, 108.0, 182.0, 50.0, 9.0, rgb(0x3a1a24));
            for (i, c) in CHIPS.iter().enumerate() {
                for n in 0..5 {
                    draw_ellipse(134.0 + i as f32 * 28.5, 148.0 - n as f32 * 6.0, 12.0, 6.5, 0.0, INK);
                    draw_ellipse(134.0 + i as f32 * 28.5, 147.0 - n as f32 * 6.0, 11.0, 5.5, 0.0, chip_colour(*c));
                }
            }
        }

        let t = self.game.table.as_ref();
        let hands: Vec<&[Dealt]> = t.map_or(vec![&[][..]], |t| {
            let (before, after) = (t.played.iter(), t.waiting.iter());
            before.map(|h| &h.cards[..]).chain([&t.you[..]]).chain(after.map(|h| &h.cards[..])).collect()
        });
        let many = hands.len();
        const S: f32 = 1.55;
        let (cw, ch) = (CARD_W * S, CARD_H * S);
        for i in 0..=many {
            let house = i == many;
            // Blackjack: the dealer above, you below. Baccarat: side by side.
            let (mid, top, wide) = match (bj, house) {
                (true, true) => (640.0, 142.0, 560.0),
                (true, false) => (640.0 + (i as f32 - (many as f32 - 1.0) / 2.0) * if self.phone { 246.0 } else { 300.0 }, 356.0, if many > 1 { if self.phone { 228.0 } else { 280.0 } } else { 620.0 }),
                (false, true) => (850.0, 142.0, 370.0),
                (false, false) => (430.0, 142.0, 370.0),
            };
            let name = match (bj, house) {
                (true, true) => "Dealer",
                (true, false) => "You",
                (false, true) => "Banker",
                _ => "Player",
            };
            let hand = if house { t.map_or(&[][..], |t| &t.house[..]) } else { hands[i] };
            let total = match t {
                Some(t) if house => t.house_showing(),
                Some(_) if bj => cards::blackjack_total(hand.iter().map(|d| d.card)).0,
                Some(t) => t.yours(),
                None => 0,
            };
            let won = t.is_some_and(|t| match t.finish {
                Some(Finish::Side(s)) => s as usize == house as usize * 2,
                Some(Finish::Blackjack | Finish::Win | Finish::HouseBust) => !house,
                Some(Finish::Lose | Finish::Bust) => house,
                Some(Finish::Split(_)) => !house && cards::split_pays(total, t.house_showing()) > 1.0,
                _ => many > 1 && t.stage == Stage::YourTurn && i == t.played.len(),
            });
            let label = match () {
                _ if hand.is_empty() => name.to_string(),
                _ if bj && total > 21 => format!("{name}: {total}, bust"),
                _ => format!("{name}: {total}"),
            };
            self.loud(&label, mid, top - 12.0, 27.0, if won { rgb(0xffe28a) } else { CREAM }, 0.5);
            if hand.is_empty() {
                for k in 0..2 {
                    let x = mid + (k as f32 - 1.0) * (cw + 8.0) + 4.0;
                    rrect(x, top, cw, ch, 10.0, line);
                    rrect(x + 3.0, top + 3.0, cw - 6.0, ch - 6.0, 8.0, felt);
                }
            }
            let n = hand.len() as f32;
            let step = if n > 1.0 { ((wide - cw) / (n - 1.0)).min(cw + 8.0) } else { 0.0 };
            let start = mid - (cw + step * (n - 1.0).max(0.0)) / 2.0;
            for (k, d) in hand.iter().enumerate() {
                let q = 1.0 - ((t.map_or(9.0, |t| t.clock) - d.at) / 0.32).clamp(0.0, 1.0);
                let q = q * q;
                let (cx, cy) = (start + step * k as f32, top);
                let (cx, cy) = (cx + (1070.0 - cx) * q, cy + (112.0 - cy) * q);
                let up = !(house && k == 1 && t.is_some_and(|t| t.hole));
                let ink = card(cx, cy, S, d.card.suit, up);
                if up {
                    self.text(&rank(d.card), cx + 15.0 * S, cy + 26.0 * S, 25.0 * S, ink, 0.5);
                }
            }
        }
        let busy = self.game.betting();
        if bj {
            // Your bet lies beside your cards.
            let bet = t.map_or(self.game.stake(), |t| if busy { t.bet } else { self.game.stake() });
            let at = if many > 1 { vec2(if self.phone { 1080.0 } else { 1108.0 }, if self.phone { 250.0 } else { 330.0 }) } else { vec2(330.0, 440.0) };
            draw_circle_lines(at.x, at.y, 40.0, 3.0, line);
            for n in (0..3).rev() {
                self.chip(at + vec2(0.0, n as f32 * 5.0), bet, 27.0, true);
            }
            return;
        }
        // Baccarat: three places to bet on
        for (i, pick) in PICKS.into_iter().enumerate() {
            let r = Rect::new([300.0, 536.0, 746.0][i], 352.0, [220.0, 194.0, 220.0][i], 150.0);
            let (name, pays) = [("Player", "pays 1 to 1"), ("Tie", "pays 8 to 1"), ("Banker", "pays 0.95 to 1")][i];
            let mine = self.pick == pick;
            let hot = !busy && self.over(r);
            let won = t.and_then(|t| t.finish) == Some(Finish::Side(pick)) && (self.clock * 8.0).sin() > -0.3;
            rrect(r.x, r.y, r.w, r.h, 16.0, if won || mine { rgb(0xffd666) } else { mix(line, CREAM, 0.4) });
            rrect(r.x + 4.0, r.y + 4.0, r.w - 8.0, r.h - 8.0, 13.0, if hot { mix(felt, WHITE, 0.14) } else { felt });
            self.text(name, r.x + r.w / 2.0, r.y + 38.0, 32.0, CREAM, 0.5);
            self.text(pays, r.x + r.w / 2.0, r.y + 60.0, 17.0, mix(line, CREAM, 0.7), 0.5);
            if mine {
                let bet = t.map_or(self.game.stake(), |t| if busy { t.bet } else { self.game.stake() });
                for n in (0..3).rev() {
                    self.chip(vec2(r.x + r.w / 2.0, r.y + 100.0 + n as f32 * 5.0), bet, 27.0, true);
                }
            }
            if hot && self.click && self.screen == Screen::Play {
                self.pick = pick;
            }
        }
    }

    // ---- Roulette ----

    fn chips_down(&self) -> f32 {
        self.chips.iter().map(|c| c.1).sum()
    }
    /// Puts one more chip on a bet, as far as the purse goes.
    fn put_chip(&mut self, spot: Spot, worth: f32) {
        let worth = worth.min(self.game.gold.floor() - self.chips_down()).floor();
        if worth < 1.0 {
            self.board = ("All your gold is on the table".into(), 0.0, 0);
            return;
        }
        match self.chips.iter_mut().find(|c| c.0 == spot) {
            Some(c) => c.1 += worth,
            None => self.chips.push((spot, worth)),
        }
        self.game.all_in = false;
        self.audio.play_casino(&self.audio.tick, 0.4);
    }
    /// The bets of the last spin once more, as far as the purse goes.
    pub fn same_again(&mut self) {
        if !self.game.betting() {
            self.chips.clear();
            for (spot, worth) in self.before.clone() {
                self.put_chip(spot, worth);
            }
        }
    }
    pub fn spin_wheel(&mut self) -> bool {
        let ok = self.game.start_wheel(&self.chips);
        if ok {
            self.before = std::mem::take(&mut self.chips);
        }
        ok
    }

    fn room_wheel(&mut self) {
        let (busy, live) = (self.game.betting(), self.screen == Screen::Play);
        let (felt, line) = (rgb(0x1f6147), mix(rgb(0x2f7d5c), CREAM, 0.75));
        rrect(16.0, 82.0, 1248.0, 510.0, 30.0, INK);
        rrect(20.0, 86.0, 1240.0, 502.0, 27.0, rgb(0x7a4a2c));
        rrect(34.0, 100.0, 1212.0, 474.0, 18.0, BRASS);
        rrect(38.0, 104.0, 1204.0, 466.0, 15.0, felt);

        // The wheel
        let (cx, cy, rad) = (226.0, 338.0, 176.0);
        let mut landed = None;
        let mut turn = self.clock * 0.25;
        let mut ball = None;
        if let Some(t) = &self.game.table {
            turn = t.clock * 0.7;
            let seat = WHEEL.iter().position(|n| *n == t.pocket).unwrap_or(0) as f32;
            let home = turn + seat * std::f32::consts::TAU / 37.0;
            let rest = (1.0 - t.clock / (ROLL - 0.5)).max(0.0);
            let drop = (rest * 4.0).min(1.0);
            ball = Some((home - rest * rest * 38.0, 0.6 + 0.33 * drop));
            landed = t.finish.map(|_| t.pocket);
        }
        wheel(cx, cy, rad, turn, ball);
        for (i, n) in WHEEL.iter().enumerate() {
            let a = turn + i as f32 * std::f32::consts::TAU / 37.0;
            self.text(&format!("{n}"), cx + a.cos() * rad * 0.755, cy + a.sin() * rad * 0.755 + 4.5, 12.5, CREAM, 0.5);
        }
        if let Some(n) = landed {
            draw_poly(cx, cy, 40, 52.0, 0.0, if n == 0 { rgb(0x1f8a56) } else if is_red(n) { rgb(0xc4261d) } else { rgb(0x26161c) });
            self.loud(&format!("{n}"), cx, cy + 21.0, 60.0, CREAM, 0.5);
        }
        // The last pockets
        self.text("Last numbers", 434.0, 134.0, 16.0, line, 0.0);
        for (i, n) in self.pockets.iter().enumerate() {
            let x = 558.0 + i as f32 * 44.0;
            let c = if *n == 0 { rgb(0x1f8a56) } else if is_red(*n) { rgb(0xc4261d) } else { rgb(0x26161c) };
            rrect(x, 114.0, 39.0, 28.0, 8.0, if i == 0 { rgb(0xffd666) } else { INK });
            rrect(x + 2.0, 116.0, 35.0, 24.0, 6.0, c);
            self.text(&format!("{n}"), x + 19.5, 134.0, 17.0, CREAM, 0.5);
        }

        // The layout. Everything the bet under the mouse covers lights up.
        let aim = spot_at(self.mouse).filter(|_| !busy);
        let flash = (self.clock * 8.0).sin() > -0.3;
        for c in 0..12 {
            for r in 0..3 {
                let (b, n) = (cell(c, r), number(c, r));
                let paint = if is_red(n) { rgb(0xc4261d) } else { rgb(0x26161c) };
                let lit = aim.is_some_and(|s| s.covers(n));
                let won = landed == Some(n) && flash;
                draw_rectangle(b.x, b.y, b.w, b.h, if won { rgb(0xffd666) } else { line });
                draw_rectangle(b.x + 1.5, b.y + 1.5, b.w - 3.0, b.h - 3.0, felt);
                rrect(b.x + 6.0, b.y + 6.0, b.w - 12.0, b.h - 12.0, 15.0, if lit { mix(paint, WHITE, 0.35) } else { paint });
                self.text(&format!("{n}"), b.x + b.w / 2.0, b.y + b.h / 2.0 + 8.0, 24.0, CREAM, 0.5);
            }
        }
        for (spot, b, label) in fields() {
            let won = landed.is_some_and(|n| spot.covers(n)) && flash;
            let paint = match spot {
                Spot::Red => rgb(0xc4261d),
                Spot::Black => rgb(0x26161c),
                Spot::Zero => rgb(0x1f8a56),
                _ => felt,
            };
            draw_rectangle(b.x, b.y, b.w, b.h, if won { rgb(0xffd666) } else { line });
            draw_rectangle(b.x + 2.0, b.y + 2.0, b.w - 4.0, b.h - 4.0, if aim == Some(spot) { mix(paint, WHITE, 0.25) } else { paint });
            self.text(&label, b.x + b.w / 2.0, b.y + b.h / 2.0 + 7.0, 20.0, CREAM, 0.5);
        }
        let down = self.game.table.as_ref().filter(|_| busy).map_or(&self.chips, |t| &t.chips);
        for (spot, worth) in down {
            self.chip(chip_at(*spot), *worth, 15.0, true);
        }

        // What the bet under the mouse would do, and the buttons
        let worth = self.game.stake();
        let total: f32 = down.iter().map(|c| c.1).sum();
        let help = match aim {
            Some(s) => format!("{}: {} gold wins {} more", told(s), num(worth), num(worth * (s.pays() - 1.0))),
            None if busy => "No more bets".into(),
            None if self.touch => "Tap to put chips down, also on lines and corners".into(),
            None => "Click to put chips down, also on lines and corners. Right click takes them back".into(),
        };
        self.text(&help, 434.0, 476.0, 18.0, CREAM, 0.0);
        self.text(&format!("On the table: {}", num(total.max(0.0) + 0.0)), 1230.0, 476.0, 18.0, rgb(0xffd666), 1.0);
        for (i, (label, on)) in [
            ("Undo", !self.chips.is_empty()),
            ("Clear", !self.chips.is_empty()),
            ("Double all", !self.chips.is_empty()),
            ("Same again (A)", !self.before.is_empty()),
        ]
        .into_iter()
        .enumerate()
        {
            let r = Rect::new(434.0 + i as f32 * 201.0, 494.0, 192.0, if self.phone { 62.0 } else { 44.0 });
            let (hit, lift) = self.button(r, CREAM, on && !busy);
            self.text(label, r.x + r.w / 2.0, r.y + r.h / 2.0 + 8.0 + lift, if self.phone { 26.0 } else { 20.0 }, INK, 0.5);
            if hit && live && !busy {
                self.click = false;
                match i {
                    0 => {
                        self.chips.pop();
                    }
                    1 => self.chips.clear(),
                    2 => {
                        for (spot, worth) in self.chips.clone() {
                            self.put_chip(spot, worth);
                        }
                    }
                    _ => self.same_again(),
                }
            }
        }
        if let Some(spot) = aim.filter(|_| live) {
            // A finger may slide to the right line before it lets go.
            if self.click || (self.touch && self.finger.up) {
                self.click = false;
                // All in puts down whatever is left.
                let worth = if self.game.all_in { f32::MAX } else { worth };
                self.put_chip(spot, worth);
            } else if is_mouse_button_pressed(MouseButton::Right) {
                self.chips.retain(|c| c.0 != spot);
            }
        }
    }
}

/// The symbols that stand for a result, and how many of them.
pub fn pictures(o: Outcome) -> (Sym, usize) {
    match o {
        Outcome::Jackpot => (Sym::Coin, 3),
        Outcome::ThreeBeast => (Sym::Beast, 3),
        Outcome::ThreeMeteor => (Sym::Meteor, 3),
        Outcome::ThreeBow => (Sym::Bow, 3),
        Outcome::ThreeClub => (Sym::Club, 3),
        Outcome::ThreeSkull => (Sym::Skull, 3),
        Outcome::PairCoin => (Sym::Coin, 2),
        Outcome::PairBow => (Sym::Bow, 2),
        Outcome::PairClub => (Sym::Club, 2),
        Outcome::Nothing => (Sym::Skull, 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chip_lies_where_its_bet_was_clicked() {
        let mut seen = std::collections::HashSet::new();
        for x in 0..900 {
            for y in 0..400 {
                if let Some(s) = spot_at(vec2(420.0 + x as f32, 140.0 + y as f32)) {
                    let covered = (0..=36).filter(|n| s.covers(*n)).count() as f32;
                    assert_eq!(covered * s.pays(), 36.0, "{s:?}");
                    if seen.insert(format!("{s:?}")) && !matches!(s, Spot::Street(_) | Spot::Six(_)) {
                        assert_eq!(spot_at(chip_at(s)), Some(s));
                    }
                }
            }
        }
        // 37 numbers, 57 pairs, 12 streets, 22 corners, 11 sixes, 3 rows, 3 dozens and 6 even chances
        assert_eq!(seen.len(), 37 + 57 + 12 + 22 + 11 + 12);
    }
}
