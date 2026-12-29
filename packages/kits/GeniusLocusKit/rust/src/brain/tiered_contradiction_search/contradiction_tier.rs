// `ContradictionTier`: the three epistemic classes of a contradiction
// finding, with their raw values and fetch budgets.

/// The three epistemic classes a contradiction finding can carry.
/// Named `ContradictionTier` (not `Tier`) to avoid colliding with the
/// existing `MatrixTier`. Raw values are the wire tier numbers from
/// `ConflictCueKind::contradiction_tier` mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ContradictionTier {
    /// Tier 1 — a typed-lane proof (the strongest class; constraints
    /// proved the conflict, no lexical score applies).
    TypedProven = 1,
    /// Tier 2 — structural lexical cues.
    LexicalStructural = 2,
    /// Tier 3 — lexical value divergence.
    LexicalValue = 3,
}

impl ContradictionTier {
    pub fn raw_value(&self) -> u8 {
        *self as u8
    }

    pub fn from_raw(raw: u8) -> Option<Self> {
        match raw {
            1 => Some(Self::TypedProven),
            2 => Some(Self::LexicalStructural),
            3 => Some(Self::LexicalValue),
            _ => None,
        }
    }

    /// Per-tier fetch budget: tier 1 fetches exactly top_k (its lane is
    /// the promotion target and never loses findings to dedup); tiers 2
    /// and 3 over-fetch at 2× and 3× so synthesis can backfill what
    /// promotion removes. Deeper tiers over-fetch more because they sit
    /// below MORE promotion sources (tier 3 loses pairs to both tier 1
    /// and tier 2; tier 2 only to tier 1).
    pub fn fetch_budget(&self, top_k: usize) -> usize {
        top_k * self.raw_value() as usize
    }
}
