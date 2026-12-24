use super::*;
use cards::{Pick, Spot};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

fn run(g: &mut Game, secs: f32) {
    for _ in 0..(secs / STEP) as usize {
        g.step();
    }
}

#[test]
fn a_spin_pays_once_and_only_after_the_reels_stop() {
    let mut g = Game::new(3);
    g.gold = 1000.0;
    assert!(g.start_spin());
    assert!(!g.start_spin(), "no second spin while one is running");
    let mut paid = 0;
    for i in 0..300 {
        g.step();
        for e in g.events.drain(..) {
            if let Event::Won { .. } = e {
                paid += 1;
                assert!(i as f32 * STEP > 2.6);
            }
        }
    }
    assert_eq!(paid, 1);
}

#[test]
fn only_one_bet_at_a_time_and_the_battle_slows() {
    let mut g = Game::new(3);
    g.gold = 1000.0;
    g.start_round();
    assert!(g.start_hand(Rules::Baccarat(Pick::Banker)));
    assert!(!g.start_spin() && !g.start_hand(Rules::Blackjack));
    run(&mut g, 1.5);
    assert!(g.betting() && g.pace < 0.5, "{}", g.pace);
    run(&mut g, 9.0);
    assert!(!g.betting() && g.pace > 0.7, "{}", g.pace);
    assert!(g.start_spin());
}

#[test]
fn doubling_needs_the_gold_and_takes_it() {
    for seed in 1..40 {
        let mut g = Game::new(seed);
        g.gold = 45.0;
        g.start_hand(Rules::Blackjack);
        for _ in 0..240 {
            if g.can_double() {
                assert!(g.double());
                assert_eq!((g.gold, g.tally.wagered), (5.0, 40.0));
                return;
            }
            g.step();
        }
    }
    panic!("no hand could be doubled");
}

#[test]
fn any_bet_from_one_gold_to_all_of_it() {
    let mut g = Game::new(5);
    g.gold = 137.6;
    for (want, stake) in [(1.0, 1.0), (0.0, 1.0), (99.0, 99.0), (5000.0, 137.0)] {
        g.bet = want;
        assert_eq!(g.stake(), stake);
    }
    g.bet = 10.0;
    g.all_in = true;
    assert!(g.start_hand(Rules::Baccarat(Pick::Tie)));
    assert!((g.gold - 0.6).abs() < 0.001 && g.tally.wagered == 137.0);
    assert!(!g.all_in, "all in must not repeat by itself");
    let mut broke = Game::new(5);
    broke.gold = 0.9;
    assert!(!broke.can_bet() && !broke.start_spin());
}

#[test]
fn the_battle_waits_between_rounds_but_the_casino_does_not() {
    let mut g = Game::new(9);
    g.gold = 500.0;
    assert!(g.buy(Kind::Melee) && g.queue.len() == 1);
    g.start_hand(Rules::Roulette(Spot::Red));
    run(&mut g, 6.0);
    assert!(!g.betting() && g.phase == Phase::Break);
    assert_eq!((g.units.len(), g.time), (0, 0.0));
    assert!(g.start_round() && !g.start_round());
    run(&mut g, 3.0);
    assert!(g.count(Side::Player) == 1 && g.count(Side::Enemy) >= 1);
}

#[test]
fn the_casino_can_run_while_the_battle_stands_still() {
    let mut g = Game::new(9);
    g.gold = 500.0;
    g.start_round();
    run(&mut g, 2.0);
    let (time, x) = (g.time, g.units[0].x);
    assert!(g.start_hand(Rules::Roulette(Spot::Red)));
    for _ in 0..600 {
        g.casino_step();
    }
    assert!(!g.betting() && g.time == time && g.units[0].x == x);
    g.step();
    assert!(g.time > time);
}

#[test]
fn both_ways_to_win_a_round() {
    let mut g = Game::new(4);
    g.start_round();
    run(&mut g, 2.0);
    g.bases[1].hp = 0.0;
    g.step();
    let r = g.report.unwrap();
    assert!(r.smashed && r.flawless && g.round == 2 && g.phase == Phase::Break);
    assert_eq!((g.points, r.gems), (1 + rounds::points(1), 0));
    // Pay comes in one lump, with a quarter more each for smashing the base and for a base without a scratch.
    assert!(r.gold >= 1.5 * Game::new(4).round_pay() && g.gold == START_GOLD + r.gold);

    let mut g = Game::new(4);
    g.start_round();
    g.spawn(Side::Player, Kind::Heavy, true);
    g.wave.clear();
    run(&mut g, 0.1);
    // The wave is beaten, so whoever is left storms the base, until they are called home.
    assert!(g.phase == Phase::Battle && g.siege.is_some());
    assert!(g.pull_back() && !g.pull_back() && !g.report.unwrap().smashed);
    assert_eq!(g.bases[0].bench, [(Kind::Heavy, true)], "survivors come home");
    // Left alone they take it. The castle shoots back, harder and with more weapons in later rounds.
    g.start_round();
    g.wave.clear();
    run(&mut g, 40.0);
    assert!(g.report.unwrap().smashed && g.round == 3);
    let guns = |r: u32| {
        g.round = r;
        (0..3).filter_map(|i| g.enemy_gun(i)).map(|s| s.dmg).collect::<Vec<_>>()
    };
    let rounds: Vec<Vec<f32>> = [1, 2, 12, 25].into_iter().map(guns).collect();
    assert_eq!(rounds.iter().map(Vec::len).collect::<Vec<_>>(), [1, 1, 2, 3]);
    assert!(rounds.windows(2).all(|w| w[1][0] > w[0][0]));
    // With nobody left to storm it, the round just ends.
    g.start_round();
    g.wave.clear();
    g.bases[0].bench.clear();
    run(&mut g, 0.1);
    assert!(g.phase == Phase::Break && !g.report.unwrap().smashed);
}

