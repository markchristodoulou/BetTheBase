//! Touch screens, and a layout with fewer and bigger things for phones.

use super::*;

/// How much bigger the bars, buttons and menus over the battlefield are on a phone.
pub const BIG: f32 = 1.3;
/// Height of the strip with cards under the battlefield.
pub const STRIP: f32 = 150.0;
/// Width of the column with the bets in the casino.
const COLUMN: f32 = 300.0;

/// What the finger does. On a computer only `press` and `at` matter.
#[derive(Default)]
pub struct Finger {
    /// It touched the screen in this frame, or left it.
    pub press: bool,
    pub up: bool,
    pub down: bool,
    /// It went too far for a tap.
    pub moved: bool,
    /// How long it has been down.
    pub held: f32,
    from: Vec2,
    at: Vec2,
    /// How far it went since the last frame, up and down.
    pub slide: f32,
}

/// Labels without the key in brackets behind them.
pub fn keyless(s: &str) -> String {
    let mut out = s.to_string();
    while let Some(i) = out.find(" (") {
        let Some(n) = out[i..].find(')') else { break };
        let key = &out[i + 2..i + n];
        if key != "Esc" && !(key.len() == 1 && key.chars().all(|c| c.is_ascii_uppercase())) {
            break;
        }
        out.replace_range(i..=i + n, "");
    }
    out
}

impl App {
    /// Reads the finger or the mouse, and finds out which of them is used.
    pub fn feel(&mut self, dt: f32) {
        self.touch = save::touch();
        self.phone = self.touch && screen_width().min(screen_height()) < 560.0;
        let at = Fit::now(false, self.phone).pixels();
        let f = &mut self.finger;
        f.press = is_mouse_button_pressed(MouseButton::Left);
        f.up = is_mouse_button_released(MouseButton::Left);
        if f.press {
            (f.from, f.at, f.moved, f.held) = (at, at, false, 0.0);
        }
        f.down = is_mouse_button_down(MouseButton::Left);
        f.moved |= (f.down || f.up) && at.distance(f.from) > 10.0;
        f.slide = if f.down && f.moved { at.y - f.at.y } else { 0.0 };
        f.at = at;
        f.held += if f.down { dt } else { 0.0 };
        // A tap counts when the finger leaves, so sliding and holding can mean something else.
        self.click = if self.touch { f.up && !f.moved && f.held < 0.6 } else { f.press };
    }
    /// Where the mouse is in this layout. A finger that left the screen is nowhere.
    pub fn point(&self, fit: &Fit) -> Vec2 {
        if self.touch && !self.finger.down && !self.finger.up { vec2(-9e5, -9e5) } else { fit.mouse() }
    }
    /// Draws something with another fit, then goes back.
    pub fn within(&mut self, fit: Fit, draw: impl FnOnce(&mut App)) {
        let old = (self.fit, self.mouse);
        self.fit = fit;
        self.mouse = self.point(&fit);
        set_camera(&fit.camera(Vec2::ZERO));
        draw(self);
        (self.fit, self.mouse) = old;
        set_camera(&self.fit.camera(Vec2::ZERO));
    }
    /// The battlefield itself.
    pub fn land(&self) -> Fit {
        Fit::now(true, self.phone)
    }
    /// The bars and buttons over the battlefield.
    pub fn hud_fit(&self) -> Fit {
        let f = self.land();
        if self.phone { f.grown(BIG, vec2(W / 2.0, f.t), vec2(W / 2.0, f.t)) } else { f }
    }
    /// A tower's menu.
    pub fn menu_fit(&self) -> Fit {
        if self.phone { self.land().grown(BIG, Vec2::ZERO, Vec2::ZERO) } else { self.land() }
    }
    /// The panel between rounds, in the corner over the cards.
    pub fn break_fit(&self) -> Fit {
        let b = pages::BREAK;
        let f = self.land();
        if self.phone { f.grown(1.17, vec2(b.x + b.w, b.y + b.h), vec2(f.r - 12.0, PANEL - 20.0)) } else { f }
    }
    /// Where a tower or hero would go: a little above a finger that slides, so it can be seen.
    pub fn aim(&self) -> Vec2 {
        self.mouse - vec2(0.0, if self.touch && self.finger.moved { 46.0 } else { 0.0 })
    }
    /// Whether a finger rests on this, to hear more about it.
    fn asked(&self, r: Rect) -> bool {
        let f = &self.finger;
        f.down && !f.moved && f.held > 0.3 && self.over(r) && self.screen == Screen::Play
    }

