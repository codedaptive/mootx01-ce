//! `WingLexiconRead`.

use super::WingLexiconNeighbour;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WingLexiconRead { pub wing_id: String, pub generation: String, pub term: String, pub neighbours: Vec<WingLexiconNeighbour> }
