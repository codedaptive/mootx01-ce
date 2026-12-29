//! Proposal operational value types.
//!
//! Per cookbook §2.4 ("Proposal operational", v0.36, 6-bit floor).
//!
//! Five typed axes describe what a proposal proposes and how it was
//! generated. They pack into the low 30 bits of
//! `Proposal::operational_bitmap`:
//!
//! ```text
//! bits 0–5   ProposalKind                (contiguous, raws 0..8)
//! bits 6–11  ProposalTargetObjectType    (contiguous, raws 0..6)
//! bits 12–17 ProposalConfirmationSource  (contiguous, raws 0..3)
//! bits 18–23 ProposalGeneratedByClass    (contiguous, raws 0..4)
//! bits 24–29 ProposalConfidenceBucket    (scale-gapped, raws 0/8/16/32/48)
//! bits 30–63 reserved
//! ```
//!
//! Named-enum accessors decode each axis from a single i64 column with
//! a safe fallback to the zero case for unrecognised raw values
//! (including the intentional scale-gap sentinels of the confidence
//! bucket).

mod compose_operational;
mod proposal_accessors;
mod proposal_confidence_bucket;
mod proposal_confidence_bucket_ord;
mod proposal_confidence_bucket_partial_ord;
mod proposal_confidence_bucket_raw;
mod proposal_confirmation_source;
mod proposal_confirmation_source_raw;
mod proposal_generated_by_class;
mod proposal_generated_by_class_raw;
mod proposal_kind;
mod proposal_kind_raw;
mod proposal_target_object_type;
mod proposal_target_object_type_raw;
#[cfg(test)]
mod tests;

pub use self::compose_operational::compose_operational;
pub use self::proposal_confidence_bucket::ProposalConfidenceBucket;
pub use self::proposal_confirmation_source::ProposalConfirmationSource;
pub use self::proposal_generated_by_class::ProposalGeneratedByClass;
pub use self::proposal_kind::ProposalKind;
pub use self::proposal_target_object_type::ProposalTargetObjectType;