    // ---- Full pages ----

    /// The open page. On a phone it is as wide as the screen, and slides up and down.
    pub fn draw_sheet(&mut self) {
        let over = self.screen == Screen::Play && self.game.phase == Phase::Over;
        let size = match self.screen {
            Screen::Tech => (1230.0, 694.0),
            Screen::Help | Screen::Enemies | Screen::Vault => (1040.0, 650.0),
            Screen::Odds | Screen::Settings => (860.0, 650.0),
            Screen::Age => (900.0, 560.0),
            Screen::Paused => (480.0, 470.0),
            Screen::Play if over => (660.0, 480.0),
            _ => return,
        };
        if !self.phone {
            return self.draw_page();
        }
        if self.page != self.screen {
            (self.page, self.scroll, self.glide) = (self.screen, 0.0, 0.0);
        }
        let base = Fit::now(false, true);
        let (sw, sh) = ((base.r - base.l) * base.k, (base.b - base.t) * base.k);
        let high = size.1 + 30.0;
        let k = (sw / (size.0 + 40.0)).min((sh / high).max(0.78));
        let most = (high - sh / k).max(0.0);
        // It follows the finger, and glides on for a moment.
        if self.finger.down {
            self.glide = self.finger.slide;
        } else {
            self.glide *= 0.92;
        }
        self.scroll = (self.scroll - self.glide / k).clamp(0.0, most);
        let (w, t) = (sw / k, self.scroll - if most > 0.0 { 0.0 } else { (sh / k - high) / 2.0 });
        let fit = Fit { k, l: (W - w) / 2.0, r: (W + w) / 2.0, t, b: t + sh / k, turn: base.turn };
        let closes = matches!(self.screen, Screen::Help | Screen::Enemies | Screen::Vault | Screen::Odds | Screen::Settings);
        self.within(fit, |a| {
            // The cross stays where it is, above the page.
            let at = vec2(((W + size.0) / 2.0 - 34.0).min(fit.r - 36.0), fit.t + 40.0);
            let hit = closes && a.click && a.mouse.distance(at) < 38.0;
            if hit {
                a.click = false;
            }
            a.draw_page();
            if closes {
                draw_poly(at.x, at.y, 32, 27.0, 0.0, INK);
                draw_poly(at.x, at.y, 32, 23.0, 0.0, RED);
                for d in [-1.0, 1.0] {
                    draw_line(at.x - 9.0, at.y - 9.0 * d, at.x + 9.0, at.y + 9.0 * d, 5.0, CREAM);
                }
            }
            if most > 0.0 {
                let (x, all) = (fit.r - 9.0, fit.b - fit.t - 16.0);
                let bar = all * (fit.b - fit.t) / high;
                rrect(x, fit.t + 8.0, 5.0, all, 2.5, fade(CREAM, 0.25));
                rrect(x, fit.t + 8.0 + (all - bar) * a.scroll / most, 5.0, bar, 2.5, fade(CREAM, 0.9));
            }
            if hit {
                a.screen = a.behind;
            }
        });
    }
    fn draw_page(&mut self) {
        match self.screen {
            Screen::Home => {}
            Screen::Tech => self.draw_tech(),
            Screen::Help => self.draw_help(),
            Screen::Enemies => self.draw_enemies(),
            Screen::Paused => self.draw_paused(),
            Screen::Odds => self.draw_odds(),
            Screen::Age => self.draw_age(),
            Screen::Vault => self.draw_vault(),
            Screen::Settings => self.draw_settings(),
            Screen::Play if self.game.phase == Phase::Over => self.draw_end(),
            Screen::Play => {}
        }
    }

