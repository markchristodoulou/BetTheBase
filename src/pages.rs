//! Every full page and sheet: home, tech tree, the break between rounds, help, enemies, pause and the end.

use super::*;
use sim::gems::PERKS;
use sim::tech::{Tech, PAGES, TREE};

/// Where the panel between rounds sits: over the enemy's land. It folds away to show the map.
pub const BREAK: Rect = Rect { x: 668.0, y: 84.0, w: 584.0, h: 298.0 };

/// Two short lines read better than one tiny one.
pub fn halves(line: &str) -> [&str; 2] {
    let half = line.char_indices().filter(|c| c.1 == ' ').min_by_key(|c| c.0.abs_diff(line.len() / 2)).map_or(line.len(), |c| c.0);
    [&line[..half], line[half..].trim()]
}

impl App {
    /// Home draws its own scenery instead of the battle, also behind the sheets opened from it.
    pub fn on_home(&self) -> bool {
        let sheet = matches!(self.screen, Screen::Help | Screen::Enemies | Screen::Vault | Screen::Settings);
        self.screen == Screen::Home || (sheet && self.behind == Screen::Home)
    }

    pub fn draw_home(&mut self) {
        let (f, t) = (self.fit, self.clock);
        // Sunset sky, hills and the road to the enemy
        let bands = [0x7f1c2e, 0xa92f30, 0xcf5532, 0xe8823a, 0xf4ad4c, 0xf9cc74];
        let horizon = 500.0;
        let step = (horizon - f.t) / bands.len() as f32;
        for (i, c) in bands.iter().enumerate() {
            draw_rectangle(f.l, f.t + i as f32 * step, f.r - f.l, step + 1.0, rgb(*c));
        }
        for (r, a) in [(210.0, 0.16), (165.0, 0.25), (120.0, 1.0)] {
            draw_poly(W / 2.0, horizon - 20.0, 60, r, 0.0, fade(rgb(0xffe9a8), a));
        }
        for i in 0..9 {
            let x = f.l + (f.r - f.l) * i as f32 / 8.0;
            draw_ellipse(x, horizon + 34.0, 190.0, 74.0 + (i * 37 % 40) as f32, 0.0, rgb(0xb5562f));
        }
        draw_rectangle(f.l, horizon + 20.0, f.r - f.l, f.b - horizon, rgb(0xd68f45));
        draw_ellipse(W / 2.0, horizon + 60.0, 900.0, 60.0, 0.0, rgb(0xe2a356));
        draw_rectangle(f.l, 604.0, f.r - f.l, 86.0, rgb(0x9c5a2e));
        draw_rectangle(f.l, 609.0, f.r - f.l, 76.0, rgb(0xf6d596));
        for i in 0..24 {
            let x = f.l + (i * 97 % 1400) as f32;
            draw_ellipse(x, 622.0 + (i * 29 % 50) as f32, 16.0, 3.0, 0.0, rgb(0xe8bf78));
        }

        // Your casino against their castle
        base(Side::Player, 5, 292.0, 606.0, 1.5, 0.0, t);
        base(Side::Enemy, 2, W - 292.0, 606.0, 1.5, 0.0, t);
        let sign = Rect::new(92.0, 396.0, 176.0, 46.0);
        rrect(sign.x - 5.0, sign.y - 5.0, sign.w + 10.0, sign.h + 10.0, 14.0, INK);
        rrect(sign.x, sign.y, sign.w, sign.h, 10.0, RED);
        bulbs(sign.x + 6.0, sign.y + 6.0, sign.w - 12.0, sign.h - 12.0, 16.0, t, false);
        self.text("Casino", sign.x + 88.0, sign.y + 33.0, 30.0, CREAM, 0.5);

        // Both armies marching on the spot
        let (us, them) = (team(Side::Player), team(Side::Enemy));
        let walk = t * 46.0;
        let bob = |i: f32| ((t * 5.0 + i).sin() * 1.5).abs();
        let ours = [(56.0, 660.0, Kind::Heavy, 5, 1.0), (170.0, 672.0, Kind::Heavy, 3, 1.0), (264.0, 664.0, Kind::Ranged, 4, 1.25), (334.0, 676.0, Kind::Strong, 0, 1.15), (414.0, 664.0, Kind::Melee, 1, 1.25)];
        let theirs = [(1216.0, 668.0, Kind::Boss, 0, 1.15), (1108.0, 676.0, Kind::Brute, 2, 1.2), (1034.0, 662.0, Kind::Shaman, 0, 1.2), (962.0, 676.0, Kind::Melee, 0, 1.2), (872.0, 668.0, Kind::Runner, 0, 1.25)];
        for (side, crowd) in [(1.0, ours), (-1.0, theirs)] {
            for (i, (x, y, kind, age, s)) in crowd.into_iter().enumerate() {
                draw_ellipse(x, y, enemy_stats(kind).half * 1.4 + 6.0, 6.0, 0.0, fade(INK, 0.28));
                let cloth = if side > 0.0 { us } else { them };
                Fig::new(x, y - bob(i as f32), side, s).unit(kind, age, cloth, walk + i as f32 * 9.0, 0.0).draw(0.0, false);
            }
        }
        Fig::new(1010.0 + (t * 0.4).sin() * 30.0, 392.0, -1.0, 1.15).unit(Kind::Balloon, 0, them, t * 20.0, 0.0).draw(0.0, false);

        // Marquee
        let m = Rect::new(W / 2.0 - 330.0, 36.0, 660.0, 150.0);
        for x in [m.x + 90.0, m.x + m.w - 90.0] {
            draw_line(x, f.t, x, m.y, 12.0, INK);
            draw_line(x, f.t, x, m.y, 6.0, BRASS);
        }
        rrect(m.x - 6.0, m.y - 6.0, m.w + 12.0, m.h + 16.0, 34.0, INK);
        rrect(m.x, m.y, m.w, m.h, 28.0, RED);
        rrect(m.x + 20.0, m.y + 20.0, m.w - 40.0, m.h - 40.0, 16.0, rgb(0x7f1c26));
        bulbs(m.x + 10.0, m.y + 10.0, m.w - 20.0, m.h - 20.0, 24.0, t, false);
        self.loud("Bet the Base", W / 2.0, m.y + 104.0, 90.0, rgb(0xffd666), 0.5);

        let live = self.screen == Screen::Home;
        let click = self.click;
        self.click = click && live;
        self.home_menu();
        self.click = click && !live;
        self.draw_sheet();
    }

