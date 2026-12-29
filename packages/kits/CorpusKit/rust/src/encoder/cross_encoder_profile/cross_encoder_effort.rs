// cross_encoder_effort.rs: `CrossEncoderEffort`, the recall effort level and its pool, head and spans.

/// The recall effort level: how many candidates the cross-encoder stage
/// takes from the pool, how many of them it scores, and how many spans per
/// candidate it pairs with the query. One re-ranker (the profile) runs at
/// every level; only the depth changes.
///
/// | level  | pool (taken) | head (scored) | spans |
/// |--------|--------------|---------------|-------|
/// | low    | 50           | 30            | 3     |
/// | medium | 100          | 60            | 3     |
/// | high   | 150          | 100           | 3     |
/// | ultra  | 512          | 300           | 3     |
///
/// `Low` equals `CrossEncoderProfile::minilm_l6()` (50 / 30 / 3) and is the
/// level an unset setting means. Ultra's pool is the stage's ceiling (512,
/// GeniusLocusKit `CrossEncoderLimits::POOL_CEILING`). `as_str` is the
/// setting's wire spelling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CrossEncoderEffort {
    Low,
    Medium,
    High,
    Ultra,
}

impl CrossEncoderEffort {
    /// Every level, in order.
    pub const ALL: [CrossEncoderEffort; 4] = [Self::Low, Self::Medium, Self::High, Self::Ultra];

    /// The comma list of the levels, in order, as refusals quote it.
    pub const SPELLED_LIST: &'static str = "low, medium, high or ultra";

    /// The wire spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Ultra => "ultra",
        }
    }

    /// The level `text` spells exactly, or `None`.
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|level| level.as_str() == text)
    }

    /// Candidates the stage takes from the pool.
    pub fn pool(self) -> usize {
        match self {
            Self::Low => 50,
            Self::Medium => 100,
            Self::High => 150,
            Self::Ultra => 512,
        }
    }

    /// Candidates, from the front of the pool, that are scored.
    pub fn head(self) -> usize {
        match self {
            Self::Low => 30,
            Self::Medium => 60,
            Self::High => 100,
            Self::Ultra => 300,
        }
    }

    /// Spans per scored candidate: three at every level (the profile's).
    pub fn spans(self) -> usize {
        3
    }
}