    // ---- Under the battlefield ----

    pub fn draw_strip(&mut self) {
        let f = self.fit;
        draw_rectangle(f.l, PANEL, f.r - f.l, f.b - PANEL, FELT);
        draw_rectangle(f.l, PANEL - 5.0, f.r - f.l, 12.0, INK);
        draw_rectangle(f.l, PANEL - 2.0, f.r - f.l, 6.0, BRASS);
        let (top, high) = (PANEL + 13.0, STRIP - 24.0);
        let live = self.screen == Screen::Play;
        // Whoever goes back to the cards is done with a tower's menu.
        if live && self.finger.press && self.mouse.y > PANEL {
            self.chosen = None;
        }

        let left = f.l + 14.0;
        coin(left + 15.0, top + 20.0, 14.0);
        self.text(&num(self.game.gold.floor()), left + 36.0, top + 31.0, if self.game.gold < 10_000.0 { 32.0 } else { 25.0 }, rgb(0xffd666), 0.0);
        self.text("Army", left + 3.0, top + 66.0, 20.0, fade(CREAM, 0.75), 0.0);
        self.text(&format!("{} of {}", self.game.army(), self.game.army_max()), left + 3.0, top + 90.0, 23.0, CREAM, 0.0);

        for (i, (label, tab)) in [("Troops", Cards::Troops), ("Towers", Cards::Towers), ("Heroes", Cards::Heroes)].into_iter().enumerate() {
            let r = Rect::new(left + 128.0, top - 2.0 + i as f32 * 44.0, 98.0, 40.0);
            let open = self.shelf_tab == tab;
            rrect(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0, 11.0, INK);
            rrect(r.x, r.y, r.w, r.h, 9.0, if open { GOLD } else { rgb(0x8a2a38) });
            self.text(label, r.x + r.w / 2.0, r.y + 28.0, 23.0, if open { INK } else { CREAM }, 0.5);
            if self.over(r) && self.click && live {
                self.shelf_tab = tab;
                self.placing = None;
                self.click = false;
            }
        }

        // The way into the casino
        let r = Rect::new(f.r - 150.0, top, 136.0, high);
        let (hit, lift) = self.button(r, RED, true);
        symbol(Sym::Coin, r.x + 68.0, r.y + 44.0 + lift, 0.9, self.game.age());
        self.text("Casino", r.x + 68.0, r.y + 106.0 + lift, 31.0, CREAM, 0.5);
        if hit && live {
            self.click = false;
            return self.visit(true);
        }

        let (from, to) = (left + 240.0, f.r - 164.0);
        let place = |i: usize, n: usize| {
            let pitch = (to - from + 6.0) / n as f32;
            Rect::new(from + i as f32 * pitch, top, pitch - 6.0, high)
        };
        match self.shelf_tab {
            Cards::Troops => {
                for (i, kind) in SQUADS.concat().into_iter().enumerate() {
                    self.small_troop(kind, place(i, KINDS.len()));
                }
            }
            Cards::Towers => (0..TOWERS.len()).for_each(|i| self.small_tower(TOWERS[i], place(i, TOWERS.len()))),
            Cards::Heroes => (0..HEROES.len()).for_each(|i| self.small_hero(HEROES[i], place(i, HEROES.len()))),
        }
        self.small_queue(from);
    }

    /// A name in one or two lines, as big as the card allows.
    fn title(&self, s: &str, r: Rect, y: f32) {
        let lines = if s.contains(' ') && s.len() > 8 { pages::halves(s) } else { [s, ""] };
        let long = lines.iter().map(|l| l.len()).max().unwrap_or(1) as f32;
        let size = (r.w * 1.75 / long).min(19.0);
        let first = if lines[1].is_empty() { y + 25.0 } else { y + 18.0 };
        for (i, l) in lines.iter().enumerate() {
            self.text(l, r.x + r.w / 2.0, first + i as f32 * 16.0, size, INK, 0.5);
        }
    }
    fn cost(&self, price: f32, r: Rect, y: f32, on: bool) {
        let mid = r.x + r.w / 2.0;
        let size = if price >= 1000.0 { 21.0 } else { 25.0 };
        let w = self.text(&tag(price), mid + 9.0, y + r.h - 11.0, size, if on { INK } else { rgb(0x7d5a50) }, 0.5);
        coin(mid - w / 2.0 - 4.0, y + r.h - 19.0, 8.5);
    }