    fn home_menu(&mut self) {
        let run = self.saved_game().map(|g| g.round);
        let sure = self.sure && run.is_some();
        let full = save::full_screen(self.full);
        let screen = if full == Some(true) { "Full screen: on" } else { "Full screen: off" };
        let mut y = 206.0;
        // The big button carries on with a saved run, or starts the first one.
        let first = match run {
            Some(r) => format!("Continue round {r}"),
            None => "Play".into(),
        };
        let (hit, lift) = self.button(Rect::new(W / 2.0 - 170.0, y, 340.0, 76.0), RED, true);
        self.text(&first, W / 2.0, y + 51.0 + lift, if run.is_some() { 36.0 } else { 46.0 }, CREAM, 0.5);
        if hit {
            match self.saved_game() {
                Some(g) => self.begin(g),
                None => self.new_game(),
            }
            return;
        }
        y += 90.0;
        let gems = format!("Diamond upgrades: {}", self.vault.gems);
        let new = if sure { "Sure? This ends your run" } else { "New game" };
        let rows: Vec<(&str, usize)> = [(new, 0), (&gems, 6), ("How to play", 1), ("Enemies", 2), ("Settings", 3), (screen, 4), ("Quit", 5)]
            .into_iter()
            .filter(|r| match r.1 {
                0 => run.is_some(),
                4 => full.is_some(),
                // A browser tab has its own way out.
                5 => cfg!(not(target_arch = "wasm32")),
                _ => true,
            }).collect();
        let last = rows.len() - 1;
        for (i, (label, what)) in rows.into_iter().enumerate() {
            // Bigger ones in two columns on a phone
            let r = if self.phone {
                Rect::new(W / 2.0 - 316.0 + (i % 2) as f32 * 324.0, y, 308.0, 66.0)
            } else {
                Rect::new(W / 2.0 - 140.0, y, 280.0, 36.0)
            };
            let (hit, lift) = self.button(r, if what == 0 && sure { GOLD } else if what == 6 { rgb(0xbfe9f7) } else { CREAM }, true);
            self.text(label, r.x + r.w / 2.0, y + r.h / 2.0 + 7.0 + lift, if self.phone { 27.0 } else { 22.0 }, INK, 0.5);
            y += if !self.phone { 46.0 } else if i % 2 == 1 || i == last { 80.0 } else { 0.0 };
            if hit {
                match what {
                    0 if sure => return self.new_game(),
                    0 => self.sure = true,
                    1 => self.show(Screen::Help),
                    2 => self.show(Screen::Enemies),
                    4 => self.fill(),
                    6 => self.show(Screen::Vault),
                    5 => std::process::exit(0),
                    _ => self.show(Screen::Settings),
                }
            }
        }
        if self.best > 0 {
            self.loud(&format!("Best round: {}", self.best), W / 2.0, y + 22.0, 26.0, rgb(0xffe28a), 0.5);
        }
        if let Some(on) = save::counting() {
            let line = if on { "Anonymous play stats help improve the game. Tap here to turn them off" } else { "Anonymous play stats are off. Tap here to turn them on" };
            let (high, size) = if self.phone { (56.0, 26.0) } else { (32.0, 19.0) };
            let r = Rect::new(W / 2.0 - 450.0, H - high, 900.0, high);
            self.loud(line, W / 2.0, H - 10.0, size, if self.over(r) { WHITE } else { CREAM }, 0.5);
            if self.click && self.over(r) {
                self.click = false;
                save::switch_counting();
            }
        }
    }