#[test]
fn wreckers_take_apart_towers_on_their_side_only() {
    for (at, falls) in [((900.0, 220.0), true), ((345.0, 230.0), false)] {
        let mut g = Game::new(4);
        g.gold = 1000.0;
        assert!(g.build(TowerKind::Mint, at) && !g.build(TowerKind::Mint, at));
        let gold = g.gold;
        g.start_round();
        g.wave.clear();
        g.spawn(Side::Enemy, Kind::Wrecker, false);
        run(&mut g, 60.0);
        assert_eq!(g.towers.is_empty(), falls, "{at:?}");
        if falls {
            assert_eq!(g.gold, gold + 200.0 * SCRAP);
        }
    }
}

#[test]
fn three_towers_only_help() {
    let mut g = Game::new(4);
    g.gold = 9999.0;
    for (kind, x) in [(TowerKind::Mint, 200.0), (TowerKind::Forge, 345.0), (TowerKind::Drum, 500.0)] {
        assert!(g.build(kind, (x, 230.0)));
    }
    assert!(g.build(TowerKind::Spear, (345.0, 270.0)));
    let near = g.helper(TowerKind::Forge, (345.0, 270.0)).unwrap();
    assert!(near.boost == 0.2 && near.dmg == 0.0 && g.helper(TowerKind::Forge, (900.0, 270.0)).is_none());
    // A mint adds a lump to the pay after the round, and every upgrade adds a tenth.
    let pays = g.mint_pay(0);
    assert!(pays > 5.0 && g.mint_pay(1) == 0.0);
    g.start_round();
    g.bases[1].hp = 0.0;
    g.step();
    assert!(g.events.iter().any(|e| matches!(e, Event::Paid { gold, .. } if *gold == pays)));
    let before = g.towers[0].stats().boost;
    assert!(g.upgrade(0, Track::Power) && (g.towers[0].stats().boost / before - 1.1).abs() < 0.001);
    let back = Game::load(&g.save(), 1).unwrap();
    assert_eq!(back.towers.iter().map(|t| t.kind).collect::<Vec<_>>(), g.towers.iter().map(|t| t.kind).collect::<Vec<_>>());
}

#[test]
fn only_some_things_reach_balloons_and_shields_stop_arrows() {
    let duel = |tower: TowerKind, foe: Kind| {
        let mut g = Game::new(4);
        g.techs.0[Tech::Storm as usize] = 1;
        g.gold = 9999.0;
        g.build(tower, (210.0, 230.0));
        g.start_round();
        g.wave.clear();
        g.spawn(Side::Enemy, foe, false);
        let near = |i: &usize| map::dist(map::PATH[*i], (210.0, 230.0));
        g.units[0].x = 4.0 * (0..map::PATH.len()).min_by(|a, b| near(a).total_cmp(&near(b))).unwrap() as f32;
        g.units[0].speed = 0.0;
        let hp = g.units[0].hp;
        run(&mut g, 2.5);
        g.units.first().map_or(hp, |u| hp - u.hp)
    };
    assert_eq!(duel(TowerKind::Boulder, Kind::Balloon), 0.0);
    assert_eq!(duel(TowerKind::Tar, Kind::Balloon), 0.0);
    assert!(duel(TowerKind::Storm, Kind::Balloon) > 0.0);
    let (open, shield) = (duel(TowerKind::Spear, Kind::Heavy), duel(TowerKind::Spear, Kind::Brute));
    assert!(open > 0.0 && (shield * 2.0 - open).abs() < 0.01, "{open} {shield}");
}

#[test]
fn techs_need_points_and_order() {
    let mut g = Game::new(1);
    assert!(!g.research(Tech::HeavyHide), "needs heavy blows first");
    assert!(g.research(Tech::Walls) && g.bases[0].hp == BASE_HP * 1.25);
    assert!(!g.research(Tech::HeavyHit), "no points left");
    g.points = 100;
    // Nine points lead to the Bronze Age: a stronger castle, and the first new form of everything.
    assert!(!g.research(Tech::HeavyUp) && g.age() == 0);
    g.events.clear();
    assert!(g.research(Tech::Walls) && g.research(Tech::Walls) && g.age() == 0 && g.research(Tech::Walls) && g.age() == 1);
    assert!(g.events.iter().any(|e| matches!(e, Event::NewAge(1))));
    assert_eq!(g.bases[0].max_hp, BASE_HP * 2.2);
    // Each troop climbs by itself.
    assert!(!g.research(Tech::Quake) && g.research(Tech::HeavyUp) && !g.research(Tech::HeavyUp) && g.research(Tech::Quake));
    while g.age() < 2 {
        g.research(Tech::Walls);
    }
    assert!(g.research(Tech::HeavyUp));
    assert_eq!(KINDS.map(|k| g.troop_age(k)), [0, 0, 2, 0, 0, 0, 0, 0, 0]);
    assert_eq!((g.price(Kind::Melee), g.price(Kind::Heavy), g.techs.level(Tech::Storm)), (15.0, 320.0, 0));
    g.gold = 400.0;
    assert!(g.buy_point() && g.gold == 250.0 && g.point_price() == 180.0 && g.buy_point() && !g.buy_point());
}

