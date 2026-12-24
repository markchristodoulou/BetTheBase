//! The table games: blackjack, baccarat and roulette. All pay in gold only.
//! Every card hand uses a freshly shuffled six-deck shoe.

use crate::STEP;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Card {
    /// 1 is an ace, 11 to 13 are jack, queen and king.
    pub rank: u8,
    /// Spades, hearts, diamonds, clubs.
    pub suit: u8,
}

/// Where a baccarat bet sits.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Pick {
    Player,
    Tie,
    Banker,
}
pub const PICKS: [Pick; 3] = [Pick::Player, Pick::Tie, Pick::Banker];

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Rules {
    Blackjack,
    Baccarat(Pick),
    Roulette(Spot),
}

/// Where a roulette bet sits.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Spot {
    Red,
    Black,
    /// 0 for 1 to 12, 1 for 13 to 24, 2 for 25 to 36.
    Dozen(u8),
    Zero,
}
pub const SPOTS: [Spot; 6] = [Spot::Red, Spot::Black, Spot::Dozen(0), Spot::Dozen(1), Spot::Dozen(2), Spot::Zero];

/// Pocket numbers in the order they sit around a single-zero wheel.
pub const WHEEL: [u8; 37] = [
    0, 32, 15, 19, 4, 21, 2, 25, 17, 34, 6, 27, 13, 36, 11, 30, 8, 23, 10, 5, 24, 16, 33, 1, 20, 14, 31, 9, 22, 18, 29, 7,
    28, 12, 35, 3, 26,
];
/// How long the ball rolls.
pub const ROLL: f32 = 5.0;