    /// Between rounds: how it went, who comes next, and the way on.
    pub fn draw_break(&mut self) {
        if self.game.phase != Phase::Break {
            return;
        }
        // Out of the way while a tower is being placed or looked at
        if self.placing.is_some() || self.chosen.is_some() {
            return;
        }
        if self.folded {
            for (i, label) in ["Show the round", &format!("Start round {}", self.game.round)].iter().enumerate() {
                let r = Rect::new(W / 2.0 - 186.0 + i as f32 * 190.0, self.fit.t + if self.phone { 112.0 } else { 98.0 }, 182.0, 38.0);
                let (hit, lift) = self.button(r, [CREAM, RED][i], true);
                self.text(label, r.x + 91.0, r.y + 25.0 + lift, 20.0, [INK, CREAM][i], 0.5);
                if hit {
                    self.click = false;
                    if i == 0 { self.folded = false } else { self.start_round() }
                }
            }
            return;
        }
        let b = BREAK;
        rrect(b.x - 5.0, b.y - 5.0, b.w + 10.0, b.h + 14.0, 25.0, INK);
        rrect(b.x, b.y, b.w, b.h, 20.0, rgb(0xa92a2c));
        rrect(b.x + 12.0, b.y + 12.0, b.w - 24.0, b.h - 24.0, 12.0, CREAM);
        let mid = b.x + b.w / 2.0;
        let g = &self.game;
        let (head, line) = match &g.report {
            Some(r) => {
                let head = if r.smashed { "Enemy base smashed!".into() } else { format!("Round {} cleared!", r.round) };
                let extra = match (r.smashed, r.flawless) {
                    (true, true) => " (+50%, base unhurt)",
                    (true, false) => " (+25%)",
                    (false, true) => " (+25%, base unhurt)",
                    _ => "",
                };
                (head, {
                    let s = if r.points == 1 { "" } else { "s" };
                    let gems = match r.gems {
                        0 => String::new(),
                        1 => ", +1 diamond".to_string(),
                        n => format!(", +{n} diamonds"),
                    };
                    format!("+{} tech point{s}{gems}, +{} gold{extra}", r.points, num(r.gold))
                })
            }
            None if g.round == 1 => ("Get ready".into(), "Buy troops, place towers or try your luck first.".to_string()),
            None if g.moved => ("Welcome back".into(), format!("Rounds are shorter now, so yours became round {}.", g.round)),
            None if g.refund != (0.0, 0) => {
                let line = match g.refund {
                    (_, 0) => "Some towers were in the way and were paid back in gold.".to_string(),
                    (_, n) => format!("Towers are upgraded on the map now: {n} tech points came back."),
                };
                ("Welcome back".into(), line)
            }
            None => ("Welcome back".into(), "Everyone waited for you.".to_string()),
        };
        self.text(&head, mid, b.y + 54.0, 38.0, rgb(0xa92a2c), 0.5);
        let fold = Rect::new(b.x + b.w - 98.0, b.y + 20.0, 76.0, if self.phone { 40.0 } else { 26.0 });
        rrect(fold.x, fold.y, fold.w, fold.h, 9.0, if self.over(fold) { GOLD } else { rgb(0xe3b878) });
        self.text("Map", fold.x + 38.0, fold.y + fold.h / 2.0 + 6.0, 17.0, INK, 0.5);
        let folds = self.over(fold) && self.click;
        self.text(&line, mid, b.y + 82.0, 19.0, INK, 0.5);

        // Who comes next, as pictures with counts
        rrect(b.x + 26.0, b.y + 98.0, b.w - 52.0, 112.0, 10.0, rgb(0xf0d6a2));
        let new = ENEMIES.into_iter().find(|k| rounds::unlocks(*k) == g.round && g.round > 1);
        let title = match new {
            Some(Kind::Boss) => format!("Round {}: the Warlord!", g.round),
            Some(k) => format!("Round {}, new enemy: {}", g.round, name(k, 0)),
            None if g.round % 10 == 0 => format!("Round {}: the Warlord is back", g.round),
            None => format!("Next up, round {}", g.round),
        };
        self.text(&title, b.x + 40.0, b.y + 122.0, 20.0, rgb(0x7d3a35), 0.0);
        let faster = (rounds::haste(g.round) - 1.0) * 100.0;
        if g.round > 1 {
            let tough = format!("{:.1}x as tough, {faster:.0}% faster", rounds::power(g.round));
            self.text(&tough, b.x + b.w - 40.0, b.y + 122.0, 16.0, rgb(0x7d3a35), 1.0);
        }
        let kinds: Vec<(Kind, usize)> =
            ENEMIES.into_iter().map(|k| (k, g.wave.iter().filter(|w| **w == k).count())).filter(|k| k.1 > 0).collect();
        let look = rounds::look(g.round);
        let step = (520.0 / kinds.len() as f32).min(150.0);
        // Enemy types by their share of the wave, to tell what answers it best
        let mut share = [0.0f32; 3];
        for (i, (k, n)) in kinds.iter().enumerate() {
            let x = mid + (i as f32 - (kinds.len() as f32 - 1.0) / 2.0) * step;
            let s = 54.0 / tall(*k);
            Fig::new(x - 20.0, b.y + 184.0, -1.0, s).unit(*k, look, team(Side::Enemy), 0.0, 0.0).draw(0.0, false);
            self.text(&format!("x{n}"), x + 14.0, b.y + 184.0, 24.0, INK, 0.0);
            if let Some(c) = rounds::class_of(*k, g.round) {
                badge(c, x + 24.0, b.y + 150.0, 9.5);
                share[c as usize] += base_cost(*k) * *n as f32;
            }
        }
        let lead = CLASSES.into_iter().max_by(|a, b| share[*a as usize].total_cmp(&share[*b as usize]));
        if let Some(best) = lead.map(Class::beaten_by) {
            let kind = KINDS[best as usize];
            let tip = format!("Biggest threat: {}. {} hit them twice as hard.", ["fighters", "shooters", "heavies"][best.beats() as usize], many(name(kind, g.troop_age(kind))));
            let w = self.text(&tip, mid + 11.0, b.y + 204.0, 17.0, rgb(0x1c6b52), 0.5);
            badge(best, mid - w / 2.0 - 2.0, b.y + 198.5, 8.5);
        }

        // A troop that has just joined gets a ribbon across the top.
        if let Some(k) = KINDS.into_iter().find(|k| g.round > 1 && rounds::joins(*k) == g.round) {
            let line = format!("New troop: {}", name(k, g.troop_age(k)));
            rrect(mid - 154.0, b.y - 22.0, 308.0, 38.0, 14.0, INK);
            rrect(mid - 150.0, b.y - 18.0, 300.0, 30.0, 11.0, GOLD);
            self.text(&line, mid, b.y + 5.0, 21.0, INK, 0.5);
        }

        let points = g.points;
        let can = TREE.iter().any(|i| g.can_research(i.tech));
        let r = Rect::new(b.x + 26.0, b.y + 221.0, 246.0, 52.0);
        let glow = if can { mix(CREAM, GOLD, 0.6 + 0.4 * (self.clock * 5.0).sin()) } else { rgb(0xe8cf9c) };
        let (hit, lift) = self.button(r, glow, true);
        let s = if points == 1 { "" } else { "s" };
        self.text("Tech tree (T)", r.x + 123.0, r.y + 24.0 + lift, 22.0, INK, 0.5);
        self.text(&format!("{points} point{s} to spend"), r.x + 123.0, r.y + 43.0 + lift, 16.0, INK, 0.5);
        if hit {
            return self.show(Screen::Tech);
        }
        let r = Rect::new(b.x + 288.0, b.y + 221.0, 270.0, 52.0);
        let (hit, lift) = self.button(r, RED, true);
        self.text(&format!("Start round {}", self.game.round), r.x + 135.0, r.y + 27.0 + lift, 26.0, CREAM, 0.5);
        let pays = format!("pays {} gold and up", num(self.game.round_pay()));
        let line = if self.auto { format!("In {:.0} s, {pays}", (AUTO_WAIT - self.rested).ceil()) } else if self.touch { pays } else { format!("Enter, {pays}") };
        self.text(&line, r.x + 135.0, r.y + 44.0 + lift, 15.0, CREAM, 0.5);
        if hit {
            self.start_round();
        }
        if folds {
            self.folded = true;
        }
        if self.over(b) {
            self.click = false;
        }
    }

