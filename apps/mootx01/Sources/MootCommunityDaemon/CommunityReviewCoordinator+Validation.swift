// CommunityReviewCoordinator+Validation.swift
// Validating review action ids and duplicate group choices against the regenerated session.

import Foundation
import LocusKit

extension CommunityReviewCoordinator {

    // MARK: - Validation helpers

    /// True if the given actionID is a valid action for the given session.
    ///
    /// Validity is checked by re-deriving the action ID for each drawer the
    /// session offers actions for (`CommunityReviewEngine.offeredActionDrawers`,
    /// the same drawers generation uses) with the SAME formula as
    /// CommunityReviewEngine: deriveID("action", sessionID lowercased, drawer.id).
    /// The lowercase session ID must match the engine's derivation.
    func isValidAction(actionID: UUID, sessionID: UUID, drawers: [Drawer]) -> Bool {
        let actionIDStr = actionID.uuidString.lowercased()
        // CANONICAL UUID FORMAT: lowercase matches the engine's derivation and the
        // Python vector toolchain (Python's str(uuid) is lowercase).
        let sessionIDForDerivation = sessionID.uuidString.lowercased()
        return CommunityReviewEngine.offeredActionDrawers(drawers).contains { drawer in
            let derived = CommunityReviewEngine.deriveID("action", sessionIDForDerivation, drawer.id)
            return derived.uuidString.lowercased() == actionIDStr
        }
    }

    /// Regenerate the session and find the duplicate group + choice index matching
    /// the given groupID and choiceID.
    ///
    /// Returns `(group, choiceIndex)` on success, `nil` on any validation failure.
    ///
    /// Group IDs are derived from the session UUID + drawer IDs at generation time.
    /// To validate them we must regenerate the session using the SAME `generatedAt`
    /// timestamp stored in `persisted.generatedAt`. Using a substitute timestamp
    /// produces a different session UUID → different group IDs → incorrect refusals.
    ///
    /// `choiceIndex` is 0 for "Keep the newer record and archive the older one." and
    /// 1 for "Merge content into the newer record and archive the older one."
    func findValidatedDuplicateGroup(
        groupID: UUID,
        choiceID: UUID,
        drawers: [Drawer],
        persisted: PersistedSession
    ) -> (group: DuplicateGroup, choiceIndex: Int)? {
        let groupIDStr = groupID.uuidString.lowercased()
        let choiceIDStr = choiceID.uuidString.lowercased()

        // Parse the stored generatedAt back to a Date. If this fails, conservatively
        // refuse — we cannot reconstruct the original session ID without the timestamp.
        let fmt = ISO8601DateFormatter()
        fmt.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        guard let generatedAt = fmt.date(from: persisted.generatedAt),
              let kind = ReviewKind(rawValue: persisted.kind) else { return nil }

        // Regenerate the session using the original inputs.
        // The engine is deterministic: same (kind, drawers, generatedAt) → same session UUID
        // → same group IDs and choice IDs.
        let session = CommunityReviewEngine.generateSession(
            kind: kind,
            drawers: drawers,
            now: generatedAt,
            appliedActionIDs: [],
            reversedActionIDs: [],
            completionStatus: .inProgress
        )

        // Find the group.
        guard let group = session.duplicateGroups.first(where: {
            $0.id.uuidString.lowercased() == groupIDStr
        }) else { return nil }

        // Find the choice and return its index (0 = keep-newer, 1 = merge-then-archive).
        guard let choiceIdx = group.choices.firstIndex(where: {
            $0.id.uuidString.lowercased() == choiceIDStr
        }) else { return nil }

        return (group, choiceIdx)
    }
}
