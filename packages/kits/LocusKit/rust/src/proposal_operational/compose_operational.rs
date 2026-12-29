use super::{
    ProposalConfidenceBucket, ProposalGeneratedByClass, ProposalKind, ProposalTargetObjectType,
};
use substrate_kernel::bit_field;

/// Compose a proposal `operational_bitmap` from its four typed axes per
/// cookbook §2.4 (kind 0–5, target object type 6–11, generated-by class
/// 18–23, confidence bucket 24–29; confirmation source 12–17 is left at its
/// zero case `Human` until a confirmation step runs). Field placement goes
/// through the conformance-gated `bit_field::write_field` primitive, never
/// hand-rolled shift/mask math. Used by the autonomic daemon sinks to stamp
/// genuine provenance on the proposals they emit.
pub fn compose_operational(
    kind: ProposalKind,
    target_object_type: ProposalTargetObjectType,
    generated_by: ProposalGeneratedByClass,
    confidence: ProposalConfidenceBucket,
) -> i64 {
    let mut bits: i64 = 0;
    bits = bit_field::write_field(kind.raw_value(), bits, 0, 6);
    bits = bit_field::write_field(target_object_type.raw_value(), bits, 6, 6);
    bits = bit_field::write_field(generated_by.raw_value(), bits, 18, 6);
    bits = bit_field::write_field(confidence.raw_value(), bits, 24, 6);
    bits
}