    fn small_troop(&mut self, kind: Kind, r: Rect) {
        let g = &self.game;
        let (age, joined, on) = (g.troop_age(kind), g.joined(kind), g.can_buy(kind));
        let waiting = if g.phase == Phase::Break { g.benched(kind) } else { 0 };
        let mid = r.x + r.w / 2.0;
        // Troops that wait for the round can be sent home from the corner.
        let corner = Rect::new(r.x - 3.0, r.y + 32.0, 40.0, 42.0);
        if waiting > 0 && self.over(corner) && self.click && self.screen == Screen::Play {
            self.game.dismiss(kind);
            self.audio.play(&self.audio.coin, 0.3);
            self.click = false;
        }
        let (hit, lift) = self.button(r, if joined { CREAM } else { rgb(0xb9a48e) }, on);
        let y = r.y + lift;
        self.title(name(kind, age), r, y);
        let wide = if places(kind) > 1 && kind != Kind::Strong { 0.8 } else { 1.0 };
        let fig = Fig::new(mid + if waiting > 0 { 10.0 } else { 0.0 }, y + 92.0, 1.0, (52.0 / tall(kind)).min(0.9) * wide * slim(kind, age));
        let fig = fig.unit(kind, age, team(Side::Player), 0.0, 0.0);
        if joined { fig.draw(0.0, !on) } else { fig.shadow() }
        // Its type, which decides what it beats
        if let Some(c) = class(kind).filter(|_| joined) {
            badge(c, r.x + r.w - 13.0, y + 47.0, 9.0);
        }
        if !joined {
            self.text(&format!("Round {}", rounds::joins(kind)), mid, y + r.h - 11.0, 18.0, INK, 0.5);
        } else {
            self.cost(self.game.price(kind), r, y, on);
        }
        if waiting > 0 {
            let (cx, cy) = (r.x + 15.0, y + 47.0);
            draw_poly(cx, cy, 24, 13.0, 0.0, INK);
            draw_poly(cx, cy, 24, 10.5, 0.0, RED);
            draw_rectangle(cx - 5.5, cy - 1.8, 11.0, 3.6, CREAM);
            self.text(&format!("x{waiting}"), cx, cy + 31.0, 18.0, rgb(0xa3261e), 0.5);
        }
        if hit && self.screen == Screen::Play {
            self.click = false;
            self.game.buy(kind);
        }
        if self.asked(r) {
            let (hp, dmg) = self.game.strength(kind);
            let line = format!("Health {}, damage {} every {:.1}s", num(hp.round()), num(dmg.round()), stats(kind, 0).every);
            let beats = class(kind).map_or(String::new(), |c| format!(". Beats {}", ["fighters", "shooters", "heavies"][c.beats() as usize]));
            self.note(r, &[about(kind), &format!("{line}{beats}")]);
        }
    }

    fn small_tower(&mut self, kind: TowerKind, r: Rect) {
        let g = &self.game;
        let (known, on, mine) = (g.tower_known(kind), g.can_tower(kind), self.placing == Some(Placing::Tower(kind)));
        let (hit, lift) = self.button(r, if mine { GOLD } else { rgb(0xdfe8d2) }, on);
        let y = r.y + lift;
        self.title(tower_stats(kind, 0).name, r, y);
        Fig::new(r.x + r.w / 2.0 + 3.0, y + 93.0, 1.0, 0.82).tower(kind, 0, team(Side::Player), 0.0).draw(0.0, !on);
        if known {
            self.cost(self.game.tower_cost(kind), r, y, on);
        } else {
            self.text("Lightning tech", r.x + r.w / 2.0, y + r.h - 12.0, 16.0, INK, 0.5);
        }
        if hit && self.screen == Screen::Play {
            self.click = false;
            self.pick_tower(kind);
        }
        if on && !mine && self.pulled(r) {
            self.pick_tower(kind);
        }
        if self.asked(r) {
            let what = tower_about(kind);
            self.note(r, &[&what.join(" ")]);
        }
    }