#[test]
fn saved_games_come_back_the_same() {
    let mut g = Game::new(77);
    g.gold = 5000.5;
    g.points = 50;
    for t in [Tech::Walls, Tech::FighterHit, Tech::FighterHit, Tech::Walls, Tech::HeavyUp] {
        g.research(t);
    }
    g.build(TowerKind::Spear, (210.0, 230.0));
    assert!(g.upgrade(0, Track::Power) && g.upgrade(0, Track::Skill));
    g.buy(Kind::Heavy);
    g.round = 12;
    g.scout();
    let back = Game::load(&g.save(), 1).expect("loads");
    assert_eq!(back.save(), g.save());
    assert_eq!((back.wave, back.techs, back.towers.len()), (g.wave.clone(), g.techs.clone(), g.towers.len()));
    // A tower where nobody may build is paid back.
    let stray = Game::load(&g.save().replace(":210:230:", ":640:60:"), 1).unwrap();
    assert!(stray.refund.0 > 0.0 && stray.towers.is_empty() && stray.gold == g.gold + stray.refund.0);
    // Before version 4 towers had techs instead of upgrades of their own.
    let techs = format!("techs {}", g.techs.save());
    let old = g.save().replace("save 5", "save 3").replace(&techs, &format!("techs {}", ["1"; 56].join(",")));
    let old = Game::load(&old.replace(":0:210:", ":3:210:").replace(":1:1:0", ""), 1).unwrap();
    assert_eq!((old.towers[0].ups, old.refund), ([3, 0, 0, 0], (0.0, 23)));
    // Rounds were longer then, and ages took fewer points. What is missing for the age comes as a gift.
    assert_eq!((old.round, old.moved), (60, true));
    assert_eq!(old.points, g.points + 23 + AGE_POINTS[5] - old.techs.spent().min(AGE_POINTS[5]));
    // An empty tower list and a running bet both survive.
    let mut fresh = Game::new(2);
    fresh.start_spin();
    assert_eq!(Game::load(&fresh.save(), 1).unwrap().gold, START_GOLD);
    for bad in ["", "save 5", "save 6\nround 4", &g.save().replace("gold ", "gold x"), &g.save().replace("round 12", "round 0")] {
        assert!(Game::load(bad, 1).is_none(), "{bad}");
    }
}

#[test]
fn warlords_leave_diamonds_that_make_later_runs_stronger() {
    let mut g = Game::new(8);
    g.round = 10;
    g.start_round();
    g.wave.clear();
    g.spawn(Side::Enemy, Kind::Boss, false);
    g.units[0].hp = 0.0;
    run(&mut g, 0.1);
    assert_eq!((g.phase, g.report.unwrap().gems, g.take_gems(), g.take_gems()), (Phase::Break, 1, 1, 0));

    let mut v = gems::Vault { gems: 99, ..Default::default() };
    for p in gems::PERKS {
        assert!(v.buy(p.perk));
    }
    let (plain, better) = (Game::new(8), Game::with(8, &v.perks));
    assert_eq!((better.gold, better.points, better.hero_level), (START_GOLD + gems::PURSE, 2, 2));
    assert!(better.strength(Kind::Melee).0 > plain.strength(Kind::Melee).0 && better.round_pay() > plain.round_pay());
    assert!(better.train_time(Kind::Melee) < plain.train_time(Kind::Melee) && better.bases[0].hp > BASE_HP);
    // A run in progress keeps its health when it is loaded, and no start bonus comes twice.
    let mut worn = Game::with(8, &v.perks);
    worn.bases[0].hp = 300.0;
    let back = Game::load_with(&worn.save(), 1, &v.perks).unwrap();
    assert_eq!((back.bases[0].hp, back.bases[0].max_hp, back.gold), (300.0, worn.bases[0].max_hp, worn.gold));
}

#[test]
fn each_tower_is_upgraded_by_itself() {
    let mut g = Game::new(3);
    g.gold = 99999.0;
    assert!(g.build(TowerKind::Spear, (345.0, 230.0)) && g.build(TowerKind::Spear, (900.0, 220.0)));
    assert!(!g.upgrade(0, Track::Form), "still the Stone Age");
    g.points = 100;
    while g.age() < 2 {
        g.research(Tech::Walls);
    }
    let before = g.towers[0].stats();
    let gold = g.gold;
    let order = [Track::Power, Track::Form, Track::Reach, Track::Skill, Track::Form];
    assert!(order.iter().all(|t| g.upgrade(0, *t)) && !g.upgrade(0, Track::Form));
    let paid = gold - g.gold;
    let after = g.towers[0].stats();
    assert!((after.dmg / before.dmg - 1.1f32.powi(3)).abs() < 0.001 && after.every < before.every && after.range > before.range);
    assert_eq!((g.towers[0].form(), g.towers[1].ups), (2, [0; 4]));
    // The same upgrades cost the same in any other order.
    let gold = g.gold;
    assert!(order.iter().rev().all(|t| g.upgrade(1, *t)));
    assert!((gold - g.gold - paid).abs() <= 15.0, "{} {paid}", gold - g.gold);
    while g.upgrade(0, Track::Reach) {}
    assert!(g.track_full(0, Track::Reach) && g.upgrade_cost(0, Track::Reach).is_none());
}

