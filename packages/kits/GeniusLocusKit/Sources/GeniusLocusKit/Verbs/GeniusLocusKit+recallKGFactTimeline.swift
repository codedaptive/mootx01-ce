import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    // MARK: - recallKGFactTimeline

    /// Recall ALL kg-fact rows from the estate — active and retired — in
    /// chronological order, suitable for powering the `moot_fact_timeline` tool.
    ///
    /// Unlike `recallKGFacts`, which admits only declared Cluster-A states,
    /// this method reads every row that was ever filed, including facts
    /// in `withdrawn`, `expired`, `decayed`, `superseded`, `rejected`, and
    /// `tombstoned` states.  The full lifecycle history lets callers trace how
    /// structured knowledge in the estate evolved over time.
    ///
    /// Optional `entity` filter: when non-nil, only facts whose `subject` or
    /// `object` contains the given string (case-insensitive) are returned.
    /// Matching is done in Swift after the SQL fetch — entity vocabulary is
    /// free-form and no SQL index covers substring containment.
    ///
    /// Delegates to `Estate.allKGFactsIncludingRetired`.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func recallKGFactTimeline(
        _ handle: EstateHandle,
        entity: String? = nil
    ) async throws -> [KGFact] {
        let estate = try estate(for: handle)
        try requireMountedForRead(handle)
        var facts = try await estate.allKGFactsIncludingRetired()
        if let entity = entity, !entity.isEmpty {
            let lower = entity.lowercased()
            facts = facts.filter {
                $0.subject.lowercased().contains(lower) ||
                $0.object.lowercased().contains(lower)
            }
        }
        return facts
    }
}
