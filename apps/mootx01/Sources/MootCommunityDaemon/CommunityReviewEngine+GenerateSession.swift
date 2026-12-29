// CommunityReviewEngine+GenerateSession.swift
// CommunityReviewEngine.generateSession: the deterministic review session for (kind, drawers, now).

import Foundation
import LocusKit

extension CommunityReviewEngine {

    // MARK: - Public entry point

    /// Generate a deterministic review session from estate drawers and a now timestamp.
    ///
    /// - Parameters:
    ///   - kind: The review kind (morning / endOfDay / weekly).
    ///   - drawers: ALL drawers from the estate (tombstoned drawers are filtered here).
    ///   - now: The explicit current timestamp. NEVER pass Date() internally.
    ///   - appliedActionIDs: Set of action IDs already applied (from durable state).
    ///                       Used to set reversalAvailable on actions.
    ///   - reversedActionIDs: Set of action IDs that were applied then reversed.
    ///                        If an ID is in reversedActionIDs, reversalAvailable = false.
    ///   - completionStatus: The current completion status from durable state.
    /// - Returns: A ReviewSession with deterministic IDs and content.
    public static func generateSession(
        kind: ReviewKind,
        drawers: [Drawer],
        now: Date,
        appliedActionIDs: Set<String> = [],
        reversedActionIDs: Set<String> = [],
        completionStatus: ReviewCompletionStatus = .inProgress
    ) -> ReviewSession {

        // Filter to active drawers: non-tombstoned AND not system-origin.
        //
        // System-origin drawers (addedBy prefixed "system:") are implementation
        // artifacts — e.g. the "personal/capture" sentinel seeded by
        // CommunityCaptureCoordinator when the estate has no rooms. They must
        // not appear in review sessions, appear as review actions, or form
        // duplicate groups. The "system:" prefix is the canonical marker for
        // drawers that must remain invisible to users.
        let activeDrawers = drawers
            .filter { $0.tombstonedAt == nil && !$0.addedBy.hasPrefix("system:") }

        // Compute the estate fingerprint from active drawers.
        let sourceEstateState = estateFingerprint(activeDrawers: activeDrawers)

        // Derive the session ID deterministically.
        // Components: kind + ISO8601(now) + sourceEstateState
        let nowISO = iso8601Encode(now)
        let sessionID = deriveID(
            "session",
            kind.rawValue,
            nowISO,
            sourceEstateState
        )

        // Build sections based on kind (same algorithm, different titles).
        let sectionTitle = sectionTitleFor(kind: kind)

        // Sort drawers for deterministic item ordering:
        // primary: filedAt descending (newest first), secondary: id ascending.
        let sortedDrawers = activeDrawers
            .sorted { lhs, rhs in
                if lhs.filedAt != rhs.filedAt { return lhs.filedAt > rhs.filedAt }
                return lhs.id < rhs.id
            }
            // Cap to 20 items per session to keep sessions bounded.
            .prefix(20)

        // Build items from sorted drawers.
        // CANONICAL UUID FORMAT: all UUID-to-string conversions in derivations use
        // lowercased(), matching the canonical vectors (Python's str(uuid) is lowercase).
        // Uppercase (Swift's default .uuidString) would produce different SHA-256 hashes
        // and break those vectors.
        let sectionUUID = deriveID("section", sessionID.uuidString.lowercased(), sectionTitle)
        let items: [ReviewItem] = sortedDrawers.enumerated().map { (idx, drawer) in
            let itemID = deriveID("item", sectionUUID.uuidString.lowercased(), drawer.id, String(idx))
            // Subject: use the drawer's subject field if non-empty, else content prefix.
            let subject = drawerSubject(drawer)
            // Detail: content preview (first 120 chars, trimmed).
            let detail = String(drawer.content.prefix(120)).trimmingCharacters(in: .whitespaces)
            return ReviewItem(id: itemID, subject: subject, detail: detail)
        }

        let section = ReviewSection(id: sectionUUID, title: sectionTitle, items: Array(items))
        let sections = items.isEmpty ? [] : [section]

        // Build one action per offered drawer (active, sorted by drawer id, first 20).
        let actions: [ReviewAction] = offeredActionDrawers(drawers).map { drawer in
            // Use lowercase session ID string — see canonical UUID format comment above.
            let actionID = deriveID("action", sessionID.uuidString.lowercased(), drawer.id)
            let actionIDStr = actionID.uuidString.lowercased()
            let subject = drawerSubject(drawer)
            // reversalAvailable = true iff the action is in appliedActionIDs
            //                     AND not in reversedActionIDs.
            let isApplied = appliedActionIDs.contains(actionIDStr)
            let isReversed = reversedActionIDs.contains(actionIDStr)
            let reversalAvailable = isApplied && !isReversed
            return ReviewAction(
                id: actionID,
                expectedEffect: "Mark '\(subject)' as reviewed.",
                isReversible: true,
                reversalAvailable: reversalAvailable
            )
        }

        // Detect duplicate groups.
        let duplicateGroups = detectDuplicates(
            activeDrawers: activeDrawers,
            sessionID: sessionID
        )

        return ReviewSession(
            id: sessionID,
            kind: kind,
            generatedAt: now,
            sourceEstateState: sourceEstateState,
            sections: sections,
            actions: Array(actions),
            duplicateGroups: duplicateGroups,
            completionStatus: completionStatus
        )
    }
}
