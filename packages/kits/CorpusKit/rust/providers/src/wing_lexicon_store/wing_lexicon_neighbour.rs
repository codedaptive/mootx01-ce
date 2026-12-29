//! `WingLexiconNeighbour`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WingLexiconNeighbour { pub term_id: String, pub encoded_score: i16 }
impl WingLexiconNeighbour { pub fn score(&self) -> f64 { f64::from(self.encoded_score) / 1_000.0 } }
