// GeniusLocusKit+conceptImplications.swift
//
// The bounded D-G canonical basis over an estate's audit log; the pipeline is
// described in GeniusLocusKit+mineFormalConcepts.swift.

import Foundation
import MootProductIdentity
import OSLog
import SubstrateML
import SubstrateTypes

public extension GeniusLocusKit {

    // MARK: Canonical implications (D-G canonical basis)

    /// Derive the bounded Duquenne–Guigues canonical basis from the estate's
    /// audit log.
    ///
    /// Mines the same `FormalContext` used by `mineFormalConcepts` — the
    /// estate's current audit log converted to `RowAttributeView` rows —
    /// and delegates to `ConceptImplications.conceptImplications`. Every
    /// emitted implication is sound: every audit-log row that carries all
    /// attributes in `premise` also carries all attributes in `conclusion`.
    ///
    /// Returns an empty basis — not an error — when the audit log contains
    /// no entries.
    ///
    /// - Parameters:
    ///   - estate: handle for the target estate.
    ///   - miner: configured `BoundedConceptMiner` used to materialise the
    ///     `FormalContext` (its `mine` result is passed to the implication
    ///     engine for context; the engine uses the full `FormalContext`
    ///     for closure operations).
    ///   - maxImplications: hard cap on the number of emitted implications.
    ///     Set to `Int.max` for uncapped enumeration. When the cap triggers,
    ///     `isTruncated == true` in the returned value.
    ///   - maxPremiseSize: maximum premise size to emit. Pseudo-intents with
    ///     `|premise| > maxPremiseSize` are skipped silently; this does not
    ///     set `isTruncated`.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` when the estate is not
    ///   in the registry; any error from `currentAuditLog`.
    /// - Returns: bounded D-G canonical basis with `isTruncated` flag.
    func conceptImplications(
        estate: EstateHandle,
        miner: BoundedConceptMiner,
        maxImplications: Int,
        maxPremiseSize: Int
    ) async throws -> ConceptImplications {
        let rows = try await auditRows(for: estate)
        guard !rows.isEmpty else {
            return ConceptImplications(implications: [], isTruncated: false)
        }
        let context = FormalContext.from(rowAttributeViews: rows)
        let concepts = miner.mine(context: context)
        return ConceptImplications.conceptImplications(
            over: concepts,
            context: context,
            maxImplications: maxImplications,
            maxPremiseSize: maxPremiseSize
        )
    }
}