    pub fn draw_tech(&mut self) {
        self.shade(0.6);
        let (x, y) = self.sheet(1230.0, 694.0);
        self.text("Tech tree", x + 40.0, y + 62.0, 42.0, rgb(0xa92a2c), 0.0);
        let points = self.game.points;
        self.text(&format!("{points} point{}", if points == 1 { "" } else { "s" }), x + 250.0, y + 60.0, 30.0, INK, 0.0);
        let line = match self.game.progress() {
            Some((have, need)) => format!("{have} of {need} points spent to reach {}", THE_AGE[self.game.age() + 1]),
            None => "You are in the last age".into(),
        };
        self.text(AGE_NAMES[self.game.age()], x + 392.0, y + 48.0, 22.0, rgb(0xa92a2c), 0.0);
        self.text(&line, x + 392.0, y + 68.0, 14.5, rgb(0x7d3a35), 0.0);
        let r = Rect::new(x + 730.0, y + 28.0, 260.0, 42.0);
        let price = self.game.point_price();
        let (hit, lift) = self.button(r, GOLD, self.game.can_buy_point());
        self.text(&format!("1 point for {} gold", num(price)), r.x + 130.0, r.y + 28.0 + lift, 20.0, INK, 0.5);
        if hit && self.game.buy_point() {
            self.audio.play(&self.audio.coin, 0.5);
        }
        let r = Rect::new(x + 1006.0, y + 28.0, 184.0, 42.0);
        let (hit, lift) = self.button(r, RED, true);
        self.text("Back (T)", r.x + 92.0, r.y + 29.0 + lift, 24.0, CREAM, 0.5);
        if hit {
            self.screen = self.behind;
        }

        // One page for each type of troop, and the rest
        let wide = 1168.0 / PAGES.len() as f32;
        for (i, (title, columns)) in PAGES.iter().enumerate() {
            let r = Rect::new(x + 36.0 + i as f32 * wide, y + 82.0, wide - 8.5, 36.0);
            let open = self.tech_page == i;
            let hot = !open && self.over(r);
            rrect(r.x, r.y, r.w, r.h, 10.0, if open { rgb(0xa92a2c) } else if hot { rgb(0xe3b878) } else { rgb(0xf0d6a2) });
            self.text(title, r.x + r.w / 2.0 - 6.0, r.y + 25.0, 20.0, if open { CREAM } else { INK }, 0.5);
            // A coin on every page where something can be bought now
            if columns.iter().flat_map(|c| c.1).any(|t| self.game.can_research(*t)) {
                coin(r.x + r.w - 16.0, r.y + 18.0, 8.0);
            }
            if hot && self.click {
                self.tech_page = i;
                self.click = false;
            }
        }
        let columns = PAGES[self.tech_page].1;
        let pitch = (1162.0 / columns.len() as f32).min(300.0);
        let left = W / 2.0 - pitch * columns.len() as f32 / 2.0;
        for (c, (title, techs)) in columns.iter().enumerate() {
            let cx = left + c as f32 * pitch;
            // Pages about one type have a picture and numbers of each troop on top.
            let mut top = y + 156.0;
            let squad = self.tech_page < 3;
            if squad {
                let about = Rect::new(cx + 5.0, y + 132.0, pitch - 10.0, 232.0);
                match TREE[techs[0] as usize].form {
                    Some(k) => self.troop_sheet(k, about),
                    _ => self.class_sheet(CLASSES[self.tech_page], title, about),
                }
                top = y + 380.0;
            } else {
                self.text(title, cx + pitch / 2.0, y + 145.0, 22.0, rgb(0x7d3a35), 0.5);
            }
            for (n, t) in techs.iter().enumerate() {
                let r = Rect::new(cx + 5.0, top + n as f32 * 128.0, pitch - 10.0, 114.0);
                self.tech_card(*t, r);
            }
        }
    }

