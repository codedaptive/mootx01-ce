import Foundation
import AriaMCPWire
import GeniusLocusKit
import LocusKit
import ServingLib

/// The learned filing route is review-only until a caller names the exact
/// accepted result and source revision. It never stamps the deterministic FDC
/// recalculation floor. Selections go only with an apply: a dry run that
/// carries any is refused before anything is read.
extension AriaV2GeniusLocusDataMobilityAuthority {
    func reclassifyScoredFDC(apply: Bool, limit: Int?,
                             selections: [LatticeApplyRequest]) async throws -> AriaV2DataMobilityOutcome {
        // A dry run is a read that ignores selections, so it refuses any
        // rather than take them silently.
        guard apply || selections.isEmpty else {
            throw AriaV2DataMobilityLower.Failure.refusal(.init(
                code: "invalid_scored_selection",
                message: "A dry run takes no selections; send selections only with apply: true.",
                retryable: false))
        }
        // An apply's reply joins its changes to the selections by source id
        // alone, so one source may be selected only once.
        guard !apply || Set(selections.map(\.sourceID)).count == selections.count else {
            throw AriaV2DataMobilityLower.Failure.refusal(.init(
                code: "invalid_scored_selection",
                message: "Apply may select each source once; a source was named under two results.",
                retryable: false))
        }
        let drawers = try await kit.allDrawers(in: handle).filter {
            $0.tombstonedAt == nil && !$0.isKnewPast && !$0.isTerminal
                && $0.contentKind != .dataset
                && $0.adjectiveSensitivity.rawValue <= maximumSensitivity.rawValue
        }
        guard limit.map({ (1...500).contains($0) }) ?? true else {
            throw AriaV2DataMobilityLower.Failure.refusal(.init(
                code: "invalid_scored_limit", message: "Scorer review limit must be at most 500.", retryable: false))
        }
        // Under a live grant a restricted or secret drawer is audited before it
        // is taken, and one whose audit fails is skipped, so the limit counts
        // served drawers and no drawer after it is audited.
        var gate = ReadUnderGrantReadGate(estateID: handle.estateUUID, grantID: grantID, live: grantLive)
        let visible = await gate.admit(drawers, upTo: limit ?? 500,
                                       write: ReadUnderGrantWriter(kit: kit, handle: handle, now: now).write)
        let ids = Set(visible.map(\.id))
        guard !apply || (!selections.isEmpty && selections.count <= 25
            && selections.allSatisfy({ ids.contains($0.sourceID) })) else {
            throw AriaV2DataMobilityLower.Failure.refusal(.init(
                code: "invalid_scored_selection",
                message: "Apply requires explicit visible result and source revision selections.",
                retryable: false))
        }
        let suggestions = try await kit.reviewActiveLatticeScores(handle, sourceIDs: visible.map(\.id))
        let selected = Set(selections.map { $0.sourceID + "\n" + $0.resultID
            + "\n" + $0.expectedSourceRevisionDigest })
        let reviewed = suggestions.filter { !apply || selected.contains($0.sourceID + "\n"
            + $0.resultID + "\n" + $0.sourceRevisionDigest) }
        let receipts = apply ? try await kit.applyActiveLatticeScores(handle,
            requests: selections, actorID: serverIdentity, now: now) : []
        let applied = receipts.filter { if case .applied = $0.disposition { return true }; return false }.count
        let changes: [JSONValue] = reviewed.prefix(25).map { suggestion in
            .object([
                "id": .string(suggestion.sourceID),
                "old_code": .string(suggestion.currentCode),
                "new_code": .string(suggestion.suggestedCode),
                "result_id": .string(suggestion.resultID),
                "source_revision_digest": .string(suggestion.sourceRevisionDigest),
                "raw_score": .double(suggestion.rawScore),
                "package_id": .string(suggestion.packageID),
                "policy_profile_id": .string(suggestion.policyProfileID),
            ])
        }
        let data: [String: JSONValue] = [
            "applied": .bool(apply), "mode": .string("scorer"),
            "estate_id": .string(selectedEstateID.uuidString.lowercased()),
            "fdc_data_version": .string("learned-fdc-v1"),
            "fdc_recalculation_version": .string("learned-fdc-v1"),
            "scanned": .integer(Int64(visible.count)),
            "unchanged": .integer(0), "empty_content": .integer(0),
            "candidates": .integer(Int64(reviewed.count)),
            "updated": .integer(Int64(applied)),
            "would_update": .integer(Int64(apply ? 0 : reviewed.count)),
            "unclassified_after": .integer(0),
            "skipped_non_candidate_changes": .integer(Int64(receipts.count - applied)),
            "floor_stamp": .string("skipped: learned scorer does not set deterministic floor"),
            "changes": .array(changes),
            "changes_omitted": .integer(Int64(max(0, reviewed.count - changes.count))),
        ]
        return .init(data: .object(data))
    }
}