pub fn is_red(n: u8) -> bool {
    matches!(n, 1 | 3 | 5 | 7 | 9 | 12 | 14 | 16 | 18 | 19 | 21 | 23 | 25 | 27 | 30 | 32 | 34 | 36)
}
impl Spot {
    pub fn covers(self, n: u8) -> bool {
        match self {
            Spot::Red => is_red(n),
            Spot::Black => n > 0 && !is_red(n),
            Spot::Dozen(d) => n > 0 && (n - 1) / 12 == d,
            Spot::Zero => n == 0,
        }
    }
    /// What a win hands back for each gold staked, stake included.
    pub fn pays(self) -> f32 {
        match self {
            Spot::Red | Spot::Black => 2.0,
            Spot::Dozen(_) => 3.0,
            Spot::Zero => 36.0,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Stage {
    Dealing,
    YourTurn,
    House,
    Settling,
    Done,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Finish {
    Blackjack,
    Win,
    HouseBust,
    Push,
    Lose,
    Bust,
    /// Which side won a baccarat hand.
    Side(Pick),
    /// Where the roulette ball stopped.
    Pocket(u8),
}

#[derive(PartialEq, Debug)]
pub enum TableEvent {
    Card,
    Settled,
}

pub struct Dealt {
    pub card: Card,
    /// Table clock when it was dealt, for the slide-in.
    pub at: f32,
}

pub struct Table {
    pub rules: Rules,
    pub bet: f32,
    /// Your hand in blackjack, the Player hand in baccarat.
    pub you: Vec<Dealt>,
    /// The dealer in blackjack, the Banker hand in baccarat.
    pub house: Vec<Dealt>,
    /// The dealer's second card is still face down.
    pub hole: bool,
    pub stage: Stage,
    pub clock: f32,
    pub finish: Option<Finish>,
    /// Gold handed back at the end, stake included.
    pub back: f32,
    /// The pocket the roulette ball will land in.
    pub pocket: u8,
    wait: f32,
    shoe: Vec<Card>,
}

/// Best blackjack total, and whether an ace is still counting as 11.
pub fn blackjack_total(cards: impl IntoIterator<Item = Card>) -> (u32, bool) {
    let (mut sum, mut ace) = (0, false);
    for c in cards {
        sum += c.rank.min(10) as u32;
        ace |= c.rank == 1;
    }
    if ace && sum <= 11 { (sum + 10, true) } else { (sum, false) }
}

pub fn baccarat_total(cards: impl IntoIterator<Item = Card>) -> u32 {
    cards.into_iter().map(|c| if c.rank >= 10 { 0 } else { c.rank as u32 }).sum::<u32>() % 10
}

/// Whether the Banker takes a third card after the Player drew one worth `third`.
fn banker_draws(banker: u32, third: u32) -> bool {
    match banker {
        0..=2 => true,
        3 => third != 8,
        4 => (2..=7).contains(&third),
        5 => (4..=7).contains(&third),
        6 => third == 6 || third == 7,
        _ => false,
    }
}

impl Table {
    pub fn new(rules: Rules, bet: f32, mut rand: impl FnMut() -> f32) -> Table {
        let mut decks: Vec<Card> =
            (0..312).map(|i| Card { rank: (i % 13) as u8 + 1, suit: (i / 13 % 4) as u8 }).collect();
        // The longest possible blackjack hand pair is under 40 cards.
        let shoe = (0..40).map(|_| decks.swap_remove((rand() * decks.len() as f32) as usize)).collect();
        let pocket = (rand() * 37.0) as u8;
        Table {
            pocket,
            rules,
            bet,
            you: vec![],
            house: vec![],
            hole: rules == Rules::Blackjack,
            stage: Stage::Dealing,
            clock: 0.0,
            finish: None,
            back: 0.0,
            wait: 0.0,
            shoe,
        }
    }

    pub fn yours(&self) -> u32 {
        self.total(&self.you)
    }
    /// The house total from the cards that are face up.
    pub fn house_showing(&self) -> u32 {
        let n = if self.hole { 1 } else { self.house.len() };
        self.total(&self.house[..n.min(self.house.len())])
    }
    fn total(&self, hand: &[Dealt]) -> u32 {
        let cards = hand.iter().map(|d| d.card);
        if self.rules == Rules::Blackjack { blackjack_total(cards).0 } else { baccarat_total(cards) }
    }

    fn deal(&mut self, to_you: bool, wait: f32) -> Option<TableEvent> {
        let card = self.shoe.pop()?;
        let d = Dealt { card, at: self.clock };
        if to_you { self.you.push(d) } else { self.house.push(d) }
        self.wait = wait;
        Some(TableEvent::Card)
    }

    pub fn hit(&mut self) -> bool {
        if self.stage != Stage::YourTurn {
            return false;
        }
        self.deal(true, 0.5);
        match self.yours() {
            22.. => self.stage = Stage::Settling,
            21 => self.stage = Stage::House,
            _ => {}
        }
        true
    }
    pub fn stand(&mut self) -> bool {
        let ok = self.stage == Stage::YourTurn;
        if ok {
            self.stage = Stage::House;
            self.wait = 0.3;
        }
        ok
    }
    pub fn can_double(&self) -> bool {
        self.stage == Stage::YourTurn && self.you.len() == 2
    }
    /// Twice the bet for exactly one more card. The caller takes the extra gold.
    pub fn double(&mut self) -> bool {
        if !self.can_double() {
            return false;
        }
        self.bet *= 2.0;
        self.deal(true, 0.7);
        self.stage = if self.yours() > 21 { Stage::Settling } else { Stage::House };
        true
    }

    pub fn step(&mut self) -> Option<TableEvent> {
        self.clock += STEP;
        if let Rules::Roulette(spot) = self.rules {
            if self.stage == Stage::Done || self.clock < ROLL {
                return None;
            }
            self.finish = Some(Finish::Pocket(self.pocket));
            self.back = if spot.covers(self.pocket) { self.bet * spot.pays() } else { 0.0 };
            self.stage = Stage::Done;
            return Some(TableEvent::Settled);
        }
        if matches!(self.stage, Stage::YourTurn | Stage::Done) {
            return None;
        }
        self.wait -= STEP;
        if self.wait > 0.0 {
            return None;
        }
        let dealt = self.you.len() + self.house.len();
        if dealt < 4 {
            return self.deal(dealt % 2 == 0, 0.5);
        }
        if self.stage == Stage::Settling {
            if self.hole {
                return self.turn_hole();
            }
            self.settle();
            return Some(TableEvent::Settled);
        }
        if self.rules == Rules::Blackjack { self.blackjack_step() } else { self.baccarat_step() }
    }

    fn turn_hole(&mut self) -> Option<TableEvent> {
        self.hole = false;
        self.wait = 0.7;
        Some(TableEvent::Card)
    }

    fn blackjack_step(&mut self) -> Option<TableEvent> {
        if self.stage == Stage::Dealing {
            // The dealer peeks, so a hand that is already over never asks you to play it.
            let natural = self.yours() == 21 || self.total(&self.house) == 21;
            self.stage = if natural { Stage::Settling } else { Stage::YourTurn };
            return None;
        }
        if self.hole {
            return self.turn_hole();
        }
        if self.total(&self.house) < 17 {
            return self.deal(false, 0.7);
        }
        self.stage = Stage::Settling;
        None
    }

    fn baccarat_step(&mut self) -> Option<TableEvent> {
        let (p, b) = (self.yours(), self.total(&self.house));
        let natural = |t: u32| t >= 8;
        match (self.you.len(), self.house.len()) {
            (2, 2) if natural(p) || natural(b) => {}
            (2, 2) if p <= 5 => return self.deal(true, 0.9),
            (2, 2) if b <= 5 => {
                self.stage = Stage::Settling;
                return self.deal(false, 0.9);
            }
            (3, 2) if banker_draws(b, baccarat_total([self.you[2].card])) => {
                self.stage = Stage::Settling;
                return self.deal(false, 0.9);
            }
            _ => {}
        }
        self.stage = Stage::Settling;
        self.wait = 0.4;
        None
    }

    fn settle(&mut self) {
        let (y, h) = (self.yours(), self.total(&self.house));
        let (finish, pays) = match self.rules {
            Rules::Blackjack => {
                let natural = |hand: &[Dealt], t: u32| hand.len() == 2 && t == 21;
                match (natural(&self.you, y), natural(&self.house, h)) {
                    (true, false) => (Finish::Blackjack, 2.5),
                    (false, true) => (Finish::Lose, 0.0),
                    _ if y > 21 => (Finish::Bust, 0.0),
                    _ if h > 21 => (Finish::HouseBust, 2.0),
                    _ if y > h => (Finish::Win, 2.0),
                    _ if y == h => (Finish::Push, 1.0),
                    _ => (Finish::Lose, 0.0),
                }
            }
            Rules::Baccarat(pick) => {
                let side = match y.cmp(&h) {
                    std::cmp::Ordering::Greater => Pick::Player,
                    std::cmp::Ordering::Equal => Pick::Tie,
                    std::cmp::Ordering::Less => Pick::Banker,
                };
                let pays = if pick == side {
                    baccarat_pays(pick)
                } else if side == Pick::Tie {
                    1.0
                } else {
                    0.0
                };
                (Finish::Side(side), pays)
            }
            Rules::Roulette(_) => return,
        };
        self.finish = Some(finish);
        self.back = self.bet * pays;
        self.stage = Stage::Done;
    }
}

/// What a winning baccarat bet hands back for each gold staked, stake included.
pub fn baccarat_pays(p: Pick) -> f32 {
    match p {
        Pick::Player => 2.0,
        Pick::Banker => 1.95,
        Pick::Tie => 9.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(ranks: &[u8]) -> Vec<Card> {
        ranks.iter().map(|r| Card { rank: *r, suit: 0 }).collect()
    }
    fn finish(mut t: Table, mut play: impl FnMut(&mut Table)) -> Table {
        for _ in 0..6000 {
            t.step();
            match t.stage {
                Stage::Done => return t,
                Stage::YourTurn => play(&mut t),
                _ => {}
            }
        }
        panic!("hand never ended");
    }
    /// Deals the given ranks in order, then tens.
    fn rigged(rules: Rules, ranks: &[u8]) -> Table {
        let mut t = Table::new(rules, 100.0, || 0.0);
        t.shoe = c(&[10; 20]);
        t.shoe.extend(c(ranks).into_iter().rev());
        t
    }

    #[test]
    fn totals() {
        assert_eq!(blackjack_total(c(&[1, 13])), (21, true));
        assert_eq!(blackjack_total(c(&[1, 1, 9])), (21, true));
        assert_eq!(blackjack_total(c(&[1, 6, 10])), (17, false));
        assert_eq!(baccarat_total(c(&[9, 7])), 6);
        assert_eq!(baccarat_total(c(&[13, 1, 10])), 1);
    }

    #[test]
    fn blackjack_payouts() {
        let bj = Rules::Blackjack;
        // Order: you, house, you, house.
        let cases: [(&[u8], &str, Finish, f32); 9] = [
            (&[1, 9, 13, 9], "stand", Finish::Blackjack, 250.0),
            (&[1, 1, 13, 13], "stand", Finish::Push, 100.0),
            (&[10, 1, 10, 13], "stand", Finish::Lose, 0.0),
            (&[10, 10, 10, 9], "stand", Finish::Win, 200.0),
            (&[10, 10, 9, 9], "stand", Finish::Push, 100.0),
            (&[10, 10, 2, 6], "stand", Finish::HouseBust, 200.0),
            (&[10, 10, 6, 7], "hit", Finish::Bust, 0.0),
            (&[5, 10, 6, 7], "double", Finish::Win, 400.0),
            // Three cards making 21 is not a blackjack.
            (&[7, 10, 7, 7, 7], "hit", Finish::Win, 200.0),
        ];
        for (ranks, action, want, back) in cases {
            let t = finish(rigged(bj, ranks), |t| {
                match action {
                    "hit" => t.hit(),
                    "double" => t.double(),
                    _ => t.stand(),
                };
            });
            assert_eq!((t.finish, t.back), (Some(want), back), "{ranks:?}");
            assert!(!t.hole);
        }
    }

    #[test]
    fn roulette_bets_cover_what_they_say() {
        let mut sorted = WHEEL.to_vec();
        sorted.sort();
        assert_eq!(sorted, (0..=36).collect::<Vec<u8>>());
        for spot in SPOTS {
            let hits = WHEEL.iter().filter(|n| spot.covers(**n)).count() as f32;
            // Every bet gives back 36 of 37 on average.
            assert_eq!(hits * spot.pays(), 36.0, "{spot:?}");
            for i in 0..37 {
                let t = finish(
                    Table::new(Rules::Roulette(spot), 10.0, || (i as f32 + 0.5) / 37.0),
                    |_| panic!("no choices in roulette"),
                );
                assert_eq!(t.finish, Some(Finish::Pocket(i)));
                assert_eq!(t.back, if spot.covers(i) { 10.0 * spot.pays() } else { 0.0 });
            }
        }
    }

    #[test]
    fn baccarat_third_cards() {
        let play = |r: &[u8]| finish(rigged(Rules::Baccarat(Pick::Player), r), |_| panic!("no choices in baccarat"));
        // Order: player, banker, player, banker, then thirds.
        for (ranks, you, house) in [
            (&[10u8, 10, 8, 3, 5][..], 2, 2), // natural 8 stops both
            (&[10, 10, 6, 5, 4][..], 2, 3),   // player stands on 6, banker draws on 5
            (&[10, 10, 5, 7, 4][..], 3, 2),   // banker stands on 7
            (&[10, 10, 5, 3, 8, 4][..], 3, 2), // banker on 3 stands against an 8
            (&[10, 10, 5, 6, 6, 4][..], 3, 3), // banker on 6 draws against a 6
        ] {
            let t = play(ranks);
            assert_eq!((t.you.len(), t.house.len()), (you, house), "{ranks:?}");
        }
    }

    /// The numbers printed on the odds sheets must match what the tables really do.
    #[test]
    fn long_run_returns() {
        let mut seed = 99u64;
        let mut rand = || {
            seed ^= seed >> 12;
            seed ^= seed << 25;
            seed ^= seed >> 27;
            (seed.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32 / (1u64 << 24) as f32
        };
        let n = 60_000;
        let mut sides = [0.0f32; 3];
        for _ in 0..n {
            let t = finish(Table::new(Rules::Baccarat(Pick::Tie), 1.0, &mut rand), |_| {});
            if let Some(Finish::Side(s)) = t.finish {
                sides[s as usize] += 100.0 / n as f32;
            }
        }
        println!("baccarat player {:.1} tie {:.1} banker {:.1}", sides[0], sides[1], sides[2]);
        for (got, want) in sides.iter().zip([44.6, 9.5, 45.9]) {
            assert!((got - want).abs() < 0.8, "{got} vs {want}");
        }
        for basic in [true, false] {
            let (mut staked, mut back) = (0.0, 0.0);
            for _ in 0..n {
                let t = finish(Table::new(Rules::Blackjack, 1.0, &mut rand), |t| {
                    let (y, soft) = blackjack_total(t.you.iter().map(|d| d.card));
                    let up = t.house_showing();
                    if !basic {
                        // "Copy the dealer": what a beginner might do.
                        if y < 17 { t.hit() } else { t.stand() };
                    } else if t.can_double() && !soft && (y == 11 || (y == 10 && up <= 9) || (y == 9 && (3..=6).contains(&up))) {
                        t.double();
                    } else if soft {
                        if y <= 17 || (y == 18 && up >= 9) { t.hit() } else { t.stand() };
                    } else if y <= 11 || (y == 12 && !(4..=6).contains(&up)) || (y <= 16 && up >= 7) {
                        t.hit();
                    } else {
                        t.stand();
                    }
                });
                staked += 1.0;
                back += t.back - (t.bet - 1.0);
            }
            let r = back / staked;
            println!("blackjack basic={basic}: {r:.4}");
            assert!((if basic { 0.97..1.005 } else { 0.92..0.97 }).contains(&r), "{r}");
        }
    }
}