    fn troop_sheet(&self, k: Kind, r: Rect) {
        let g = &self.game;
        let (age, mid) = (g.troop_age(k), r.x + r.w / 2.0);
        rrect(r.x, r.y, r.w, r.h, 12.0, rgb(0xf0d6a2));
        self.text(name(k, age), mid, r.y + 30.0, 24.0, rgb(0xa92a2c), 0.5);
        draw_ellipse(mid, r.y + 143.0, 48.0, 8.0, 0.0, fade(INK, 0.2));
        let fig = Fig::new(mid - 6.0, r.y + 144.0, 1.0, 96.0 / tall(k) * if k == Kind::Ram { 0.85 } else { 1.0 });
        fig.unit(k, age, team(Side::Player), 0.0, 0.0).draw(0.0, false);
        let [a, b] = halves(about(k));
        self.text(a, mid, r.y + 172.0, 16.0, INK, 0.5);
        self.text(b, mid, r.y + 190.0, 16.0, INK, 0.5);
        let (hp, dmg) = g.strength(k);
        let line = if g.joined(k) {
            format!("Health {}, damage {}", num(hp.round()), num(dmg.round()))
        } else {
            format!("Joins in round {}", rounds::joins(k))
        };
        self.text(&line, mid, r.y + 217.0, 17.0, rgb(0x1c6b52), 0.5);
    }
    fn class_sheet(&self, c: Class, title: &str, r: Rect) {
        let mid = r.x + r.w / 2.0;
        rrect(r.x, r.y, r.w, r.h, 12.0, rgb(0xf0d6a2));
        self.text(title, mid, r.y + 30.0, 24.0, rgb(0xa92a2c), 0.5);
        badge(c, mid, r.y + 88.0, 34.0);
        let plural = |c: Class| ["fighters", "shooters", "heavies"][c as usize];
        for (i, (c, line)) in
            [(c.beats(), format!("Twice as hard on {}", plural(c.beats()))), (c.beaten_by(), format!("Half as hard on {}", plural(c.beaten_by())))]
                .into_iter()
                .enumerate()
        {
            let y = r.y + 160.0 + i as f32 * 30.0;
            let w = self.text(&line, mid + 12.0, y, 18.0, INK, 0.5);
            badge(c, mid - w / 2.0 - 2.0, y - 6.0, 9.0);
        }
    }

    fn tech_card(&mut self, t: Tech, r: Rect) {
        let info = &TREE[t as usize];
        let level = self.game.techs.level(t);
        let early = self.game.techs.too_early(t);
        let missing = self.game.techs.missing(t);
        let shut = missing.is_some() || early.is_some();
        let (can, maxed) = (self.game.can_research(t), self.game.techs.maxed(t));
        let paper = match () {
            _ if maxed => rgb(0x8fcf9c),
            _ if shut => rgb(0xb9a48e),
            _ if can => mix(rgb(0xfff6df), GOLD, 0.25 + 0.2 * (self.clock * 4.0).sin()),
            _ => rgb(0xf3e2bd),
        };
        let hot = can && self.over(r);
        rrect(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 9.0, 13.0, INK);
        rrect(r.x, r.y + 4.0, r.w, r.h, 10.0, mix(paper, INK, 0.4));
        rrect(r.x, r.y, r.w, r.h, 10.0, if hot { mix(paper, WHITE, 0.4) } else { paper });
        let ink = if shut { rgb(0x5f463e) } else { INK };
        self.text(self.game.techs.name(t), r.x + 12.0, r.y + 28.0, 21.0, ink, 0.0);
        let right = r.x + r.w - 12.0;
        if let Some(k) = info.form {
            // The next form, drawn beside its price
            let age = (level as usize + 1).min(AGES - 1);
            let fig = Fig::new(right - 34.0, r.y + 104.0, 1.0, 72.0 / tall(k));
            fig.unit(k, age, team(Side::Player), 0.0, 0.0).draw(0.0, shut);
        } else if level > 0 && info.max != 1 {
            self.text(&format!("Level {level}"), right, r.y + 102.0, 17.0, rgb(0x1c6b52), 1.0);
        } else if info.max == 0 && missing.is_none() {
            self.text("no limit", right, r.y + 102.0, 15.0, ink, 1.0);
        }
        for (i, line) in info.gives.split(", ").enumerate() {
            self.text(line, r.x + 12.0, r.y + 51.0 + i as f32 * 19.0, 15.5, ink, 0.0);
        }
        let foot = match missing {
            Some(m) => format!("Needs {}", self.game.techs.name(m)),
            None if maxed => "Finished".into(),
            None if early.is_some() => format!("In {}", THE_AGE[early.unwrap_or(0)]),
            None => {
                let n = self.game.techs.cost(t);
                let of = if info.max > 1 && info.form.is_none() { format!(" ({level} of {})", info.max) } else { String::new() };
                format!("{n} point{}{of}", if n == 1 { "" } else { "s" })
            }
        };
        self.text(&foot, r.x + 12.0, r.y + 102.0, 18.0, if can { rgb(0xa3261e) } else { ink }, 0.0);
        if hot && self.click {
            self.game.research(t);
            self.click = false;
        }
    }

