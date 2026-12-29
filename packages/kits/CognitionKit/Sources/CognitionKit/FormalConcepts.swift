// FormalConcepts.swift
//
// FormalConcepts: the conscious "what clusters are hidden in my estate"
// recipe (Analytics). Recalls a set of drawers, builds a FormalContext
// where each drawer is one row and its categorical facets are its
// attributes, and surfaces SubstrateML's BoundedConceptMiner.
//
// Layer discipline (SPEC § 7 B-1/B-2, § 9 I-1/I-2): the recipe only SEQUENCES.
//   - Estate read: one `GLK.recall` call.
//   - Context build: one row per recalled drawer. The drawer's discovery
//     spine and filing tiebreakers become `FormalAttribute` triples with
//     namespace "locus", key = axis name, value = the canonical lowercase
//     Swift case name. Label value = the facet enum's Swift case name in
//     lowercase camelCase (not the Rust Debug name), identical in both ports;
//     namespace `locus` (SPEC § 4.3 facets).
//   - Concept mining: one `BoundedConceptMiner.mine` call. The engine owns
//     all closure, dedup, and ordering logic.
// Capability gate: `.formalConceptAnalysis` is verified before any estate
// touch (SPEC B-5, I-3).
//
// Discovery spine: concepts emerge from about-ness and provenance, not from
// the authored taxonomy. The spine attributes are trust (provenance), the
// lattice anchors udc and qid (about-ness: where the drawer sits in knowledge
// space), and sensitivity (access posture). The filing facets (kind, channel,
// room) are secondary tiebreakers. They can refine a concept but do not define one.
//
// Drawer → FormalContext mapping:
//   Each drawer is one row of the FormalContext. Row ordering matches the
//   recall ordering. The drawer's attributes are:
//     FormalAttribute(namespace:"locus", key:"trust",       value:{caseName})
//     FormalAttribute(namespace:"locus", key:"sensitivity", value:{caseName})
//     FormalAttribute(namespace:"locus", key:"kind",        value:{caseName})
//     FormalAttribute(namespace:"locus", key:"channel",     value:{caseName})
//     FormalAttribute(namespace:"locus", key:"room",        value:{roomString})
//     FormalAttribute(namespace:"locus", key:"udc",         value:{udcCode})   // only when non-empty
//     FormalAttribute(namespace:"locus", key:"qid",         value:{wikidataQID}) // only when non-nil/non-empty
//   The `caseName` is the lowercase camelCase Swift case name (the label
//   vocabulary: case-name rule above; SPEC § 4.3 facets).
//
// Anchor omission (load-bearing): an absent anchor is OMITTED, never emitted
// as an empty attribute. A drawer with `udcCode == ""` contributes no `udc`.
// A drawer with `wikidataQID == nil` contributes no `qid`. Emitting `udc=` or
// `qid=` for unanchored drawers would fuse every unanchored drawer into one
// spurious shared concept, which is the opposite of discovery.
//
// Output relabeling: FormalConcept.extent is a [FormalContext.RowID], a
// 0-based row index. The output maps these back to drawer IDs through the
// recall-order index.
//
// Read-only (B-6): no write verb is issued.

import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML

// MARK: - Recipe

/// Bounded formal concept analysis over a recalled drawer set.
public struct FormalConcepts: Recipe {

    public struct Output: Sendable {
        /// Mined concepts with drawer-ID extents, sorted by support
        /// descending (then intent size ascending, then lexicographic
        /// intent, matching `BoundedConceptMiner`'s output order).
        public let concepts: [FormalConceptResult]
        /// Number of drawers the context is built from.
        public let drawerCount: Int
        /// Cover deltas over the mined concept set: a structural lens on how
        /// concepts relate. Not a sound implication basis. A cover delta does
        /// not assert that every row carrying `lowerIntent` also carries
        /// `addedAttributes` (see SUBSTRATEML_SPEC). Empty when fewer than two
        /// concepts are found or when the mined concepts have no cover relations.
        public let coverDeltas: ConceptCoverDeltas
        /// Bounded D-G canonical basis: sound logical implications over the
        /// recalled drawer context. Every implication holds: any drawer carrying
        /// all attributes in `premise` also carries all attributes in `conclusion`.
        /// `isTruncated` is true when `maxImplications` terminated enumeration
        /// early.
        public let implications: ConceptImplications

        public init(
            concepts: [FormalConceptResult],
            drawerCount: Int,
            coverDeltas: ConceptCoverDeltas = ConceptCoverDeltas(coverDeltas: []),
            implications: ConceptImplications = ConceptImplications(implications: [], isTruncated: false)
        ) {
            self.concepts = concepts
            self.drawerCount = drawerCount
            self.coverDeltas = coverDeltas
            self.implications = implications
        }
    }

    public init() {}

    public let name = "formal_concepts"
    public let version = "1.0.0"
    public let description =
        "Recall a frame, build a formal context whose attributes are each drawer's trust, lattice anchors, sensitivity, and filing facets, mine bounded formal concepts — emergent provenance and about-ness clusters — derive cover deltas (structural lens over the concept order) over the mined concept set, and compute the bounded Duquenne–Guigues canonical basis of sound logical implications."

    /// Requires the `formalConceptAnalysis` NeuronKit surface (SPEC I-3).
    public let requiredCapabilities: [NeuronKitCapability] = [.formalConceptAnalysis]

    /// Gate capabilities, recall drawers, and mine bounded formal concepts.
    public func run(
        input: Input,
        estate: EstateHandle,
        kit: GeniusLocusKit
    ) async throws -> Output {
        try await run(input: input, estate: estate, reads: kit)
    }
}
