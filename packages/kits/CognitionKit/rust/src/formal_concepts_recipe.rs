//! FormalConcepts: the recipe that answers "what clusters are hidden in my estate" (Analytics).
//!
//! Recalls a set of drawers, builds a `FormalContext` where each drawer
//! is one row and its categorical facets are its attributes, and surfaces
//! SubstrateML's `BoundedConceptMiner`.
//!
//! Layer discipline (SPEC § 7 B-1/B-2, § 9 I-1/I-2): the recipe only SEQUENCES.
//!   - Estate read: one `coord.recall` call.
//!   - Context build: one row per recalled drawer. The drawer's discovery
//!     spine and filing tiebreakers become `FormalAttribute`s with namespace
//!     "locus", key = axis name, value = the facet enum's Swift case name in
//!     lowercase camelCase, not the Rust Debug name (identical in both ports;
//!     facet set in SPEC § 4.3).
//!   - Concept mining: one `BoundedConceptMiner::mine` call. The engine owns
//!     all closure, dedup, and ordering logic.
//!
//! Discovery spine: the context is built so concepts emerge from about-ness
//! and provenance, not from the authored taxonomy. The spine attributes are
//! trust (provenance), the lattice anchors udc/qid (about-ness), and
//! sensitivity (access posture). The filing facets (kind/channel/room) are
//! secondary tiebreakers: they can refine a concept but do not define one.
//!
//! Drawer to FormalContext mapping:
//!   Each drawer is one row; its attributes are:
//!     FormalAttribute { namespace:"locus", key:"trust",       value:{caseName} }
//!     FormalAttribute { namespace:"locus", key:"sensitivity", value:{caseName} }
//!     FormalAttribute { namespace:"locus", key:"kind",        value:{caseName} }
//!     FormalAttribute { namespace:"locus", key:"channel",     value:{caseName} }
//!     FormalAttribute { namespace:"locus", key:"room",        value:{parentNodeId} }
//!     FormalAttribute { namespace:"locus", key:"udc",         value:{udcCode} }   // only when non-empty
//!     FormalAttribute { namespace:"locus", key:"qid",         value:{wikidataQid} } // only when non-nil/non-empty
//!   Values are lowercase camelCase case names, not the Rust Debug form.
//!
//! Anchor-omission (load-bearing): an absent anchor is OMITTED, never emitted
//! as an empty attribute. `udc_code == ""` contributes no `udc`; a `None`
//! `wikidata_qid` contributes no `qid`. Emitting `udc=` / `qid=` for
//! unanchored drawers would fuse every unanchored drawer into one spurious
//! shared concept, the opposite of discovery.
//!
//! Output relabeling: engine row indices are mapped back to drawer IDs.
//! Intent attributes are projected to "{namespace}.{key}={value}" strings
//! (e.g. "locus.kind=prose").
//!
//! Read-only: no write verb. Capability gate: `FormalConceptAnalysis`.

mod concept_caps;
mod formal_concept_result;
mod formal_concepts_output;
mod formal_concepts_receipt;
mod run_formal_concepts;
mod run_formal_concepts_receipt;

pub use formal_concept_result::FormalConceptResult;
pub use formal_concepts_output::FormalConceptsOutput;
pub use formal_concepts_receipt::FormalConceptsReceipt;
pub use run_formal_concepts::run_formal_concepts;
pub use run_formal_concepts_receipt::run_formal_concepts_receipt;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
