// GeniusLocusKit+formalConceptCoverDeltas.swift
//
// Cover deltas over an estate's mined formal concepts; the pipeline is described
// in GeniusLocusKit+mineFormalConcepts.swift.

import Foundation
import MootProductIdentity
import OSLog
import SubstrateML
import SubstrateTypes

public extension GeniusLocusKit {

    // MARK: Cover deltas

    /// Derive cover deltas from the estate's audit log using the
    /// provided `BoundedConceptMiner`.
    ///
    /// Mines bounded formal concepts (same pipeline as
    /// `mineFormalConcepts(estate:miner:)`) then applies
    /// `ConceptCoverDeltas.covering(concepts:)` to derive the cover-
    /// delta set over the emitted concept set.
    ///
    /// Cover deltas are a structural lens — they do not assert that
    /// every row carrying `lowerIntent` also carries `addedAttributes`.
    /// See SUBSTRATEML_SPEC.md for the full contract.
    ///
    /// - Parameters:
    ///   - estate: handle for the target estate.
    ///   - miner: configured `BoundedConceptMiner` (bounds, seed mode).
    /// - Throws: `GeniusLocusKitError.estateNotOpen` when the estate
    ///   is not in the registry; any error from `currentAuditLog`.
    /// - Returns: cover deltas over the mined concept set.
    func formalConceptCoverDeltas(
        estate: EstateHandle,
        miner: BoundedConceptMiner
    ) async throws -> ConceptCoverDeltas {
        let rows = try await auditRows(for: estate)
        guard !rows.isEmpty else { return ConceptCoverDeltas(coverDeltas: []) }
        let context = FormalContext.from(rowAttributeViews: rows)
        let concepts = miner.mine(context: context)
        return ConceptCoverDeltas.covering(concepts: concepts)
    }
}