#[test]
fn heroes_learn_a_power_for_the_whole_map() {
    for hero in HEROES {
        let mut g = Game::new(6);
        g.techs.0[Tech::FighterUp as usize] = 5;
        g.gold = 1e6;
        assert!(g.place_hero(hero, (345.0, 230.0)) && g.led_by(hero));
        assert!(!g.build(TowerKind::Spear, (350.0, 230.0)), "somebody stands there");
        let gold = g.gold;
        assert!(g.place_hero(hero, (200.0, 230.0)) && g.gold == gold, "moving is free");
        g.start_round();
        g.wave.clear();
        g.spawn(Side::Player, Kind::Guard, false);
        g.spawn(Side::Enemy, Kind::Brute, false);
        let far = 1200.0;
        g.units[0].hp = 1.0;
        g.units[1].x = far;
        g.units.iter_mut().for_each(|u| u.speed = 0.0);
        run(&mut g, hero::WARM_UP * 2.5);
        g.units.iter_mut().for_each(|u| u.speed = 30.0);
        assert!(!g.use_power(), "not learned yet");
        g.units[1].x = far;
        g.hero_level = hero::POWER_AT;
        let (hp, bench) = (g.units[1].hp, g.bases[0].bench.len());
        g.units[0].hp = 1.0;
        assert!(g.use_power() && !g.use_power(), "{hero:?} rests after it");
        run(&mut g, 1.0);
        match hero {
            Hero::Otzi => assert_eq!(g.units[1].x, far),
            Hero::Turing => assert!(g.units[1].x > far),
            Hero::Joan => assert!(g.units[0].hp > 1.0),
            Hero::Lincoln => assert!(g.units.len() + g.bases[0].bench.len() > 2 + bench),
            Hero::Napoleon => {
                run(&mut g, 2.0);
                assert!(g.units.iter().find(|u| u.side == Side::Enemy).is_none_or(|u| u.hp < hp));
            }
            Hero::Leonidas => {
                g.units[0].hp = -50.0;
                g.step();
                assert_eq!(g.units[0].hp, 1.0);
            }
            Hero::Gilgamesh | Hero::Leonardo | Hero::Roosevelt => assert!(g.spell.is_some()),
            _ => assert!(g.units.iter().find(|u| u.side == Side::Enemy).is_none_or(|u| u.hp < hp)),
        }
        let back = Game::load(&g.save(), 1).unwrap();
        assert!(back.led_by(hero) && back.hero_level == hero::POWER_AT);
    }
    // Every age asks for more rounds of income than the one before, and heroes from earlier ages get dearer with it.
    let rounds: Vec<f32> = [(Hero::Leonidas, 8), (Hero::Joan, 22), (Hero::Lincoln, 42), (Hero::Turing, 68), (Hero::Armstrong, 97)]
        .map(|(h, r)| h.price(h.age()) / rounds::purse(r))
        .into();
    assert!(rounds.windows(2).all(|w| w[1] > w[0] * 1.2), "{rounds:?}");
    for h in HEROES {
        assert!((h.age() + 1..AGES).all(|a| h.price(a) > h.price(a - 1)));
        assert!((h.age()..AGES).all(|a| HEROES.iter().filter(|o| o.age() == a && o.age() > h.age()).all(|o| h.price(a) < o.price(a))));
    }
    // Later heroes wait for their age, and swapping gives back part of the price.
    let mut g = Game::new(6);
    g.gold = 1000.0;
    assert!(!g.place_hero(Hero::Joan, (345.0, 230.0)) && !g.place_hero(Hero::Otzi, (345.0, 230.0)));
    g.techs.0[Tech::FighterUp as usize] = 1;
    assert!(g.place_hero(Hero::Otzi, (345.0, 230.0)) && g.gold == 600.0);
    assert!(g.place_hero(Hero::Ramesses, (345.0, 230.0)) && g.gold == 290.0);
    // Saves from before there were heroes have neither line.
    let old: Vec<String> = g.save().lines().filter(|l| !l.starts_with("hero") && !l.starts_with("fame")).map(String::from).collect();
    assert!(Game::load(&old.join("\n"), 1).is_some_and(|g| g.hero.is_none() && g.hero_level == 1));
}

// ---- Bots that play whole games ----

#[derive(Clone, Copy)]
struct Plan {
    name: &'static str,
    /// Chance to place a bet each time it thinks, and the share of its gold it bets.
    bets: f32,
    share: f32,
    towers: usize,
    army: bool,
    tech: bool,
    hero: bool,
    /// Builds the towers that only help, too.
    helpers: bool,
    mix: Mix,
    /// Levels of every permanent upgrade.
    gems: u32,
}
impl Plan {
    fn perks(&self) -> Perks {
        Perks(gems::PERKS.map(|p| if p.max > 0 { self.gems.min(p.max) } else { self.gems }))
    }
}
/// Which troops a bot trains.
#[derive(Clone, Copy, PartialEq)]
enum Mix {
    /// The plain troop of each type.
    Any,
    /// Everything it has.
    All,
    Only(Kind),
    /// The type that beats most of the coming wave, or the one that loses to it.
    Counter,
    Wrong,
}

