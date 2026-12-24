//! Counts what a player does in a round, so the numbers in `units.rs` and `rounds.rs` can be tuned to how people really play.
//! Only the page on github.io sends them anywhere: see `web/index.html`. There is nothing in here about who plays.

use std::collections::BTreeMap;

/// Everything counted since the last round ended, such as `troop_scout` or `wagered_slots`.
#[derive(Default, Clone, Debug)]
pub struct Notes(BTreeMap<String, f32>);

impl Notes {
    /// Adds to one count.
    pub fn add(&mut self, name: &str, n: f32) {
        *self.0.entry(name.to_lowercase()).or_default() += n;
    }
    pub fn get(&self, name: &str) -> f32 {
        self.0.get(name).copied().unwrap_or(0.0)
    }
    /// The counts and some more facts as JSON.
    pub fn json(&self, facts: &[(&str, Fact)]) -> String {
        let counts = self.0.iter().map(|(name, n)| (name.as_str(), Fact::Num(*n)));
        let all: Vec<String> = facts.iter().copied().chain(counts).map(|(name, fact)| format!("\"{name}\":{}", fact.json())).collect();
        format!("{{{}}}", all.join(","))
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Fact {
    Num(f32),
    Yes(bool),
    /// Only for words from the code: nothing is escaped.
    Word(&'static str),
}
impl Fact {
    fn json(self) -> String {
        match self {
            // JSON has no word for infinity.
            Fact::Num(n) if !n.is_finite() => "null".into(),
            Fact::Num(n) => format!("{}", (n * 100.0).round() / 100.0),
            Fact::Yes(b) => b.to_string(),
            Fact::Word(w) => format!("\"{w}\""),
        }
    }
}