    /// A new age: the new castle, and what comes with it.
    pub fn draw_age(&mut self) {
        self.shade(0.6);
        let (x, y) = self.sheet(900.0, 560.0);
        let age = self.game.age();
        let (colour, _, casino) = CASINOS[age];
        // Whoever comes with this age. The first ages have none, or more than one.
        let new: Vec<Hero> = HEROES.into_iter().filter(|h| h.age() == age.max(1)).collect();
        self.text(&format!("Welcome to {}!", THE_AGE[age]), W / 2.0, y + 84.0, 48.0, rgb(0xa92a2c), 0.5);
        // The castle in its own window
        let r = Rect::new(x + 46.0, y + 116.0, 372.0, 320.0);
        rrect(r.x - 4.0, r.y - 4.0, r.w + 8.0, r.h + 8.0, 10.0, INK);
        draw_rectangle(r.x, r.y, r.w, r.h, rgb([0xf4c98a, 0xf2dba2, 0xbfe3ee, 0xf3d9b0, 0xc4d3d8, 0x2b2750][age]));
        draw_rectangle(r.x, r.y + 250.0, r.w, 70.0, rgb([0xe2a356, 0xd2b268, 0x86b552, 0xa9ae58, 0x7fa38c, 0x8579a8][age]));
        self.fit.clip(Some(r));
        base(Side::Player, age, r.x + 262.0, r.y + 262.0, 1.15, 0.0, self.clock);
        let us = team(Side::Player);
        Fig::new(r.x + 318.0, r.y + 296.0, 1.0, 1.25).unit(Kind::Melee, age, us, 0.0, 0.0).draw(0.0, false);
        Fig::new(r.x + 82.0, r.y + 302.0, 1.0, 1.35).hero(new[new.len() - 1], us, 0.0).draw(0.0, false);
        self.fit.clip(None);
        let sign = Rect::new(r.x + 120.0, r.y + 122.0, 134.0, 38.0);
        rrect(sign.x - 4.0, sign.y - 4.0, sign.w + 8.0, sign.h + 8.0, 10.0, INK);
        rrect(sign.x, sign.y, sign.w, sign.h, 7.0, mix(rgb(colour), WHITE, 0.08));
        bulbs(sign.x + 5.0, sign.y + 5.0, sign.w - 10.0, sign.h - 10.0, 14.0, self.clock, true);
        self.text("Casino", sign.x + sign.w / 2.0, sign.y + 27.0, 23.0, CREAM, 0.5);

        let rows = [
            ("A new castle".to_string(), format!("+{} health for your base", num(BASE_HP * 0.2))),
            (casino.to_string(), format!("The jackpot now pays {} times the bet", num(slots::jackpot(age)))),
            ("A richer land".to_string(), "10% more gold after each round".to_string()),
            ("New forms".to_string(), "Troops learn them, towers buy them".to_string()),
            (
                if new.len() == 1 { "A new hero".to_string() } else { format!("{} new heroes", new.len()) },
                new.iter().map(|h| h.about().name).collect::<Vec<_>>().join(", "),
            ),
        ];
        for (i, (head, line)) in rows.iter().enumerate() {
            let ly = y + 136.0 + i as f32 * 67.0;
            coin(x + 460.0, ly - 1.0, 13.0);
            self.text(head, x + 488.0, ly + 6.0, 27.0, rgb(0xa92a2c), 0.0);
            self.text(line, x + 488.0, ly + 32.0, 19.0, INK, 0.0);
        }
        for (i, label) in ["To the tech tree", "Carry on"].iter().enumerate() {
            let r = Rect::new(W / 2.0 - 252.0 + i as f32 * 262.0, y + 466.0, 242.0, 54.0);
            let (hit, lift) = self.button(r, [CREAM, RED][i], true);
            self.text(label, r.x + 121.0, r.y + 36.0 + lift, 27.0, [INK, CREAM][i], 0.5);
            if hit {
                self.click = false;
                self.behind = Screen::Play;
                self.screen = [Screen::Tech, Screen::Play][i];
            }
        }
    }

    pub fn draw_help(&mut self) {
        self.shade(0.55);
        let (x, y) = self.sheet(900.0, 650.0);
        self.text("How to play", W / 2.0, y + 74.0, 46.0, rgb(0xa92a2c), 0.5);
        let rows = [
            ("Beat round after round", "When the wave is beaten, your troops storm the enemy base. Take it for more gold, or pull back."),
            ("Buy troops, place towers", if self.touch { "Towers fit anywhere beside the path. Tap one to upgrade it. Beware of wreckers on their half." } else { "Towers fit anywhere beside the path. Click one to upgrade it. Beware of wreckers on their half." }),
            ("Bring a hero", if self.touch { "From the Bronze Age on, one at a time. Hold a finger on any card to read more about it." } else { "From the Bronze Age on, one at a time. Point at a hero's card to see the bonus and the power." }),
            ("Match the types", "Fighters beat shooters, shooters beat heavies, heavies beat fighters. Twice the damage!"),
            ("Gamble your gold", "Slots win troops or gold, but skulls help the enemy. The other games win gold."),
            ("Reach the next age", "Points spent in the tech tree lead to six ages. Each has a new castle, casino and troops."),
            ("Collect diamonds", "Every tenth round brings a Warlord. Beat it for a diamond: its upgrades last for all your runs."),
            ("Keep your base standing", "The run ends when your base has no health left. It heals a little after each round."),
        ];
        for (i, (head, line)) in rows.iter().enumerate() {
            let ly = y + 108.0 + i as f32 * 61.0;
            let (sx, foot) = (x + 76.0, ly + 38.0);
            let us = team(Side::Player);
            match i {
                0 => Fig::new(sx, foot, -1.0, 0.95).unit(Kind::Brute, 0, team(Side::Enemy), 0.0, 0.0).draw(0.0, false),
                1 => Fig::new(sx, foot, 1.0, 0.95).tower(TowerKind::Spear, 0, us, 0.0).draw(0.0, false),
                2 => Fig::new(sx, foot, 1.0, 0.85).hero(Hero::Otzi, us, 0.0).draw(0.0, false),
                3 => {
                    for (k, c) in CLASSES.into_iter().enumerate() {
                        let a = k as f32 * std::f32::consts::TAU / 3.0 - std::f32::consts::FRAC_PI_2;
                        badge(c, sx + a.cos() * 19.0, ly + 10.0 + a.sin() * 19.0, 13.0);
                    }
                }
                4 => symbol(Sym::Coin, sx, ly + 8.0, 0.8, 0),
                5 => Fig::new(sx, foot, 1.0, 0.85).unit(Kind::Melee, 2, us, 0.0, 0.0).draw(0.0, false),
                6 => gem(sx, ly + 8.0, 21.0),
                _ => {
                    // The wall goes on for a long way, so only its end is shown.
                    self.fit.clip(Some(Rect::new(sx - 40.0, ly - 40.0, 84.0, 84.0)));
                    base(Side::Player, 0, sx + 34.0, foot, 0.36, 0.0, self.clock);
                    self.fit.clip(None);
                }
            }
            self.text(head, x + 134.0, ly, 26.0, rgb(0xa92a2c), 0.0);
            self.text(line, x + 134.0, ly + 25.0, 17.5, INK, 0.0);
        }
        self.back_button(y);
    }

