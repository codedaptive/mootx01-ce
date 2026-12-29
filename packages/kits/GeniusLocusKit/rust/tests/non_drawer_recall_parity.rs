// non_drawer_recall_parity.rs — round-trip conformance for the non-drawer recall surfaces.
//
// Covers recall_proposals, recall_associations, and recall_learned_references.
// Each surface is exercised write-then-read, matching the pattern of the Swift
// KGFactVerbTests and VerbSurfaceTests. The authority for field semantics is
// Verbs/GeniusLocusKit+recallProposals.swift, +recallAssociations.swift and
// +recallLearnedReferences.swift.
//
// B-10a posture: none of these recall methods set trace_limit — they route
// through the internal read path, so no recall-trace rows
// are written. This mirrors Swift where these surfaces read-through without
// touching RecallTraceStore.
//
// recall_learned_references: the `learn` write path is live — it derives the
// reference's genuine lattice anchor from its SourceCatalogEntry and persists
// it. Tests verify: empty on fresh estate, stale handle raises EstateNotOpen,
// and a learn→recall round-trip returns the genuine reference.

mod associations;
mod learned_references;
mod proposals;
mod support;