/// The places that see most of the path, best first.
static SPOTS: std::sync::LazyLock<Vec<(f32, f32)>> = std::sync::LazyLock::new(|| {
    let mut all = vec![];
    for x in 0..80 {
        for y in 0..33 {
            let at = (20.0 + x as f32 * 16.0, 88.0 + y as f32 * 11.0);
            if map::buildable(at) {
                all.push((map::PATH.iter().filter(|p| map::dist(**p, at) < 125.0).count(), at));
            }
        }
    }
    all.sort_by_key(|a| std::cmp::Reverse(a.0));
    let mut out: Vec<(f32, f32)> = vec![];
    for (_, at) in all {
        if out.iter().all(|o| map::dist(*o, at) > 34.0) {
            out.push(at);
        }
    }
    println!("{} places for towers", out.len());
    out
});

/// The rounds in which bots entered each age, added up, and then how many did.
static AGED: [AtomicUsize; 2 * AGES] = [const { AtomicUsize::new(0) }; 2 * AGES];

/// Returns the round it lost in, the minutes it took and its gold after some rounds, in fighters, with the minute it got there.
fn play(p: Plan, seed: u64) -> (u32, f32, [(f32, f32); 4]) {
    use Tech::*;
    let mut g = Game::with(seed * 31 + 5, &p.perks());
    let mut ticks = 0u32;
    let (mut main, mut planned) = (Kind::Melee, 0);
    let mut rich = [(0.0, 0.0); 4];
    let mut seen = 1;
    let mut aged = 0;
    while g.phase != Phase::Over && ticks < 60 * 60 * 240 && g.round < 160 {
        ticks += 1;
        g.step();
        g.events.clear();
        if ticks % 30 != 0 || g.phase == Phase::Over {
            continue;
        }
        if let Some(t) = g.table.as_ref().filter(|t| t.stage == Stage::YourTurn) {
            let (y, up) = (t.yours(), t.house_showing());
            if y <= 11 || (y <= 16 && up >= 7) { g.hit() } else { g.stand() };
        }
        if p.tech {
            // What a sensible player might go for: new forms first, then whatever is cheap for what it does.
            let worth = |t: &Tech| {
                let lifts = |k: &Kind| tech::troop(*k)[0] == *t;
                let v = match t {
                    ScoutUp | GuardUp | HealerUp | BomberUp | StrongUp | RamUp => match p.mix {
                        _ if !p.army => 0.1,
                        Mix::Only(k) if lifts(&k) => 4.0,
                        Mix::All => 1.5,
                        _ => 0.1,
                    },
                    Dodge | ThickShield | Herbs | BigBombs | Crush | IronHead if !matches!(p.mix, Mix::All | Mix::Only(_)) => 0.1,
                    HeavyUp | FighterUp | ShooterUp if !p.army => 0.1,
                    Storm | Masons if p.towers == 0 => 0.1,
                    FighterUp | ShooterUp | HeavyUp => 3.0,
                    Walls | Barracks | Taxes | Bounties | Repairs | Storm | Champions => 1.0,
                    Archers | Cannon | Oil => 1.5,
                    Charm | Insurance | HighRollers | Drills => 0.2,
                    _ => 1.2,
                };
                v / g.techs.cost(*t) as f32
            };
            let open = tech::TREE.iter().map(|i| i.tech).filter(|t| !g.techs.maxed(*t) && g.techs.missing(*t).is_none() && g.techs.too_early(*t).is_none());
            if let Some(t) = open.max_by(|a, b| worth(a).total_cmp(&worth(b))) {
                g.research(t);
            }
        }
        if p.bets > 0.0 && !g.betting() && g.rand() < p.bets {
            g.bet = (g.gold * p.share).max(5.0);
            let r = g.rand();
            if r < 0.4 { g.start_spin() } else if r < 0.7 { g.start_hand(Rules::Blackjack) } else { g.start_hand(Rules::Roulette(Spot::Red)) };
        }
        // Puts gold aside for a hero while the army is big enough
        let saving = p.hero && g.round > 5 && g.age() > 0 && g.hero.is_none() && g.army() * 2 > g.army_max();
        // The tower upgrade that does most for its price
        let good = |(i, t): &(usize, Track)| {
            let gain = match t {
                Track::Form => 0.21,
                Track::Power | Track::Skill => 0.1,
                Track::Reach => 0.08,
            };
            gain * g.towers[*i].spent / g.upgrade_cost(*i, *t).unwrap_or(f32::MAX)
        };
        let all = (0..g.towers.len()).flat_map(|i| TRACKS.map(|t| (i, t))).filter(|(i, t)| g.upgrade_cost(*i, *t).is_some());
        let best = all.max_by(|a, b| good(a).total_cmp(&good(b)));
        if let Some((i, t)) = best.filter(|_| !saving).filter(|(i, t)| !p.army || g.gold > 2.5 * g.upgrade_cost(*i, *t).unwrap() && g.towers.len() > g.round as usize / 9 && ticks % 90 == 0) {
            g.upgrade(i, t);
        }
        while aged < g.age() {
            aged += 1;
            AGED[aged].fetch_add(g.round as usize, Relaxed);
            AGED[aged + AGES].fetch_add(1, Relaxed);
        }
        if g.round != seen {
            seen = g.round;
            if let Some(i) = [10, 30, 60, 90].iter().position(|r| *r == seen) {
                rich[i] = ((g.gold / g.price(Kind::Melee)).round(), (ticks as f32 / 360.0).round() / 10.0);
            }
        }
        if p.tech && !saving && g.gold > g.point_price() * 2.0 {
            g.buy_point();
        }
        let mine = g.towers.len();
        let want = p.towers.min(if p.army { g.round as usize / 5 } else { 10 });
        if mine < want && !saving && (!p.army || g.gold > 1.5 * g.tower_cost(TowerKind::Boulder)) {
            use TowerKind::*;
            let kinds = if p.helpers { [Mint, Spear, Forge, Boulder, Drum] } else { [Spear, Boulder, Tar, Spear, Storm] };
            let k = kinds[mine % 5];
            let k = if g.tower_known(k) { k } else { TowerKind::Spear };
            // On its own half, where no wrecker comes
            if let Some(at) = SPOTS[1..].iter().find(|s| s.0 < map::MIDDLE && g.free_spot(**s)) {
                g.build(k, *at);
            }
        }
        if p.hero && g.round > 5 {
            // The newest hero once it is no longer much of the purse
            let new = *HEROES.iter().rfind(|h| h.age() <= g.age().max(1)).unwrap();
            if !g.led_by(new) && g.gold > g.hero_cost(new) * if g.hero.is_some() { 3.0 } else { 1.0 } {
                g.place_hero(new, SPOTS[0]);
            }
            if g.units.iter().filter(|u| u.side == Side::Enemy).count() >= 5 {
                g.use_power();
            }
        }
        if p.army && !saving && (g.army() + 3 < g.army_max() || mine >= want) {
            let r = g.rand();
            let any = if r < 0.4 { Kind::Melee } else if r < 0.75 { Kind::Ranged } else { Kind::Heavy };
            let kind = match p.mix {
                Mix::Any => any,
                Mix::Only(k) if g.joined(k) => k,
                Mix::Only(_) => any,
                Mix::All => {
                    let joined: Vec<Kind> = KINDS.into_iter().filter(|k| g.joined(*k)).collect();
                    joined[(g.rand() * joined.len() as f32) as usize]
                }
                Mix::Counter | Mix::Wrong => {
                    if g.phase == Phase::Break && planned != g.round {
                        planned = g.round;
                        let weight = |c: Class| g.wave.iter().filter(|k| rounds::class_of(**k, g.round) == Some(c)).map(|k| base_cost(*k)).sum::<f32>();
                        let most = CLASSES.into_iter().max_by(|a, b| weight(*a).total_cmp(&weight(*b))).unwrap();
                        let want = if p.mix == Mix::Counter { most.beaten_by() } else { most.beats() };
                        main = KINDS[want as usize];
                    }
                    if g.rand() < 0.6 { main } else { any }
                }
            };
            g.buy(kind);
        }
        if g.phase == Phase::Break && !g.betting() && ticks % 240 == 0 && g.queue.len() < 2 {
            g.start_round();
        }
    }
    (g.round, ticks as f32 / 3600.0, rich)
}

