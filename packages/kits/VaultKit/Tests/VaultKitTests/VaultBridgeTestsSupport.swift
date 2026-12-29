import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import VaultKitTestSupport
@testable import VaultKit

// The unit VaultBridgeTests suite's own fixtures (export file counts, believed recall, the
// structured note) and the conformance that gives the suite the shared estate and vault
// fixtures from VaultKitTestSupport.

extension VaultBridgeTests: VaultBridgeEstateFixtures {}

extension VaultBridgeTests {

    // MARK: - Fixtures

    /// Count `.md` note files under `vaultURL`, skipping hidden files and OKF
    /// navigation files (`index.md`, `log.md`). Synchronous helper used to
    /// verify export output without async enumeration.
    ///
    /// OKF-format exports emit one `index.md` per folder for progressive-
    /// disclosure navigation; these are not notes and must not be counted as
    /// exported drawers in assertion helpers.
    func countMDFiles(in vaultURL: URL) -> Int {
        var count = 0
        guard let enumerator = FileManager.default.enumerator(
            at: vaultURL,
            includingPropertiesForKeys: [.isRegularFileKey],
            options: [.skipsHiddenFiles]
        ) else { return 0 }
        while let next = enumerator.nextObject() as? URL {
            guard next.pathExtension == "md" else { continue }
            let stem = next.deletingPathExtension().lastPathComponent
            // Skip OKF nav files — they are emitted by fromIR for progressive
            // disclosure and are never notes (ObsidianAdapter.toIR skips them too).
            if stem == "index" || stem == "log" { continue }
            count += 1
        }
        return count
    }

    /// Return first `.md` note file under `vaultURL`, skipping hidden files and
    /// OKF navigation files (`index.md`, `log.md`). Nil if none.
    func firstMDFile(in vaultURL: URL) -> URL? {
        guard let enumerator = FileManager.default.enumerator(
            at: vaultURL,
            includingPropertiesForKeys: [.isRegularFileKey],
            options: [.skipsHiddenFiles]
        ) else { return nil }
        while let next = enumerator.nextObject() as? URL {
            guard next.pathExtension == "md" else { continue }
            let stem = next.deletingPathExtension().lastPathComponent
            if stem == "index" || stem == "log" { continue }
            return next
        }
        return nil
    }

    // MARK: - currentlyBelieve recall helper (for scope tests)

    /// Count currently-believed drawers using the default `.believed` scope,
    /// which includes confirmed and unconfirmed. `now` is the recall instant
    /// the frame runs at: the caller's fixed instant, at or after its writes.
    func believedDrawers(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, now: Date
    ) async throws -> [Drawer] {
        // `.believed` scope filter chain: currentlyBelieve + any confirmation + any trust.
        try await kit.recall(handle, RecallFrame(
            filterChain: [
                .currentlyBelieve,
                .any([.userConfirmed, .unconfirmed, .automatedConfirmedOnly]),
                .any([.trustworthy, .requiresConfirmation]),
            ],
            hydrationLevel: .full), now: now)
    }

    /// Shared fixture: a structured note carrying all three structural elements.
    /// Every port asserts the same structural contract against it.
    func structuredNote(now: Date) -> NoteIR {
        NoteIR(
            stableSourceKey: "projects/alpha/structured-note",
            body: [Block(text: "# Structured Note\nThis note carries structure.")],
            frontmatter: [:],
            links: [],
            tags: ["test-tag"],
            originalPath: "projects/alpha",
            originDate: OccurredAt(date: now),
            source: nil,
            mootID: nil,
            facts: [
                FactIR(subject: "alice", predicate: "works_at", object: "acme"),
                FactIR(subject: "acme", predicate: "located_in", object: "berlin"),
            ],
            pathComponents: ["projects", "alpha"],
            scope: ["userId": "u-42", "agentId": "ag-7"],
            kind: "note"
        )
    }
}
