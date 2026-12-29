//! Knowledge-graph fact struct.
//!
//! Per `docs/reference/GENIUSLOCUS_ARCHITECTURE_SPEC.md` § 4.1.
//!
//! `KGFact` is the first-class noun for rung 1.5 of the substrate: a
//! subject-predicate-object triple distilled from a verbatim drawer,
//! retaining a backreference to the source drawer so the fact's
//! provenance is always recoverable.
//!
//! Three Int64 bitmap columns carry the operational axes, and a fourth,
//! `template_bitmap`, records the templates that produced the fact:
//!
//! - `adjective_bitmap` — state, trust, sensitivity, exportability per
//!   § 5.5. Accessors live in `kg_fact/kg_fact_adjective_accessors.rs`;
//!   `KGFact` reuses the same encoding so a fact and its source drawer
//!   can be filtered by the same retrieval-layer predicates.
//! - `operational_bitmap` — extractor class, assertion kind,
//!   specificity, confidence band, and the canonical flag per § 5.6.
//!   See `kg_fact_operational/` for the four enums and the
//!   computed accessors.
//! - `provenance_bitmap` — source type, confirmation, confidence,
//!   channel, sensitivity per `the packed provenance layout`.
//!   Carried verbatim from the source drawer's provenance at extraction
//!   time.
//! - `template_bitmap` — one permanent bit per template, bits 0–62
//!   (ADR-037, schema v22). The template-to-bit table lives in the
//!   template library, not here.
//!
//! All four bitmaps default to `0` so callers extracting facts without
//! operational metadata get the safe baseline (extractor `Manual`,
//! assertion `Asserted`, specificity `General`, confidence `Unknown`,
//! non-canonical).

use crate::adjectives::{AdjectiveExportability, AdjectiveSensitivity, State, Trust};
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical Swift and
// Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need a SimHash, Hamming distance, OR-reduce, Fingerprint256 op,
// HammingNN top-K, HLC tick, MatrixDecay, audit-
// log fold, Bradley-Terry update, NMF, FFT, eigenvalue centrality,
// or any other substrate primitive, it's already in substrate-types,
// substrate-kernel, or substrate-ml. The write gate, `audit_gate::admit`,
// lives in substrate-lib (`substrate_lib::audit_gate`).
// See packages/libs/Substrate{Types,Kernel,ML,Lib}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
use substrate_kernel::bit_field;

mod kg_fact_origin;
mod kg_fact_extraction_metadata;
mod kg_fact_extraction_metadata_default_impl;
mod kg_fact_struct;
mod kg_fact_construction;
mod kg_fact_template_bits;
mod kg_fact_adjective_accessors;

pub use kg_fact_origin::KGFactOrigin;
pub use kg_fact_extraction_metadata::KGFactExtractionMetadata;
pub use kg_fact_struct::KGFact;

#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests;