    fn small_hero(&mut self, h: Hero, r: Rect) {
        let (a, g) = (h.about(), &self.game);
        let (known, here, on, mine) = (g.hero_known(h), g.led_by(h), g.can_hero(h), self.placing == Some(Placing::Hero(h)));
        let paper = match () {
            _ if mine => GOLD,
            _ if here => rgb(0xbfe3b0),
            _ if known => rgb(0xf6e3b8),
            _ => rgb(0xb9a48e),
        };
        let (hit, lift) = self.button(r, paper, on);
        let y = r.y + lift;
        self.title(a.name, r, y);
        let fig = Fig::new(r.x + r.w / 2.0, y + 94.0, 1.0, 0.6).hero(h, team(Side::Player), 0.0);
        if known { fig.draw(0.0, !on && !here) } else { fig.shadow() }
        let mid = r.x + r.w / 2.0;
        if here {
            self.text("Here", mid, y + r.h - 11.0, 21.0, rgb(0x1c6b52), 0.5);
        } else if known {
            self.cost(g.hero_cost(h), r, y, on);
        } else {
            self.text(["", "Bronze", "Middle", "Civil War", "Modern", "Space"][h.age()], mid, y + r.h - 11.0, 17.0, INK, 0.5);
        }
        if hit && self.screen == Screen::Play {
            self.click = false;
            self.pick_hero(h);
        }
        if on && !mine && self.pulled(r) {
            self.pick_hero(h);
        }
        if self.asked(r) {
            let spot = vec2(r.x.min(self.fit.r - 424.0 * BIG - 14.0), PANEL - 14.0);
            let fit = self.fit.grown(BIG, vec2(0.0, 152.0), spot);
            self.within(fit, |app| app.hero_sheet(h, 0.0, 0.0));
        }
    }
    /// Whether a finger pulled this card up towards the map.
    fn pulled(&self, r: Rect) -> bool {
        let f = &self.finger;
        let from = self.mouse + (f.from - f.at) / self.fit.k;
        f.down && f.moved && r.contains(from) && self.mouse.y < PANEL && self.screen == Screen::Play
    }

    /// A few words above a card that a finger rests on.
    fn note(&self, card: Rect, lines: &[&str]) {
        let w = lines.iter().map(|l| l.len()).max().unwrap_or(1) as f32 * 11.0 + 40.0;
        let h = 18.0 + lines.len() as f32 * 28.0;
        let x = (card.x + card.w / 2.0 - w / 2.0).clamp(self.fit.l + 12.0, self.fit.r - w - 12.0);
        let y = PANEL - h - 14.0;
        rrect(x - 3.0, y - 3.0, w + 6.0, h + 6.0, 14.0, INK);
        rrect(x, y, w, h, 11.0, CREAM);
        for (i, l) in lines.iter().enumerate() {
            self.text(l, x + w / 2.0, y + 30.0 + i as f32 * 28.0, 22.0, if i == 0 { rgb(0xa3261e) } else { INK }, 0.5);
        }
    }

