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
impl Rules {
    pub fn name(self) -> &'static str {
        match self {
            Rules::Blackjack => "blackjack",
            Rules::Baccarat(_) => "baccarat",
            Rules::Roulette(_) => "roulette",
        }
    }
}

/// Where a roulette bet sits.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Spot {
    Red,
    Black,
    /// 0 for 1 to 12, 1 for 13 to 24, 2 for 25 to 36.
    Dozen(u8),
    Zero,
    // The rest only fits on the big table of the casino room.
    Number(u8),
    /// Two neighbours, the lower one first.
    Split(u8, u8),
    /// The three numbers of a column of the layout, counted from 0.
    Street(u8),
    /// Four numbers that meet in a corner, named by the lowest.
    Corner(u8),
    /// This street and the next one.
    Six(u8),
    /// Every third number: 0 for 1, 4, 7 and so on.
    Row(u8),
    Odd,
    Even,
    Low,
    High,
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
            Spot::Number(m) => n == m,
            Spot::Split(a, b) => n == a || n == b,
            Spot::Street(s) => n > 0 && (n - 1) / 3 == s,
            Spot::Corner(m) => [m, m + 1, m + 3, m + 4].contains(&n),
            Spot::Six(s) => n > 0 && ((n - 1) / 3 == s || (n - 1) / 3 == s + 1),
            Spot::Row(r) => n > 0 && (n - 1) % 3 == r,
            Spot::Odd => n % 2 == 1,
            Spot::Even => n > 0 && n % 2 == 0,
            Spot::Low => (1..=18).contains(&n),
            Spot::High => n > 18,
        }
    }
    /// What a win hands back for each gold staked, stake included.
    pub fn pays(self) -> f32 {
        match self {
            Spot::Red | Spot::Black | Spot::Odd | Spot::Even | Spot::Low | Spot::High => 2.0,
            Spot::Dozen(_) | Spot::Row(_) => 3.0,
            Spot::Six(_) => 6.0,
            Spot::Corner(_) => 9.0,
            Spot::Street(_) => 12.0,
            Spot::Split(..) => 18.0,
            Spot::Zero | Spot::Number(_) => 36.0,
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
    /// How many of the hands of a split pair won.
    Split(u8),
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

/// A blackjack hand of a split pair that is over, or still waits for its turn.
pub struct Hand {
    pub cards: Vec<Dealt>,
    pub bet: f32,
}
/// Most hands one deal can be split into.
pub const HANDS: usize = 3;

pub struct Table {
    pub rules: Rules,
    /// Everything staked, over all hands.
    pub bet: f32,
    /// What is staked on the hand being played.
    pub stake: f32,
    /// The hands before and after the one being played, after a split.
    pub played: Vec<Hand>,
    pub waiting: Vec<Hand>,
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
    /// Every roulette bet of this spin and its gold.
    pub chips: Vec<(Spot, f32)>,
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
        // Three hands and the dealer never need this many.
        let shoe = (0..70).map(|_| decks.swap_remove((rand() * decks.len() as f32) as usize)).collect();
        let pocket = (rand() * 37.0) as u8;
        let chips = if let Rules::Roulette(spot) = rules { vec![(spot, bet)] } else { vec![] };
        Table {
            chips,
            pocket,
            rules,
            bet,
            stake: bet,
            played: vec![],
            waiting: vec![],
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

    /// A spin of the wheel with any number of bets on the table.
    pub fn wheel(chips: &[(Spot, f32)], rand: impl FnMut() -> f32) -> Option<Table> {
        let mut t = Table::new(Rules::Roulette(chips.first()?.0), chips.iter().map(|c| c.1).sum(), rand);
        t.chips = chips.to_vec();
        Some(t)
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
            21.. => self.next_hand(),
            _ => {}
        }
        true
    }
    pub fn stand(&mut self) -> bool {
        let ok = self.stage == Stage::YourTurn;
        if ok {
            self.wait = 0.3;
            self.next_hand();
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
        self.bet += self.stake;
        self.stake *= 2.0;
        self.deal(true, 0.7);
        self.next_hand();
        true
    }
    pub fn can_split(&self) -> bool {
        self.can_double()
            && self.you[0].card.rank.min(10) == self.you[1].card.rank.min(10)
            && self.played.len() + self.waiting.len() + 1 < HANDS
    }
    /// Makes two hands out of a pair, each with a stake of its own. The caller takes the extra gold.
    pub fn split(&mut self) -> bool {
        if !self.can_split() {
            return false;
        }
        self.bet += self.stake;
        let card = self.you.pop().into_iter().collect();
        self.waiting.insert(0, Hand { cards: card, bet: self.stake });
        self.second_card();
        true
    }
    /// A split hand gets its second card. Split aces get only that one.
    fn second_card(&mut self) {
        let ace = self.you[0].card.rank == 1;
        self.deal(true, 0.5);
        if ace || self.yours() == 21 {
            self.next_hand();
        }
    }
    /// Moves on to the next hand of a split pair, or to the dealer after the last one.
    fn next_hand(&mut self) {
        if !self.waiting.is_empty() {
            let next = self.waiting.remove(0);
            let cards = std::mem::replace(&mut self.you, next.cards);
            self.played.push(Hand { cards, bet: self.stake });
            self.stake = next.bet;
            self.second_card();
            return;
        }
        let alive = self.yours() <= 21 || self.played.iter().any(|h| self.total(&h.cards) <= 21);
        self.stage = if alive { Stage::House } else { Stage::Settling };
    }

    pub fn step(&mut self) -> Option<TableEvent> {
        self.clock += STEP;
        if let Rules::Roulette(_) = self.rules {
            if self.stage == Stage::Done || self.clock < ROLL {
                return None;
            }
            self.finish = Some(Finish::Pocket(self.pocket));
            self.back = self.chips.iter().filter(|c| c.0.covers(self.pocket)).map(|c| c.1 * c.0.pays()).sum();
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
        if self.stage == Stage::Dealing && dealt < 4 {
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
            Rules::Blackjack if !self.played.is_empty() => {
                // Every hand against the dealer by itself. An ace and a ten made by splitting are a plain 21.
                let mine = self.played.iter().map(|p| (self.total(&p.cards), p.bet)).chain([(y, self.stake)]);
                let (mut won, mut back) = (0, 0.0);
                for (total, bet) in mine {
                    let pays = split_pays(total, h);
                    won += (pays > 1.0) as u8;
                    back += bet * pays;
                }
                (Finish::Split(won), back / self.bet)
            }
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

/// What a hand of a split pair hands back for each gold staked on it.
pub fn split_pays(yours: u32, house: u32) -> f32 {
    match yours {
        22.. => 0.0,
        _ if house > 21 || yours > house => 2.0,
        _ if yours == house => 1.0,
        _ => 0.0,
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
    fn pairs_split_into_hands_of_their_own() {
        // Order: you, house, you, house, then the second cards and what is asked for.
        let play = |ranks: &[u8], moves: &str| {
            let mut moves = moves.chars();
            finish(rigged(Rules::Blackjack, ranks), move |t| {
                assert!(match moves.next().expect("a move is asked for") {
                    'p' => t.split(),
                    'h' => t.hit(),
                    'd' => t.double(),
                    _ => t.stand(),
                });
            })
        };
        let told = |t: &Table| (t.finish, t.bet, t.back, t.played.len());
        // Eights: 18 and 19 against 17.
        assert_eq!(told(&play(&[8, 10, 8, 7, 10, 1], "pss")), (Some(Finish::Split(2)), 200.0, 400.0, 1));
        // One goes over, the other is doubled and wins.
        assert_eq!(told(&play(&[8, 10, 8, 7, 7, 10, 3, 10], "phd")), (Some(Finish::Split(1)), 300.0, 400.0, 1));
        // Both over: the dealer only turns the card.
        let t = play(&[8, 10, 8, 6, 7, 10, 7, 10], "phh");
        assert_eq!((told(&t), t.house.len()), ((Some(Finish::Split(0)), 200.0, 0.0, 1), 2));
        // Aces get one card each, and 21 pays even money.
        assert_eq!(told(&play(&[1, 10, 1, 7, 13, 5], "p")), (Some(Finish::Split(1)), 200.0, 200.0, 1));
        // Another eight can be split once more, but not a third time.
        assert_eq!(told(&play(&[8, 10, 8, 7, 8, 10, 10, 10], "ppsss")), (Some(Finish::Split(3)), 300.0, 600.0, 2));
        let mut t = rigged(Rules::Blackjack, &[9, 10, 8, 7]);
        while t.stage != Stage::YourTurn {
            t.step();
        }
        assert!(!t.can_split() && !t.split() && t.can_double());
    }

    #[test]
    fn roulette_bets_cover_what_they_say() {
        let mut sorted = WHEEL.to_vec();
        sorted.sort();
        assert_eq!(sorted, (0..=36).collect::<Vec<u8>>());
        use Spot::*;
        let more = [Number(17), Split(2, 5), Street(11), Corner(32), Six(10), Row(0), Row(2), Odd, Even, Low, High];
        for spot in SPOTS.into_iter().chain(more) {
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
    fn many_chips_on_one_spin() {
        let chips = [(Spot::Number(17), 5.0), (Spot::Black, 20.0), (Spot::Even, 10.0)];
        let t = finish(Table::wheel(&chips, || 17.5 / 37.0).unwrap(), |_| {});
        // 17 is black and odd.
        assert_eq!((t.bet, t.back), (35.0, 5.0 * 36.0 + 40.0));
        assert!(Table::wheel(&[], || 0.0).is_none());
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
                    let one = t.you[0].card.rank.min(10);
                    if basic && t.can_split() && (one == 1 || one == 8 || (one == 9 && up != 7 && up < 10) || (one < 8 && one != 5 && one != 4 && (2..=6).contains(&up))) {
                        t.split();
                    } else if !basic {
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
