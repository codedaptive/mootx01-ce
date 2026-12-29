// CommunityReviewTests.swift
//
// Review-family endpoint tests: every canonical review vector file under
// apps/mootx01/testdata/review-vectors matches its session IDs, structure and item text.
// docs/reference/MOOTX01_CLI_SPEC.md cites this file for the review vectors. The other
// review-family tests are in the CommunityReviewTests+<Behaviour>.swift files beside this one,
// their shared helpers in CommunityReviewTestsSupport.swift.
// One behaviour's test (the review vectors) and its helpers, kept whole under the 300-line test rule.

import Testing
import Foundation
import GeniusLocusKit
@testable import MootCommunityDaemon
@testable import AriaMCP
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Mootx01TestSupport

/// Repo root derived from this test file.
///
/// Path at compile time:
///   <root>/apps/mootx01/Tests/MootCommunityDaemonTests/CommunityReviewTests.swift
/// Deletions:
///   1. CommunityReviewTests.swift   → MootCommunityDaemonTests/
///   2. MootCommunityDaemonTests/    → Tests/
///   3. Tests/                       → apps/mootx01/
///   4. apps/mootx01/               → apps/
///   5. apps/                        → <root>/ (repo root)
private var reviewRepoRoot: URL {
    URL(filePath: #filePath)
        .deletingLastPathComponent()  // → MootCommunityDaemonTests/
        .deletingLastPathComponent()  // → Tests/
        .deletingLastPathComponent()  // → apps/mootx01/
        .deletingLastPathComponent()  // → apps/
        .deletingLastPathComponent()  // → repo root
}

/// testdata/review-vectors directory.
private var vectorsDir: URL {
    reviewRepoRoot
        .appendingPathComponent("apps/mootx01/testdata/review-vectors")
}

// MARK: - Canonical vector files pass

@Test("B1-R15: all canonical review vector files match session IDs, structure, and item text")
func canonicalVectorFilesPass() async throws {
    let vectorURLs = try FileManager.default
        .contentsOfDirectory(at: vectorsDir, includingPropertiesForKeys: nil)
        .filter { $0.pathExtension == "json" && $0.lastPathComponent != "README.md" }
        .sorted { $0.lastPathComponent < $1.lastPathComponent }

    #expect(!vectorURLs.isEmpty, "No vector files found in \(vectorsDir.path)")

    for vectorURL in vectorURLs {
        let data = try Data(contentsOf: vectorURL)
        guard let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            Issue.record("Vector file \(vectorURL.lastPathComponent) is not valid JSON")
            continue
        }

        let vectorID = json["vectorID"] as? String ?? vectorURL.lastPathComponent
        let kindRaw = json["kind"] as? String ?? "morning"
        guard let kind = ReviewKind(rawValue: kindRaw) else {
            Issue.record("Vector \(vectorID): unknown kind '\(kindRaw)'")
            continue
        }

        let nowStr = json["now"] as? String ?? ""
        let fmt = ISO8601DateFormatter()
        fmt.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        guard let now = fmt.date(from: nowStr) else {
            Issue.record("Vector \(vectorID): cannot parse 'now' = '\(nowStr)'")
            continue
        }

        let drawersInput = json["drawers"] as? [[String: Any]] ?? []
        let expectedSession = json["expectedSession"] as? [String: Any] ?? [:]

        // Build Drawer objects from the vector input.
        // Use a synthetic estate to create real Drawer objects.
        let drawers: [Drawer] = drawersInput.compactMap { d -> Drawer? in
            guard let id = d["id"] as? String,
                  let content = d["content"] as? String else { return nil }
            let subject = d["subject"] as? String
            let filedAtStr = d["filedAt"] as? String ?? ""
            let filedAt = fmt.date(from: filedAtStr) ?? Date()
            let tombstonedAt: Date?
            if let tsStr = d["tombstonedAt"] as? String, !tsStr.isEmpty {
                tombstonedAt = fmt.date(from: tsStr)
            } else {
                tombstonedAt = nil
            }
            // Construct a lightweight Drawer using the real public init.
            // Only id, content, filedAt, tombstonedAt, and subject are
            // significant for vector-file assertions; the rest default to zero/nil.
            return Drawer(
                id: id,
                content: content,
                parentNodeId: "test-node",
                addedBy: "vector-seeder",
                filedAt: filedAt,
                eventTime: filedAt,
                embeddingModelID: "test-model-v1",
                tombstonedAt: tombstonedAt,
                subject: subject
            )
        }

        // Generate the session using the engine.
        let session = CommunityReviewEngine.generateSession(
            kind: kind, drawers: drawers, now: now
        )

        // Compare session ID.
        let expectedID = expectedSession["id"] as? String ?? ""
        #expect(
            session.id.uuidString.lowercased() == expectedID,
            "Vector \(vectorID): session.id mismatch: got \(session.id.uuidString.lowercased()) expected \(expectedID)"
        )

        // Compare sourceEstateState.
        let expectedState = expectedSession["sourceEstateState"] as? String ?? ""
        #expect(
            session.sourceEstateState == expectedState,
            "Vector \(vectorID): sourceEstateState mismatch: got \(session.sourceEstateState) expected \(expectedState)"
        )

        // Compare sections count and first section ID.
        let expectedSections = expectedSession["sections"] as? [[String: Any]] ?? []
        #expect(
            session.sections.count == expectedSections.count,
            "Vector \(vectorID): sections count mismatch: got \(session.sections.count) expected \(expectedSections.count)"
        )
        if !session.sections.isEmpty, let expectedSection0 = expectedSections.first {
            let expectedSectionID = expectedSection0["id"] as? String ?? ""
            #expect(
                session.sections[0].id.uuidString.lowercased() == expectedSectionID,
                "Vector \(vectorID): sections[0].id mismatch"
            )
            let expectedItems = expectedSection0["items"] as? [[String: Any]] ?? []
            let items = session.sections[0].items
            #expect(items.count == expectedItems.count, "Vector \(vectorID): item count mismatch")
            for (index, pair) in zip(items, expectedItems).enumerated() {
                let (item, expectedItem) = pair
                let subject = expectedItem["subject"] as? String
                let detail = expectedItem["detail"] as? String
                // By scalars: String `==` is canonical equivalence, so an NFC result would pass an NFD vector.
                #expect(Array(item.subject.unicodeScalars) == subject.map { Array($0.unicodeScalars) },
                        "Vector \(vectorID): item \(index) subject mismatch")
                #expect(Array(item.detail.unicodeScalars) == detail.map { Array($0.unicodeScalars) },
                        "Vector \(vectorID): item \(index) detail mismatch")
            }
        }

        // Compare actions count and first action ID.
        let expectedActions = expectedSession["actions"] as? [[String: Any]] ?? []
        #expect(
            session.actions.count == expectedActions.count,
            "Vector \(vectorID): actions count mismatch"
        )
        if !session.actions.isEmpty, let expectedAction0 = expectedActions.first {
            let expectedActionID = expectedAction0["id"] as? String ?? ""
            #expect(
                session.actions[0].id.uuidString.lowercased() == expectedActionID,
                "Vector \(vectorID): actions[0].id mismatch"
            )
        }

        for (index, pair) in zip(session.actions, expectedActions).enumerated() {
            let (action, expectedAction) = pair
            let effect = expectedAction["expectedEffect"] as? String
            #expect(action.expectedEffect == effect, "Vector \(vectorID): action \(index) expectedEffect mismatch")
        }

        // Compare duplicate groups.
        let expectedGroups = expectedSession["duplicateGroups"] as? [[String: Any]] ?? []
        #expect(
            session.duplicateGroups.count == expectedGroups.count,
            "Vector \(vectorID): duplicateGroups count mismatch: got \(session.duplicateGroups.count) expected \(expectedGroups.count)"
        )
    }
}