    /// Troops in training stand over the strip. A tap takes one out again.
    fn small_queue(&mut self, left: f32) {
        if self.placing.is_some() || self.chosen.is_some() {
            return;
        }
        let mut away = None;
        for (i, order) in self.game.queue.iter().enumerate() {
            let r = Rect::new(left + i as f32 * 54.0, PANEL - 60.0, 48.0, 48.0);
            rrect(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0, 10.0, INK);
            rrect(r.x, r.y, r.w, r.h, 8.0, if i == 0 { CREAM } else { rgb(0xe6d3b3) });
            let long = if places(order.kind) > 1 && order.kind != Kind::Strong { 0.7 } else { 1.0 };
            let fig = Fig::new(r.x + 23.0, r.y + 38.0, 1.0, (32.0 / tall(order.kind)).min(0.55) * long * slim(order.kind, self.game.troop_age(order.kind)));
            fig.unit(order.kind, self.game.troop_age(order.kind), team(Side::Player), 0.0, 0.0).draw(0.0, false);
            if i == 0 {
                rrect(r.x + 4.0, r.y + 39.0, 40.0, 6.0, 3.0, rgb(0xcbb48f));
                rrect(r.x + 4.0, r.y + 39.0, (40.0 * self.game.trained()).max(6.0), 6.0, 3.0, rgb(0x2f8f6b));
            }
            let (cx, cy) = (r.x + r.w - 5.0, r.y + 4.0);
            draw_poly(cx, cy, 20, 9.0, 0.0, INK);
            draw_poly(cx, cy, 20, 7.0, 0.0, RED);
            for d in [-1.0, 1.0] {
                draw_line(cx - 3.0, cy - 3.0 * d, cx + 3.0, cy + 3.0 * d, 2.0, CREAM);
            }
            if self.over(r) && self.click && self.screen == Screen::Play {
                away = Some(i);
            }
        }
        if let Some(i) = away {
            self.click = false;
            self.cancel(i);
        }
    }

    // ---- The casino ----

    /// The room, without what does not fit, and with all bets in a column on the right.
    pub fn room_fit(&self) -> Fit {
        let base = Fit::now(false, true);
        let (sw, sh) = ((base.r - base.l) * base.k, (base.b - base.t) * base.k);
        let (from, to) = match self.parlor {
            Parlor::Slots => (12.0, 1030.0),
            Parlor::Roulette => (12.0, 1268.0),
            _ => (150.0, 1180.0),
        };
        let k = (sw / (to - from + COLUMN)).min(sh / 600.0);
        let spare = sw / k - (to - from + COLUMN);
        let l = from - spare / 2.0;
        Fit { k, l, r: l + sw / k, t: 0.0, b: sh / k, turn: base.turn }
    }

