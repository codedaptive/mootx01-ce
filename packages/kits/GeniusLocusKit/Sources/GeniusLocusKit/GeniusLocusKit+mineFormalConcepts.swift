// GeniusLocusKit+mineFormalConcepts.swift
//
// Wires bounded Formal Concept Analysis, cover-delta computation, and
// D-G canonical basis implications to live GeniusLocusKit estates.
//
// Three entry points:
//
//   mineFormalConcepts(estate:miner:)
//     Reads the estate's current audit log via `currentAuditLog(in:)`,
//     converts each entry to `RowAuditEntry`, builds `RowAttributeView`
//     rows, materialises a `FormalContext`, and delegates to the
//     provided `BoundedConceptMiner`. Returns `[FormalConcept]`.
//
//   formalConceptCoverDeltas(estate:miner:)
//     Same pipeline as above; additionally calls
//     `ConceptCoverDeltas.covering(concepts:)` over the mined concepts
//     and returns the cover-delta set.
//
//   conceptImplications(estate:miner:maxImplications:maxPremiseSize:)
//     Same pipeline as mineFormalConcepts; additionally calls
//     `ConceptImplications.conceptImplications(over:context:maxImplications:
//     maxPremiseSize:)` over the materialised context to derive the bounded
//     D-G canonical basis. Every emitted implication is sound.
//
// This file holds mineFormalConcepts; formalConceptCoverDeltas and
// conceptImplications sit in GeniusLocusKit+formalConceptCoverDeltas.swift and
// GeniusLocusKit+conceptImplications.swift, and the shared audit-row read in
// GeniusLocusKit+auditRows.swift.
//
// The cover deltas `formalConceptCoverDeltas` produces are a structural lens over the emitted
// concept set — they do not assert that every row carrying lowerIntent
// also carries addedAttributes. See SUBSTRATEML_SPEC.md for the
// full contract. For sound logical implications, use `conceptImplications`.
//
// Extension pattern: `public extension GeniusLocusKit` places these
// methods in the same module as the actor, giving access to
// `internal func currentAuditLog(in:)`.

import Foundation
import SubstrateML
import SubstrateTypes

// MARK: - Public FCA surface

public extension GeniusLocusKit {

    // MARK: Bounded concept mining

    /// Mine bounded formal concepts from the estate's audit log.
    ///
    /// Reads the current audit log via `currentAuditLog(in:)`, converts
    /// each entry to a `RowAuditEntry`, builds `RowAttributeView` rows,
    /// materialises a `FormalContext`, and delegates to `miner`.
    ///
    /// Returns an empty array — not an error — when the audit log
    /// contains no entries (a fresh estate is silent, not broken).
    ///
    /// - Parameters:
    ///   - estate: handle for the target estate.
    ///   - miner: configured `BoundedConceptMiner` (bounds, seed mode).
    /// - Throws: `GeniusLocusKitError.estateNotOpen` when the estate
    ///   is not in the registry; any error from `currentAuditLog`.
    /// - Returns: concepts sorted by support descending, intent size
    ///   ascending, then lexicographic intent — the SubstrateML
    ///   emission order.
    func mineFormalConcepts(
        estate: EstateHandle,
        miner: BoundedConceptMiner
    ) async throws -> [FormalConcept] {
        let rows = try await auditRows(for: estate)
        guard !rows.isEmpty else { return [] }
        let context = FormalContext.from(rowAttributeViews: rows)
        return miner.mine(context: context)
    }
}
