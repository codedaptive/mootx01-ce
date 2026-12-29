// CommunityReviewEngine+Duplicates.swift
// The review engine's duplicate detection: same-subject and identical-content groups with their resolution choices.

import Foundation
import CryptoKit
import LocusKit

extension CommunityReviewEngine {

    // MARK: - Duplicate detection

    /// Detect duplicate groups among active drawers.
    ///
    /// Two detection strategies, applied in order:
    ///   1. Same-subject: drawers with the same normalised subject string.
    ///      Reason: "Records share the same canonical subject."
    ///   2. Content-identity: drawers with byte-identical trimmed content.
    ///      Reason: "Records have identical content."
    ///
    /// A drawer may appear in at most one group (first match wins — same-subject
    /// is checked before content-identity). Groups with < 2 members are discarded.
    ///
    /// Two resolution choices are emitted for every group:
    ///   • "Keep the newer record and archive the older one."
    ///   • "Merge content into the newer record and archive the older one."
    static func detectDuplicates(
        activeDrawers: [Drawer],
        sessionID: UUID
    ) -> [DuplicateGroup] {

        var usedIDs = Set<String>()
        var groups: [DuplicateGroup] = []

        // Strategy 1: same normalised subject.
        var subjectBuckets: [String: [Drawer]] = [:]
        for drawer in activeDrawers {
            let sub = drawerSubject(drawer)
            let key = normalizeSubject(sub)
            if !key.isEmpty {
                subjectBuckets[key, default: []].append(drawer)
            }
        }
        for (_, bucket) in subjectBuckets.sorted(by: { $0.key < $1.key }) {
            guard bucket.count >= 2 else { continue }
            // Only include drawers not already in a group.
            let candidates = bucket.filter { !usedIDs.contains($0.id) }
            guard candidates.count >= 2 else { continue }
            let group = makeGroup(
                drawers: candidates,
                reason: "Records share the same canonical subject.",
                sessionID: sessionID
            )
            candidates.forEach { usedIDs.insert($0.id) }
            groups.append(group)
        }

        // Strategy 2: identical content (trimmed).
        var contentBuckets: [String: [Drawer]] = [:]
        for drawer in activeDrawers {
            guard !usedIDs.contains(drawer.id) else { continue }
            let key = drawer.content.trimmingCharacters(in: .whitespaces)
            if !key.isEmpty {
                contentBuckets[key, default: []].append(drawer)
            }
        }
        for (_, bucket) in contentBuckets.sorted(by: { $0.key < $1.key }) {
            guard bucket.count >= 2 else { continue }
            let group = makeGroup(
                drawers: bucket,
                reason: "Records have identical content.",
                sessionID: sessionID
            )
            bucket.forEach { usedIDs.insert($0.id) }
            groups.append(group)
        }

        // Sort groups by their id for deterministic ordering.
        return groups.sorted { $0.id.uuidString < $1.id.uuidString }
    }

    /// Build a DuplicateGroup from a set of candidate drawers.
    ///
    /// Group id is derived from session id + sorted drawer ids.
    /// Drawers are sorted by filedAt desc (newest first) within the group;
    /// ties broken by id asc.
    private static func makeGroup(
        drawers: [Drawer],
        reason: String,
        sessionID: UUID
    ) -> DuplicateGroup {
        // Sort for deterministic recordIDs ordering: newest first.
        let sorted = drawers.sorted {
            if $0.filedAt != $1.filedAt { return $0.filedAt > $1.filedAt }
            return $0.id < $1.id
        }
        let recordIDs = sorted.compactMap { UUID(uuidString: $0.id) }

        // Group id derived from session + sorted drawer ids.
        // Use lowercase sessionID.uuidString — see canonical UUID format note in generateSession.
        let idInput = ["group", sessionID.uuidString.lowercased()] + sorted.map(\.id)
        let groupID = deriveID(idInput.joined(separator: "\0"))

        // Two daemon-owned resolution choices.
        // Use lowercase groupID.uuidString for the same reason.
        let choice1Desc = "Keep the newer record and archive the older one."
        let choice2Desc = "Merge content into the newer record and archive the older one."
        let choice1 = DuplicateResolutionChoice(
            id: deriveID("choice", groupID.uuidString.lowercased(), choice1Desc),
            description: choice1Desc
        )
        let choice2 = DuplicateResolutionChoice(
            id: deriveID("choice", groupID.uuidString.lowercased(), choice2Desc),
            description: choice2Desc
        )

        return DuplicateGroup(
            id: groupID,
            reason: reason,
            recordIDs: recordIDs,
            choices: [choice1, choice2]
        )
    }

    // MARK: - Overloaded deriveID for array input (internal use only)

    /// Derive an ID from a pre-joined input string (avoids variadic overhead).
    private static func deriveID(_ joined: String) -> UUID {
        var hasher = SHA256()
        hasher.update(data: reviewNamespaceBytes)
        hasher.update(data: Data(joined.utf8))
        let digest = hasher.finalize()
        var bytes = Array(digest.prefix(16))
        bytes[6] = (bytes[6] & 0x0F) | 0x50
        bytes[8] = (bytes[8] & 0x3F) | 0x80
        return UUID(uuid: (
            bytes[0], bytes[1], bytes[2], bytes[3],
            bytes[4], bytes[5], bytes[6], bytes[7],
            bytes[8], bytes[9], bytes[10], bytes[11],
            bytes[12], bytes[13], bytes[14], bytes[15]
        ))
    }
}