    /// Permanent upgrades, bought with the diamonds that Warlords leave.
    pub fn draw_vault(&mut self) {
        self.shade(0.55);
        let (x, y) = self.sheet(1040.0, 650.0);
        self.text("Diamond upgrades", x + 42.0, y + 72.0, 40.0, rgb(0xa92a2c), 0.0);
        self.text("Every Warlord you beat leaves a diamond. These upgrades stay for all your runs.", x + 42.0, y + 98.0, 17.0, INK, 0.0);
        let n = format!("{}", self.vault.gems);
        let end = x + if self.phone { 920.0 } else { 996.0 };
        let w = self.text(&n, end, y + 78.0, 42.0, INK, 1.0);
        gem(end - w - 32.0, y + 64.0, 20.0);
        for (i, info) in PERKS.iter().enumerate() {
            let r = Rect::new(x + 36.0 + (i % 4) as f32 * 244.0, y + 118.0 + (i / 4) as f32 * 222.0, 236.0, 206.0);
            let (level, cost) = (self.vault.perks.level(info.perk), self.vault.cost(info.perk));
            let can = self.vault.can_buy(info.perk);
            let paper = if cost.is_none() { rgb(0x8fcf9c) } else if can { rgb(0xd5f1fa) } else { rgb(0xf0d6a2) };
            let hot = can && self.over(r);
            rrect(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 9.0, 14.0, INK);
            rrect(r.x, r.y, r.w, r.h, 11.0, if hot { mix(paper, WHITE, 0.5) } else { paper });
            let mid = r.x + r.w / 2.0;
            self.text(info.name, mid, r.y + 34.0, 24.0, rgb(0xa92a2c), 0.5);
            for (n, part) in halves(info.gives).iter().enumerate() {
                self.text(part, mid, r.y + 66.0 + n as f32 * 21.0, 17.0, INK, 0.5);
            }
            let of = if info.max > 0 { format!("Level {level} of {}", info.max) } else { format!("Level {level}") };
            self.text(&of, mid, r.y + 122.0, 17.0, rgb(0x1c6b52), 0.5);
            match cost {
                Some(c) => {
                    let b = Rect::new(mid - 62.0, r.y + 142.0, 124.0, 44.0);
                    rrect(b.x, b.y, b.w, b.h, 11.0, if can { rgb(0x2f7fa8) } else { rgb(0xb9a48e) });
                    gem(mid - 20.0, b.y + 22.0, 12.0);
                    self.text(&format!("{c}"), mid + 14.0, b.y + 31.0, 26.0, CREAM, 0.5);
                }
                None => {
                    self.text("Finished", mid, r.y + 172.0, 22.0, INK, 0.5);
                }
            }
            if hot && self.click {
                self.click = false;
                self.vault.buy(info.perk);
                save::put(save::Slot::Vault, &self.vault.save());
                self.game.set_perks(&self.vault.perks);
                self.health[0] = self.game.bases[0].hp;
                self.audio.play(&self.audio.win, 0.5);
            }
        }
        self.back_button(y);
    }

    pub fn draw_enemies(&mut self) {
        self.shade(0.55);
        let (x, y) = self.sheet(1040.0, 650.0);
        self.text("Enemies", W / 2.0, y + 74.0, 46.0, rgb(0xa92a2c), 0.5);
        for (i, k) in ENEMIES.into_iter().enumerate() {
            let r = Rect::new(x + 34.0 + (i % 5) as f32 * 196.0, y + 96.0 + (i / 5) as f32 * 236.0, 188.0, 226.0);
            let met = self.best.max(1) >= rounds::unlocks(k);
            rrect(r.x, r.y, r.w, r.h, 12.0, if met { rgb(0xf0d6a2) } else { rgb(0xcdb48a) });
            let s = 96.0 / tall(k);
            let fig = Fig::new(r.x + r.w / 2.0, r.y + 118.0, -1.0, s).unit(k, 0, team(Side::Enemy), 0.0, 0.0);
            if met { fig.draw(0.0, false) } else { fig.shadow() }
            self.text(if met { name(k, 0) } else { "Not met yet" }, r.x + r.w / 2.0, r.y + 150.0, 24.0, rgb(0xa92a2c), 0.5);
            let line = if met { about(k) } else { "Reach its round to find out." };
            let [a, b] = halves(line);
            self.text(a, r.x + r.w / 2.0, r.y + 173.0, 14.0, INK, 0.5);
            self.text(b, r.x + r.w / 2.0, r.y + 190.0, 14.0, INK, 0.5);
            let from = format!("Round {}", rounds::unlocks(k));
            match class(k).filter(|_| met) {
                Some(c) => {
                    badge(c, r.x + 24.0, r.y + 24.0, 13.0);
                    self.text(&from, r.x + 14.0, r.y + 215.0, 16.0, rgb(0x7d3a35), 0.0);
                    self.text("Weak to", r.x + r.w - 32.0, r.y + 215.0, 16.0, rgb(0x7d3a35), 1.0);
                    badge(c.beaten_by(), r.x + r.w - 20.0, r.y + 210.0, 8.5);
                }
                None => {
                    self.text(&from, r.x + r.w / 2.0, r.y + 215.0, 16.0, rgb(0x7d3a35), 0.5);
                }
            }
        }
        self.back_button(y);
    }

