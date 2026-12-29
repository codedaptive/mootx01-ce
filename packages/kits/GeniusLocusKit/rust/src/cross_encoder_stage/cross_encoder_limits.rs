// CrossEncoderLimits: the pool, head and spans maxima the stage runs under.

use corpus_kit::encoder::{CrossEncoderEffort, CrossEncoderProfile};

/// The three adjustable maxima the stage runs under: the recall effort level's
/// values are the defaults; a manifest key replaces one, raising `pool` and
/// `head` up to `POOL_CEILING` (so an estate can score every row of its
/// candidate pool) or lowering them; `spans` never rises above the profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrossEncoderLimits {
    /// Candidates the stage takes from the candidate rows, in the candidate
    /// pick's order.
    pub pool: usize,
    /// Candidates, from the front of the pool, that are scored.
    pub head: usize,
    /// Spans per scored candidate paired with the query.
    pub spans: usize,
}

impl CrossEncoderLimits {
    /// Build limits with `head` clamped to `pool`.
    pub fn new(pool: usize, head: usize, spans: usize) -> Self {
        Self { pool, head: head.min(pool), spans }
    }

    /// The most candidates the stage pools or scores, whatever the level or
    /// the manifest: the ultra level's pool, and the bound on one recall's
    /// pair-scoring work (a buffer can hold more rows than this).
    pub const POOL_CEILING: usize = 512;

    /// The profile's own maxima.
    pub fn from_profile(profile: &CrossEncoderProfile) -> Self {
        Self::new(profile.pool, profile.head, profile.spans)
    }

    /// The recall effort level's limits (`Low` equals `from_profile(&minilm_l6())`).
    pub fn from_effort(effort: CrossEncoderEffort) -> Self {
        Self::new(effort.pool(), effort.head(), effort.spans())
    }
}