/// Run with `GAMES=40 cargo test --release balance -- --nocapture` to see the table.
#[test]
fn balance() {
    let n: u64 = std::env::var("GAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(8);
    let all = Plan { name: "everything", bets: 0.0, share: 0.0, towers: 10, army: true, tech: true, hero: true, helpers: false, mix: Mix::Any, gems: 0 };
    let plans = [
        Plan { name: "nothing at all", towers: 0, army: false, tech: false, hero: false, ..all },
        Plan { name: "no tech", hero: false, tech: false, ..all },
        Plan { name: "army and tech", towers: 0, ..all },
        Plan { name: "towers and tech", army: false, ..all },
        all,
        Plan { name: "everything but a hero", hero: false, ..all },
        Plan { name: "everything, small bets", bets: 0.05, share: 0.1, ..all },
        Plan { name: "everything, big bets", bets: 0.05, share: 0.5, ..all },
        Plan { name: "everything, all in a lot", bets: 0.3, share: 1.0, ..all },
        Plan { name: "counters each wave", mix: Mix::Counter, ..all },
        Plan { name: "brings the wrong type", mix: Mix::Wrong, ..all },
        Plan { name: "only fighters", mix: Mix::Only(Kind::Melee), ..all },
        Plan { name: "only shooters", mix: Mix::Only(Kind::Ranged), ..all },
        Plan { name: "only heavies", mix: Mix::Only(Kind::Heavy), ..all },
        Plan { name: "all nine troops", mix: Mix::All, ..all },
        Plan { name: "only scouts", mix: Mix::Only(Kind::Scout), ..all },
        Plan { name: "only shield bearers", mix: Mix::Only(Kind::Guard), ..all },
        Plan { name: "only healers", mix: Mix::Only(Kind::Healer), ..all },
        Plan { name: "only fire throwers", mix: Mix::Only(Kind::Bomber), ..all },
        Plan { name: "only strongmen", mix: Mix::Only(Kind::Strong), ..all },
        Plan { name: "only rams", mix: Mix::Only(Kind::Ram), ..all },
        Plan { name: "helping towers", helpers: true, ..all },
        Plan { name: "24 diamonds", gems: 2, ..all },
        Plan { name: "80 diamonds", gems: 4, ..all },
    ];
    let (mut mids, mut means) = (vec![], vec![]);
    let only = std::env::var("PLANS").unwrap_or_default();
    for p in plans.into_iter().filter(|p| only.is_empty() || only.split(',').any(|o| o == p.name)) {
        let mut runs: Vec<(u32, f32, [(f32, f32); 4])> = std::thread::scope(|s| {
            let parts: Vec<_> =
                (0..4).map(|t| s.spawn(move || (0..n).filter(|i| i % 4 == t).map(|i| play(p, i)).collect::<Vec<_>>())).collect();
            parts.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        runs.sort_by_key(|r| r.0);
        let ages: Vec<String> = (1..AGES)
            .map(|a| {
                let (sum, many) = (AGED[a].swap(0, Relaxed), AGED[a + AGES].swap(0, Relaxed));
                format!("{:.0} ({}%)", sum as f32 / many.max(1) as f32, many * 100 / n as usize)
            })
            .collect();
        println!("  entered the ages in rounds {}", ages.join(", "));
        let mid = runs[runs.len() / 2];
        println!(
            "{:26} average {:.1}, lost in round {:3} (from {} to {}), about {:.0} min, rich {:?}",
            p.name,
            runs.iter().map(|r| r.0 as f32).sum::<f32>() / n as f32,
            mid.0,
            runs[0].0,
            runs[runs.len() - 1].0,
            runs.iter().map(|r| r.1).sum::<f32>() / n as f32,
            mid.2
        );
        mids.push(mid.0);
        means.push(runs.iter().map(|r| r.0 as f32).sum::<f32>() / n as f32);
    }
    if !only.is_empty() {
        return;
    }
    // A few games say little about this, so it is only judged over many.
    assert!(n < 60 || means[9] > means[10], "bringing the right types must beat bringing the wrong ones");
    assert!(mids[0] <= 6, "doing nothing must lose");
    assert!(mids[4] > mids[1] + 10, "tech must matter");
    assert!(n < 60 || means[4] + 30.0 >= means[2].max(means[3]), "towers must not ruin an army");
    assert!(mids[8] <= mids[4] + 4, "going all in all the time must not be the best plan");
}

#[test]
fn every_type_beats_one_and_loses_to_one() {
    for c in CLASSES {
        assert_eq!(c.beats().beaten_by(), c);
        assert_eq!(c.beats().beats().beats(), c);
        assert_eq!(class(KINDS[c as usize]), Some(c));
        assert!(SQUADS[c as usize].iter().all(|k| class(*k) == Some(c)));
    }
    assert_eq!(edge(class(Kind::Melee), class(Kind::Ranged)), STRONG);
    assert_eq!(edge(class(Kind::Ranged), class(Kind::Melee)), WEAK);
    assert_eq!((edge(Some(Class::Heavy), Some(Class::Heavy)), edge(None, Some(Class::Heavy))), (1.0, 1.0));
    // And it shows in a fight.
    let hurt = |foe: Kind| {
        let mut g = Game::new(4);
        g.start_round();
        g.wave.clear();
        g.spawn(Side::Player, Kind::Ranged, false);
        g.spawn(Side::Enemy, foe, false);
        for (u, x) in g.units.iter_mut().zip([500.0, 600.0]) {
            u.x = x;
            u.speed = 0.0;
        }
        while g.units[1].hp == g.units[1].max_hp {
            g.step();
        }
        g.units[1].max_hp - g.units[1].hp
    };
    assert!((hurt(Kind::Heavy) / hurt(Kind::Melee) - STRONG / WEAK).abs() < 0.01);
}

#[test]
fn dismissing_makes_room_but_never_profit() {
    let mut g = Game::new(4);
    g.buy(Kind::Melee);
    assert!(!g.dismiss(Kind::Melee), "still in training");
    run(&mut g, 3.0);
    let gold = g.gold;
    assert!(g.dismiss(Kind::Melee) && !g.dismiss(Kind::Melee));
    assert!(g.army() == 0 && g.gold > gold && g.gold < START_GOLD);
    g.buy(Kind::Melee);
    run(&mut g, 3.0);
    g.start_round();
    assert!(!g.dismiss(Kind::Melee), "only between rounds");
}

#[test]
fn the_queue_trains_in_turn_and_gives_most_gold_back() {
    let mut g = Game::new(4);
    g.gold = 1000.0;
    for kind in [Kind::Heavy, Kind::Melee, Kind::Ranged] {
        assert!(g.buy(kind));
    }
    let left = 1000.0 - 135.0;
    assert_eq!((g.gold, g.army()), (left, 5));
    run(&mut g, 1.0);
    assert!(g.trained() > 0.0 && g.bases[0].bench.is_empty());
    // The saved game keeps the orders.
    assert_eq!(Game::load(&g.save(), 1).unwrap().queue, g.queue);
    // The fee is a fifth of the price, and the next one starts afresh.
    assert!(g.cancel(0) && !g.cancel(2));
    assert_eq!((g.gold, g.army(), g.trained()), (left + 80.0, 2, 0.0));
    // A round can start early. The rest trains on, and what is not done by the end stays in the queue.
    g.start_round();
    run(&mut g, 4.5);
    assert_eq!((g.count(Side::Player), g.queue.len()), (1, 1));
    g.bases[1].hp = 0.0;
    g.step();
    assert!(g.phase == Phase::Break && g.queue.len() == 1 && g.bases[0].bench.len() == 1);
    run(&mut g, 3.0);
    assert!(g.queue.is_empty() && g.bases[0].bench.len() == 2);
    // A price that went up in the meantime does not pay out.
    g.buy(Kind::Melee);
    g.techs.0[Tech::FighterUp as usize] = 1;
    assert!(g.price(Kind::Melee) > 15.0 && g.cancel_price(0) == 12.0);
}

#[test]
fn newer_troops_join_in_turn_and_do_their_jobs() {
    let mut g = Game::new(4);
    g.gold = 9999.0;
    assert_eq!(KINDS.map(|k| g.can_buy(k)), [true, true, true, true, false, false, false, false, false]);
    g.round = 14;
    assert!(KINDS.iter().all(|k| g.can_buy(*k)));
    assert!(KINDS.iter().enumerate().all(|(i, k)| *k as usize == i), "saves store the place in the list");
    g.buy(Kind::Ram);
    run(&mut g, 5.0);
    assert_eq!(Game::load(&g.save(), 1).unwrap().bases[0].bench, [(Kind::Ram, false)]);

    let field = |kinds: &[(Side, Kind, f32)]| {
        let mut g = Game::new(4);
        g.start_round();
        g.wave.clear();
        for (side, kind, x) in kinds {
            g.spawn(*side, *kind, false);
            let u = g.units.last_mut().unwrap();
            (u.x, u.speed) = (*x, 0.0);
        }
        g
    };
    // A bomb hurts two enemies at once.
    let mut g = field(&[(Side::Player, Kind::Bomber, 500.0), (Side::Enemy, Kind::Heavy, 600.0), (Side::Enemy, Kind::Heavy, 610.0)]);
    run(&mut g, 2.0);
    assert!(g.units[1..].iter().all(|u| u.hp < u.max_hp));
    // A healer mends whoever stands near it.
    let mut g = field(&[(Side::Player, Kind::Healer, 500.0), (Side::Player, Kind::Heavy, 520.0), (Side::Enemy, Kind::Melee, 1200.0)]);
    g.units[1].hp = 10.0;
    run(&mut g, 2.0);
    assert!(g.units[1].hp > 12.0);
    // A ram outdoes a mammoth against the base, but not in a fight.
    let smash = |kind: Kind| {
        let mut g = field(&[(Side::Player, kind, lane_r() - 40.0), (Side::Enemy, Kind::Melee, 100.0)]);
        run(&mut g, 1.0);
        g.bases[1].max_hp - g.bases[1].hp
    };
    assert!(smash(Kind::Ram) > smash(Kind::Heavy) * 2.0);
}

#[test]
fn the_castle_defends_itself_once_taught() {
    let hurt = |techs: &[Tech], foe: Kind| {
        let mut g = Game::new(4);
        g.start_round();
        g.wave.clear();
        techs.iter().for_each(|t| g.techs.0[*t as usize] += 1);
        g.spawn(Side::Enemy, foe, false);
        (g.units[0].x, g.units[0].speed) = (LANE_L + 30.0, 0.0);
        (g.units[0].hp, g.units[0].max_hp) = (9999.0, 9999.0);
        run(&mut g, 4.0);
        (9999.0 - g.units[0].hp, BASE_HP - g.bases[0].hp)
    };
    assert_eq!(hurt(&[], Kind::Heavy).0, 0.0);
    for t in [Tech::Archers, Tech::Cannon, Tech::Oil] {
        let once = hurt(&[t], Kind::Heavy).0;
        assert!(once > 0.0 && hurt(&[t, t], Kind::Heavy).0 > once * 1.3, "{t:?}");
    }
    assert!(hurt(&[Tech::Archers], Kind::Balloon).0 > 0.0 && hurt(&[Tech::Cannon], Kind::Balloon).0 == 0.0);
    assert!(hurt(&[Tech::IronGate], Kind::Melee).1 <= hurt(&[], Kind::Melee).1);
}

#[test]
fn what_a_player_does_is_counted_once_per_round() {
    let mut g = Game::new(5);
    g.gold = 10_000.0;
    assert!(g.buy(Kind::Melee) && g.buy(Kind::Melee));
    g.bet = 50.0;
    assert!(g.start_spin());
    run(&mut g, 5.0);
    assert!(g.start_hand(Rules::Baccarat(Pick::Tie)));
    assert_eq!(g.notes.get("troop_melee"), 2.0);
    assert_eq!(g.notes.get("wagered_slots"), 50.0);
    assert_eq!(g.notes.get("bets_baccarat"), 1.0);
    g.start_round();
    g.bases[0].hp = 0.0;
    g.step();
    let facts = g.round_facts(&[]);
    assert!(facts.starts_with(r#"{"round":1,"result":"lost""#), "{facts}");
    assert!(facts.contains(r#""troop_melee":2"#) && facts.ends_with('}'), "{facts}");
    assert_eq!(g.notes.get("troop_melee"), 0.0);
}
