//! `V2ReviewDecision`: accept or decline of a provisional fact.

/// `moot_review_fact` (contract 2.0.0 C17): the user's accept or decline of one
/// provisional extracted fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum V2ReviewDecision { Accept, Decline }