    pub fn draw_settings(&mut self) {
        self.shade(0.55);
        let (x, y) = self.sheet(800.0, 650.0);
        self.text("Settings", W / 2.0, y + 74.0, 46.0, rgb(0xa92a2c), 0.5);
        let full = save::full_screen(self.full);
        // Name, explanation, the two choices, and which one is on
        let rows = [
            ("Fighting sounds", "Hits, shots, coins from kills and new rounds", ["Off", "On"], self.audio.battle),
            ("Gambling sounds", "Reels, cards, the ball, wins and losses", ["Off", "On"], self.audio.casino),
            ("Casino", if self.popup { "A big room of its own. The battle stops until you leave" } else { "Stays beside the battle, which slows during a bet" }, ["Beside", "Pop-up"], self.popup),
            ("Next round", if self.auto { "Starts by itself after a few seconds" } else { "Waits until you start it" }, ["I start", "Auto"], self.auto),
            ("Full screen", if self.touch { "Hides the bars of the browser" } else { "F11 does the same" }, ["Off", "On"], full == Some(true)),
        ];
        for (i, (name, about, choices, on)) in rows.into_iter().enumerate() {
            // On a phone the casino is always a room of its own.
            if (i == 4 && full.is_none()) || (i == 2 && self.phone) {
                continue;
            }
            let ly = y + 108.0 + (if self.phone && i > 2 { i - 1 } else { i }) as f32 * 90.0;
            rrect(x + 40.0, ly, 720.0, 78.0, 13.0, rgb(0xf0d6a2));
            self.text(name, x + 62.0, ly + 33.0, 26.0, rgb(0xa92a2c), 0.0);
            self.text(about, x + 62.0, ly + 59.0, 17.0, INK, 0.0);
            for (n, label) in choices.iter().enumerate() {
                let r = Rect::new(x + 520.0 + n as f32 * 112.0, ly + 17.0, 108.0, 42.0);
                let mine = on == (n == 1);
                let hot = !mine && self.over(r);
                rrect(r.x - 2.5, r.y - 2.5, r.w + 5.0, r.h + 5.0, 12.0, INK);
                rrect(r.x, r.y, r.w, r.h, 10.0, if mine { rgb(0x2f8f6b) } else if hot { WHITE } else { CREAM });
                self.text(label, r.x + r.w / 2.0, r.y + 28.0, 20.0, if mine { CREAM } else { INK }, 0.5);
                if hot && self.click {
                    self.click = false;
                    match i {
                        0 => self.audio.battle = !on,
                        1 => self.audio.casino = !on,
                        2 => self.popup = !on,
                        3 => self.switch_auto(),
                        _ => self.fill(),
                    }
                    self.keep_settings();
                }
            }
        }
        self.back_button(y);
    }

    pub fn draw_paused(&mut self) {
        self.shade(0.5);
        let (_, y) = self.sheet(480.0, 470.0);
        self.text("Paused", W / 2.0, y + 82.0, 54.0, rgb(0xa92a2c), 0.5);
        for (i, label) in ["Keep playing", "How to play", "Settings", "Home page"].iter().enumerate() {
            let r = Rect::new(W / 2.0 - 150.0, y + 108.0 + i as f32 * 72.0, 300.0, 54.0);
            let (hit, lift) = self.button(r, [RED, CREAM, CREAM, BRASS][i], true);
            self.text(label, W / 2.0, r.y + 36.0 + lift, 28.0, if i == 0 { CREAM } else { INK }, 0.5);
            if hit {
                self.click = false;
                match i {
                    0 => self.screen = Screen::Play,
                    1 => self.show(Screen::Help),
                    2 => self.show(Screen::Settings),
                    _ => self.go_home(),
                }
            }
        }
        let note = if self.game.phase == Phase::Break { "Your run is saved." } else { "Going home restarts this round next time." };
        self.text(note, W / 2.0, y + 424.0, 18.0, rgb(0x7d3a35), 0.5);
    }

    fn go_home(&mut self) {
        if self.game.phase == Phase::Break {
            self.keep();
        }
        self.sparks.clear();
        self.floaters.clear();
        self.sure = false;
        self.screen = Screen::Home;
    }

    pub fn draw_end(&mut self) {
        if self.over < 0.9 {
            return;
        }
        self.shade(0.5);
        let (x, y) = self.sheet(660.0, 480.0);
        let round = self.game.round;
        self.text("Your base fell", W / 2.0, y + 82.0, 52.0, rgb(0xa92a2c), 0.5);
        let line = if self.record { format!("You reached round {round}. New record!") } else { format!("You reached round {round}. Your best is {}.", self.best) };
        self.text(&line, W / 2.0, y + 122.0, 27.0, INK, 0.5);
        let t = &self.game.tally;
        let rows = [
            ("Enemies beaten", format!("{}", t.kills)),
            ("Gold bet", format!("{} in {} bets", num(t.wagered.round()), t.bets)),
            ("Casino paid you", format!("{} gold, {} troops", num(t.gold_won.round()), t.units_won)),
            ("Diamonds to spend", format!("{}", self.vault.gems)),
        ];
        for (i, (a, b)) in rows.iter().enumerate() {
            let ly = y + 178.0 + i as f32 * 42.0;
            self.text(a, x + 60.0, ly, 26.0, rgb(0x7d3a35), 0.0);
            self.text(b, x + 600.0, ly, 26.0, INK, 1.0);
        }
        for (i, label) in ["Play again", "Diamonds", "Home page"].iter().enumerate() {
            let r = Rect::new(W / 2.0 - 294.0 + i as f32 * 200.0, y + 362.0, 188.0, 62.0);
            let (hit, lift) = self.button(r, [RED, rgb(0xbfe9f7), BRASS][i], true);
            self.text(label, r.x + 94.0, r.y + 40.0 + lift, 27.0, if i == 0 { CREAM } else { INK }, 0.5);
            if hit {
                self.click = false;
                match i {
                    0 => self.new_game(),
                    1 => self.show(Screen::Vault),
                    _ => self.go_home(),
                }
                return;
            }
        }
    }
}