    pub fn room_column(&mut self, frame: Color) {
        let f = self.fit;
        let (busy, live) = (self.game.betting(), self.screen == Screen::Play);
        let (x, w) = (f.r - COLUMN + 10.0, COLUMN - 22.0);
        draw_rectangle(x - 14.0, 66.0, f.r - x + 14.0, f.b - 66.0, INK);
        draw_rectangle(x - 10.0, 66.0, f.r - x + 10.0, f.b - 66.0, frame);

        let purse = self.game.gold.floor().max(0.0);
        let running = match (&self.game.spin, &self.game.table) {
            (Some(s), _) => Some(s.bet),
            (_, Some(t)) if busy => Some(t.bet),
            _ => None,
        };
        let wheel = self.parlor == Parlor::Roulette;
        let stake = running.unwrap_or(self.game.stake());
        self.text(if wheel && !busy { "Chip" } else { "Bet" }, x + 4.0, 98.0, 20.0, CREAM, 0.0);
        self.text(&num(stake), x + 4.0, 129.0, 33.0, rgb(0xffd666), 0.0);
        let r = Rect::new(x + w - 134.0, 84.0, 130.0, 48.0);
        let (hit, lift) = self.button(r, if self.game.all_in { GOLD } else { CREAM }, !busy && purse >= 1.0);
        self.text("All in", r.x + 65.0, r.y + 33.0 + lift, 27.0, INK, 0.5);
        if hit && live {
            self.game.all_in = !self.game.all_in;
            self.click = false;
        }
        self.drag_bar(Rect::new(x + 18.0, 148.0, w - 36.0, 32.0), stake, purse, live && !busy);
        for (i, worth) in casino::CHIPS.into_iter().enumerate() {
            let at = vec2(x + w / 2.0 + ((i % 3) as f32 - 1.0) * 88.0, 222.0 + (i / 3) as f32 * 62.0);
            let on = !busy && worth <= purse;
            self.chip(at, worth, 27.0, on);
            if on && self.click && live && self.mouse.distance(at) < 34.0 {
                self.click = false;
                self.game.bet = worth;
                self.game.all_in = false;
                self.audio.play_casino(&self.audio.tick, 0.3);
            }
        }
        // The slot machine has a display of its own.
        let slots = self.parlor == Parlor::Slots;
        if !slots {
            self.display(Rect::new(x + 3.0, 322.0, w - 6.0, 46.0), 25.0);
        }

        // What to do takes all the room that is left, above the odds.
        let odds = Rect::new(x + 3.0, f.b - 58.0, w - 6.0, 44.0);
        let (hit, lift) = self.button(odds, BRASS, true);
        self.text("Odds and prizes", odds.x + odds.w / 2.0, odds.y + 30.0 + lift, 23.0, INK, 0.5);
        if hit && live {
            self.click = false;
            return self.show(Screen::Odds);
        }
        let top = if slots { 326.0 } else { 382.0 };
        let high = odds.y - 14.0 - top;
        let turn = self.game.table.as_ref().filter(|t| t.stage == Stage::YourTurn).map(|t| num(t.stake));
        if let Some(more) = turn {
            let moves = [
                ("Hit", String::new(), RED, true),
                ("Stand", String::new(), team(Side::Player), true),
                ("Double", format!("+{more}"), GOLD, self.game.can_double()),
                ("Split", format!("+{more}"), GOLD, self.game.can_split()),
            ];
            let (bw, bh) = ((w - 14.0) / 2.0, (high - 10.0) / 2.0);
            for (i, (label, more, c, on)) in moves.into_iter().enumerate() {
                let r = Rect::new(x + 3.0 + (i % 2) as f32 * (bw + 8.0), top + (i / 2) as f32 * (bh + 12.0), bw, bh);
                let (hit, lift) = self.button(r, c, on);
                let (mid, ink) = (r.x + bw / 2.0, if i < 2 { CREAM } else { INK });
                let y = r.y + bh / 2.0 + lift;
                self.text(label, mid, if more.is_empty() { y + 10.0 } else { y + 1.0 }, 31.0, ink, 0.5);
                self.text(&more, mid, y + 23.0, 20.0, ink, 0.5);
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
        let on = if wheel { !busy && !self.chips.is_empty() } else { self.game.can_bet() };
        let r = Rect::new(x + 3.0, top, w - 6.0, high);
        let (hit, lift) = self.button(r, RED, on);
        let c = if on { CREAM } else { rgb(0xc9b3a8) };
        let mid = r.y + high / 2.0 + lift;
        let need = wheel && !busy && !on;
        let word = if matches!(self.parlor, Parlor::Slots | Parlor::Roulette) { "SPIN" } else { "DEAL" };
        self.text(word, r.x + r.w / 2.0, mid + if need { 12.0 } else { 20.0 }, 60.0, c, 0.5);
        if need {
            self.text("Put a chip on the table", r.x + r.w / 2.0, mid + 40.0, 19.0, c, 0.5);
        }
        if hit && live {
            self.click = false;
            self.bet();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_left_out_of_labels() {
        for (s, short) in [("Speed 1x (F)", "Speed 1x"), ("Pull back (Z), 39 s left", "Pull back, 39 s left"), ("Back to battle (Esc)", "Back to battle"), (" (+25%)", " (+25%)"), ("2 points (1 of 5)", "2 points (1 of 5)")] {
            assert_eq!(keyless(s), short);
        }
    }

    #[test]
    fn a_turned_phone_keeps_places_apart() {
        // Landscape and turned portrait show the same land.
        let (wide, tall) = (Fit::of(844.0, 390.0, true, true), Fit::of(390.0, 844.0, true, true));
        assert!(!wide.turn && tall.turn);
        assert_eq!((wide.k, wide.l, wide.t, wide.r), (tall.k, tall.l, tall.t, tall.r));
        // All of the path fits, with room for the strip.
        assert!(wide.l <= 0.0 && wide.t <= 0.0 && wide.b == PANEL + STRIP);
        let big = wide.grown(BIG, vec2(640.0, wide.t), vec2(640.0, wide.t));
        assert!((big.t - wide.t).abs() < 0.01 && ((big.r - big.l) * BIG - (wide.r - wide.l)).abs() < 0.01);
    }
}
