//! Review-queue ranking.
//!
//! The review queue's ordering, and the ONLY consumer of
//! endorsement weight. Weight ranks the queue; it never activates
//! anything (see `endorse_tunnel` for why).
//!
//! Ordering: (tier ascending, then within the tier band: contested
//! first, endorsement weight descending, recency descending, tunnel id
//! ascending as the final deterministic tie-break).
//!
//! Weight = distinct-endorser count + 1.0 diversity bonus when ≥ 2
//! distinct model FAMILIES are present. Family = the endorser id's
//! prefix before the first '-' or ':' (whichever comes first) —
//! "apple-onboard" → "apple", "claude" → "claude",
//! "dream-adjudicator@1" → "dream". Two endorsements from the same
//! family are one family: agreement across model VENDORS is stronger
//! evidence than agreement across two checkpoints of the same lineage.
//!
//! Contested floats to the top of its tier band: genuine model
//! disagreement is the most user-worthy queue position — two
//! independent reviewers read the same pair and split, which is exactly
//! where a human judgment pays the most.
//!
//! Pure functions, no I/O.

mod endorsement_weight;
mod entry_for;
mod model_family;
mod rank;
mod review_queue_entry;

pub use endorsement_weight::endorsement_weight;
pub use entry_for::entry_for;
pub use model_family::model_family;
pub use rank::rank;
pub use review_queue_entry::ReviewQueueEntry;

#[cfg(test)]
mod review_queue_tests;
