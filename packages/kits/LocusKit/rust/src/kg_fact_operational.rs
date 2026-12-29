//! KGFact operational value types.
//!
//! Per `docs/reference/GENIUSLOCUS_ARCHITECTURE_SPEC.md` § 5.6.
//!
//! Four typed axes plus three flags describe how a fact was extracted, which judge decided it,
//! how strongly it is asserted and whether the user has reviewed it. They pack into the low 14 bits
//! and bits 15-16 of `KGFact::operational_bitmap`; bit 14 is the derived fact-vector index signal,
//! and bits 17-36 hold the fact's filed-access floor (bit 36 its per-field mark):
//!
//! ```text
//! bits 0–3   KGExtractorClass   (contiguous, 6 cases at raw 0..5)
//! bits 4–6   KGAssertionKind    (contiguous, 4 cases at raw 0..3)
//! bits 7–9   KGSpecificity      (scale-gapped, raws 0/2/4/6)
//! bits 10–12 KGConfidenceBand   (scale-gapped, raws 0/1/2/4/6)
//! bit  13    is_canonical       (1 bit, exclusive)
//! bit  14    fact_vectors_indexed (derived signal, written outside the gate)
//! bit  15    is_provisional     (1 bit; contract 2.0.0 C17)
//! bit  16    is_judged_by_jev    (1 bit; 1 = the Jev judge decided it, 0 = the local judge or none)
//! bit  17    access_floor_recorded (1 bit; 1 = bits 18-35 hold the fact's filed-access floor)
//! bits 18–35 access_floor       (18 bits: sensitivity 18-23, exportability 24-29, trust 30-35;
//!                               a field with no floor holds its laxest value: 0, public 32, 0)
//! bit  36    access_floor_per_field (1 bit; 1 = floor final, treated per field; never re-derived;
//!                               recorded per field or conservatively marked whole by upgrade
//!                               when sourceDrawerID is empty or names no drawer row;
//!                               0 with bit 17 set = recorded whole: upgrade re-derives once
//!                               when a source is held; with no source held it only sets this bit,
//!                               keeping the fields as stored)
//! bits 37–62 reserved; bit 63 is never assigned (sign bit)
//! ```
//!
//! ASSIGNED BITS — never change a value, never reuse a position. Next free: 37.
//!
//! Named-enum accessors decode each axis from a single i64 column with
//! a safe fallback to the zero case for unrecognised raw values
//! (including the intentional scale-gap sentinels — raws 1, 3, 5 for
//! specificity; raws 3, 5 for confidence band).

use crate::kg_fact::KGFact;
use std::cmp::Ordering;
// ─────────────────────────────────────────────────────────────────
// The substrate publishes conformance-gated implementations of its math primitives, listed in
// docs/engineering/HARNESS_REFERENCE.md. Do not reimplement one here. SimHash, Hamming distance,
// OR-reduce, Fingerprint256 ops, HammingNN top-K, HLC tick, MatrixDecay,
// audit-log fold, Bradley-Terry, NMF, FFT, eigenvalue centrality and every other primitive live in
// substrate-types, substrate-kernel or substrate-ml. The write gate, `audit_gate::admit`, lives in
// substrate-lib (`substrate_lib::audit_gate`). See packages/libs/Substrate{Types,Kernel,ML,Lib}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
use substrate_kernel::bit_field;

mod kg_extractor_class;
mod kg_extractor_class_inherent;
mod kg_assertion_kind;
mod kg_assertion_kind_inherent;
mod kg_assertion_kind_serialize_impl;
mod kg_assertion_kind_deserialize_impl;
mod kg_specificity;
mod kg_specificity_inherent;
mod kg_specificity_partial_ord_impl;
mod kg_specificity_ord_impl;
mod kg_confidence_band;
mod kg_confidence_band_inherent;
mod kg_confidence_band_partial_ord_impl;
mod kg_confidence_band_ord_impl;
mod kg_fact_operational_accessors;
mod kg_fact_access_floor;
mod kg_fact_is_provisional;

pub use kg_extractor_class::KGExtractorClass;
pub use kg_assertion_kind::KGAssertionKind;
pub use kg_specificity::KGSpecificity;
pub use kg_confidence_band::KGConfidenceBand;

#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests;
