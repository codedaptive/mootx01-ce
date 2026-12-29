// AssociationRules.swift
//
// AssociationRules — the conscious "what co-occurs with what" recipe (Analytics).
// Recalls a set of drawers, projects each drawer's categorical facets (room,
// kind, channel, sensitivity) into a per-call label vocabulary, builds the
// co-occurrence matrix O from the recalled set, and surfaces SubstrateML's
// pairwise association-rule mining.
//
// Layer discipline (SPEC § 7 B-1/B-2, § 9 I-1/I-2): the recipe only sequences.
//   - Estate read: one `GLK.recall` call, through the passed handle and reads.
//   - Label projection: facets become canonical label strings. Label value =
//     the facet enum's Swift case name in lowercase camelCase (not the Rust
//     Debug name), identical in both ports; namespace `locus` (SPEC § 4.3 facets).
//   - MatrixO build: `MatrixO.applyRow` (SubstrateTypes). No arithmetic here.
//   - Rule mining: one `mineAssociationRules` call. The engine owns all metrics.
// Capability gate: `.associationRuleMining` is verified before any estate
// touch (spec B-5, I-3).
//
// === Packed-item mapping ===
//
// `mineAssociationRules` addresses matrix cells as `Item(field:UInt8, value:UInt8)`.
// Both `field` and `value` must be < 64 (the 6-bit `CooccurrenceKey` in
// SubstrateTypes' MatrixO), so each call builds its own label table:
//
//   1. Collect the distinct labels from all recalled drawers. Each drawer
//      contributes four: "kind:{caseName}", "channel:{caseName}",
//      "sensitivity:{caseName}", "room:{roomString}". Rooms are arbitrary strings.
//   2. Sort the labels and assign field indices 0..N-1. If N > 64, keep the
//      first 64 and set the output's `labelOverflow` flag. `value` is always 1,
//      because each label is a presence feature.
//   3. Build MatrixO: for each drawer, `applyRow(delta: 1, fieldValues:)` with
//      the drawer's label indices.
//   4. Mine with `activeRowCount = drawerCount`. Each rule's antecedent and
//      consequent `field` is a label index.
//   5. Relabel each `Item.field` back to its label string for the output.
//
// Overflow: labels past index 63 (sorted order) are dropped from any row that
// carries them. The cap keeps every field under MatrixO's precondition
// (field < 64). The result is deterministic within a call.
//
// Read-only (B-6): no write verb is issued.

import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

// MARK: - Recipe

/// Pairwise association-rule mining over a recalled drawer set.
public struct AssociationRules: Recipe {

    public struct Input: Sendable {
        /// The estate recall frame.
        public let frame: RecallFrame
        /// Minimum-metric gates for rule emission.
        public let thresholds: MiningThresholds
        public let now: Date

        /// An input whose recall runs at `now`, the caller's instant.
        public init(frame: RecallFrame, thresholds: MiningThresholds, now: Date) {
            self.frame = frame
            self.thresholds = thresholds
            self.now = now
        }
    }

    public struct Output: Sendable {
        /// Mined rules with string-relabeled antecedents and consequents,
        /// in ascending packed `(antecedent, consequent)` label-index order
        /// (deterministic within a call).
        public let rules: [AssociationRuleResult]
        /// Number of drawers the matrix was built from.
        public let drawerCount: Int
        /// True if the unique label count exceeded 64 and was capped.
        /// Labels with index >= 64 (sorted order) were silently dropped.
        public let labelOverflow: Bool

        public init(rules: [AssociationRuleResult], drawerCount: Int, labelOverflow: Bool) {
            self.rules = rules
            self.drawerCount = drawerCount
            self.labelOverflow = labelOverflow
        }
    }

    public init() {}

    public let name = "association_rules"
    public let version = "1.0.0"
    public let description =
        "Recall a frame, project each drawer's categorical facets into a co-occurrence matrix, and mine pairwise association rules."

    /// Requires the `associationRuleMining` capability gate (spec I-3).
    /// The engine itself (`mineAssociationRules`) lives in SubstrateML.
    public let requiredCapabilities: [NeuronKitCapability] = [.associationRuleMining]

    /// Gate capabilities and mine association rules from the estate.
    public func run(
        input: Input,
        estate: EstateHandle,
        kit: GeniusLocusKit
    ) async throws -> Output {
        try await run(input: input, estate: estate, reads: kit)
    }
}
