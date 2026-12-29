import Foundation
import PersistenceKit

extension DerivationStore {
    /// Called exclusively with the row store from the existing guarded domain
    /// publication transaction. No second connection or transaction is opened.
    /// An accepted or retained result records this device's rank for it in
    /// `derivation_results.quality_rank`, which the receiver orders its
    /// survivors by when an accepted result disappears.
    public static func commit(_ prepared: PreparedDerivationAcceptance,
                              currentSource: DerivationSourceSnapshot,
                              rowStore: any RowStore) async throws -> DerivationDisposition {
        try await commit(prepared, currentSource: currentSource, rowStore: rowStore, replacing: nil)
    }

    /// `commit` for a result that re-derives a work key whose accepted result
    /// `invalidResultID` failed artifact validation (its `prepare` returned
    /// `.invalid`): while the pointer still names that result, the ranking
    /// tiers are skipped and this result replaces it, whatever the stored
    /// rank or result-ID order, because an invalid result can never be read.
    /// A pointer that names any other result is ranked as `commit` ranks it.
    /// The caller has proved the invalidity; result rows and parts are
    /// immutable, so it cannot change before this transaction. The lattice
    /// worker's re-score uses it.
    public static func commitReplacingInvalid(_ prepared: PreparedDerivationAcceptance,
                                              currentSource: DerivationSourceSnapshot,
                                              rowStore: any RowStore,
                                              invalidResultID: String) async throws -> DerivationDisposition {
        try await commit(prepared, currentSource: currentSource, rowStore: rowStore, replacing: invalidResultID)
    }

    private static func commit(_ prepared: PreparedDerivationAcceptance, currentSource: DerivationSourceSnapshot,
                               rowStore: any RowStore, replacing: String?) async throws -> DerivationDisposition {
        let disposition = try await select(prepared, currentSource: currentSource, rowStore: rowStore, replacing: replacing)
        if disposition == .accepted || disposition == .retained {
            _ = try await rowStore.update(table: "derivation_results",
                values: ["quality_rank": .int(Int64(prepared.qualityRank))],
                where: equals("derivation_results", "id", prepared.result.resultID))
        }
        return disposition
    }

    private static func select(_ prepared: PreparedDerivationAcceptance,
                               currentSource: DerivationSourceSnapshot,
                               rowStore: any RowStore, replacing: String?) async throws -> DerivationDisposition {
        let result = prepared.result
        if let disposition = sourceDisposition(result, currentSource) { return disposition }
        guard let persisted = try await readResult(id: result.resultID, in: rowStore), persisted == result else {
            return .invalid
        }
        let workDigest = try result.workKey.digest()
        let id = try acceptanceID(workDigest)
        if let current = try await row(table: "derivation_acceptance", id: id, in: rowStore) {
            guard let rank = integer(current, "quality_rank"), let selectedID = text(current, "result_id") else {
                throw DerivationStoreError.invalid("invalid acceptance pointer")
            }
            if selectedID == result.resultID { return .accepted }
            // A pointer whose result is gone (a discarded or retracted result
            // whose delete arrived by sync) selects nothing: this result
            // replaces it rather than being retained against a missing one.
            // So does a pointer naming the invalid result this one re-derives
            // (`commitReplacingInvalid`): no tier applies.
            let previous = replacing == selectedID ? nil : try await readResult(id: selectedID, in: rowStore)
            // Selection order: qualified rank, then complete over partial, then
            // this device's active recipe, then partial coverage, then the lower
            // result ID. With an active recipe set (the fact drain and the
            // receiver), a same-content replay of the same recipe is retained
            // before the partial and result-ID tiers. Without one (lattice and
            // qualification acceptance) the order is rank, completeness,
            // coverage, lower result ID.
            if previous != nil && rank > Int64(prepared.qualityRank) { return .retained }
            if let previous, rank == Int64(prepared.qualityRank) {
                let previousPartial = previous.outcome == .partial
                let currentPartial = result.outcome == .partial
                if !previousPartial && currentPartial { return .retained }
                let standing = activeRecipeStanding(selected: previous, challenger: result,
                                                    active: prepared.activeProviderRecipeID)
                // The active-recipe tier sits below completeness in both directions:
                // a held partial result never keeps out an equal-rank complete one.
                if standing == .selected && previousPartial == currentPartial { return .retained }
                if standing == .challenger && previousPartial == currentPartial {
                    // The active recipe's result replaces the other recipe's.
                } else if prepared.activeProviderRecipeID != nil, isReplay(result, of: previous) {
                    // Same recipe and content: the acceptance pointer is not written,
                    // whichever result ID is lower.
                    return .retained
                } else if previousPartial && currentPartial {
                    guard let currentBytes = prepared.artifacts["canonical-facts-v1"] else {
                        throw DerivationStoreError.invalid("missing partial payload")
                    }
                    let parts = try await rowStore.query(table: "derivation_result_parts",
                        where: equals("derivation_result_parts", "result_id", selectedID), orderBy: [], limit: nil, offset: nil)
                        .sorted { (integer($0, "part_index") ?? -1) < (integer($1, "part_index") ?? -1) }
                    var previousBytes = Data()
                    for part in parts where text(part, "artifact_id") == "canonical-facts-v1" {
                        guard let payload = blob(part, "payload") else { throw DerivationStoreError.invalid("missing accepted partial payload") }
                        previousBytes.append(payload)
                    }
                    if try partialFactRank(result, bytes: currentBytes) <= partialFactRank(previous, bytes: previousBytes) { return .retained }
                } else if !previousPartial && !currentPartial && selectedID < result.resultID {
                    return .retained
                }
            }
        }
        _ = try await rowStore.upsert(table: "derivation_acceptance", values: [
            "id": .text(id), "work_key_digest": .text(workDigest), "result_id": .text(result.resultID),
            "result_digest": .text(result.resultDigest), "source_revision_digest": .text(try result.workKey.sourceRevision.digest()),
            "quality_rank": .int(Int64(prepared.qualityRank)), "outcome": .text(result.outcome.rawValue)
        ], conflictColumns: ["id"])
        return .accepted
    }

    /// Which of two equal-rank results the active recipe favours.
    private enum ActiveRecipeStanding { case selected, challenger, neither }

    /// `.selected` / `.challenger` when exactly that result's `providerRecipeID`
    /// is `active`; `.neither` when there is no active recipe or both or
    /// neither result is the active recipe's.
    private static func activeRecipeStanding(selected: DerivationResult, challenger: DerivationResult,
                                             active: String?) -> ActiveRecipeStanding {
        guard let active else { return .neither }
        switch (selected.providerRecipeID == active, challenger.providerRecipeID == active) {
        case (true, false): return .selected
        case (false, true): return .challenger
        default: return .neither
        }
    }

    /// A replay: the same package, recipe, quality profile, outcome, coverage and
    /// artifact references (with their digests). Only the producer device and
    /// `createdAt`, and so the result ID, may differ.
    private static func isReplay(_ challenger: DerivationResult, of selected: DerivationResult) -> Bool {
        challenger.packageID == selected.packageID && challenger.providerRecipeID == selected.providerRecipeID
            && challenger.qualityProfileID == selected.qualityProfileID && challenger.outcome == selected.outcome
            && challenger.coverage == selected.coverage && challenger.artifactRefs == selected.artifactRefs
    }
}
