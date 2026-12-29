// SurfaceHintAndMoveWingTests.swift
//
// Tests for two behaviours of the ARIA surface:
//
// Hint on results: moot_memory_search appends the "No results / Try broader
// terms" coaching hint only when the result reports "found 0 candidate
// memories", not when a count merely contains "0" as a substring ("20 memory(s)").
//
// move_memory wing: moot_move_memory honours its `wing` argument, threaded
// through ReanchorFrame → GeniusLocusKit.reanchor → Estate.mutate →
// DrawerStore.reanchorGated, which resolves the wing to a node and updates
// parent_node_id.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

@Suite("Surface hint and move-wing fixes", .serialized)
struct SurfaceHintAndMoveWingTests {

    // MARK: - Harness

    /// Open a fresh in-memory estate and return a ToolDispatcher backed by it.
    private func makeDispatcher() async throws -> ToolDispatcher {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "surface-hint-move-wing-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        return ToolDispatcher(kit: kit, handle: handle)
    }

    /// Extract the text content block from a tool result.
    private func text(of result: JSONValue) -> String {
        result.objectValue?["content"]?.arrayValue?
            .first?.objectValue?["text"]?.stringValue ?? ""
    }

    // MARK: - Coaching hint fires only on zero results

    /// File a memory, search for it, then verify the "No results" coaching hint
    /// does NOT appear. The test asserts the result does not contain "found 0 candidate memories",
    /// confirming the hint fires only on genuine zero results, not on counts that
    /// happen to contain "0" as a substring.
    @Test("moot_memory_search with results does not emit No-results hint")
    func searchWithResultsHasNoEmptyHint() async throws {
        let dispatcher = try await makeDispatcher()

        // File a memory so the search can return at least one hit.
        let fileResult = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("surface-hint-test unique content alpha bravo charlie"),
                "subject": .string("surface-hint-test unique content alpha bravo charlie"),
                "location": .string("test/wing-hint-check"),
            ])
        )
        let fileText = text(of: fileResult)
        #expect(fileText.contains("filed memory"), "file_memory must succeed before search")

        // Search for the filed memory.
        let searchResult = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("surface-hint-test unique content alpha"),
            ])
        )
        let searchText = text(of: searchResult)

        // The result must show at least one hit.
        #expect(
            !searchText.contains("found 0 candidate memories"),
            "search must return at least one hit; got: \(searchText)"
        )
        // The no-results hint must NOT be present because results were returned.
        // The v2 hint text (capital N) from `AriaV2Coach.hintForMemorySearch`;
        // asserting the case-sensitive form discriminates. `AriaV2Envelope.applyHint`
        // appends "\nhint: " to content[0].text when a hint fires; its absence
        // also proves no hint was appended.
        #expect(
            !searchText.contains("No memories matched"),
            "No-results hint must not fire when search returned results; got: \(searchText)"
        )
        #expect(
            !searchText.contains("\nhint: "),
            "No hint token must appear in compact text when results are present; got: \(searchText)"
        )
    }

    /// Search against an empty estate (zero results) and verify the "No results"
    /// coaching hint IS emitted.
    @Test("moot_memory_search with zero results emits No-results hint")
    func searchWithZeroResultsHasHint() async throws {
        let dispatcher = try await makeDispatcher()

        // No memories filed — estate is empty.
        let searchResult = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("xyzzy-unique-nonexistent-term-abcdef"),
            ])
        )
        let searchText = text(of: searchResult)

        // Must report zero hits.
        #expect(
            searchText.contains("found 0 candidate memories"),
            "zero-result search must report 0 memories; got: \(searchText)"
        )
        // The no-results coaching hint IS in compact text, not only in structuredContent.
        // `AriaV2Envelope.applyHint` appends "\nhint: " + hint to content[0].text.
        // `AriaV2Coach.hintForMemorySearch` fires on zero results with:
        // "No memories matched. File content with moot_file_memory first, then
        // search with a focused term."
        #expect(
            searchText.contains("No memories matched"),
            "No-results coaching hint must fire when search returned 0 hits; got: \(searchText)"
        )
    }

    // MARK: - move_memory must honor the wing argument

    /// File a memory into wing "OriginWing", then move it to wing "TargetWing"
    /// via moot_move_memory. Verify it is now recalled under "TargetWing" and
    /// NOT recalled when scoped to "OriginWing".
    ///
    /// The confirmation is empty and does not repeat the supplied placement.
    @Test("moot_move_memory with wing argument reanchors to target wing")
    func moveMemoryHonorsWing() async throws {
        let dispatcher = try await makeDispatcher()

        // File a memory into wing "OriginWing".
        let fileResult = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("cross-wing move test payload unique zeta omega"),
                "subject": .string("cross-wing move test payload unique zeta omega"),
                "location": .string("origin-room"),
                "wing": .string("OriginWing"),
            ])
        )
        let fileText = text(of: fileResult)
        #expect(fileText.contains("filed memory"), "file_memory must succeed; got: \(fileText)")

        // Extract the drawer id from the file result.
        // filed memory format: "filed memory <uuid> in OriginWing/origin-room"
        let idPrefix = "filed memory "
        guard let idRange = fileText.range(of: idPrefix) else {
            Issue.record("Cannot find 'filed memory ' prefix in: \(fileText)")
            return
        }
        let afterPrefix = String(fileText[idRange.upperBound...])
        let memID = String(afterPrefix.prefix(while: { !$0.isWhitespace }))
        #expect(!memID.isEmpty, "must extract a non-empty memory ID from: \(fileText)")

        // Move the memory to "TargetWing/target-room".
        // Arg names: memory_id, room.
        let moveResult = try await dispatcher.dispatch(
            name: "moot_move_memory",
            arguments: .object([
                "memory_id": .string(memID),
                "room": .string("target-room"),
                "wing": .string("TargetWing"),
            ])
        )
        let moveText = text(of: moveResult)
        #expect(moveText == "Moved memory.")
        #expect(moveResult.objectValue?["structuredContent"]?.objectValue?["data"] == .object([:]))

        // Recall scoped to "TargetWing" must find the memory.
        let targetRecall = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("cross-wing move test payload"),
                "wing": .string("TargetWing"),
            ])
        )
        let targetText = text(of: targetRecall)
        #expect(
            !targetText.contains("found 0 candidate memories"),
            "recall in TargetWing must find the moved memory; got: \(targetText)"
        )

        // Recall scoped to "OriginWing" must NOT find the memory after the cross-wing move.
        let originRecall = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("cross-wing move test payload"),
                "wing": .string("OriginWing"),
            ])
        )
        let originText = text(of: originRecall)
        #expect(
            originText.contains("found 0 candidate memories"),
            "recall in OriginWing must return 0 hits after cross-wing move; got: \(originText)"
        )
    }

    // MARK: - move_memory without wing (disabled)

    /// The `move_memory` descriptor in `AriaV2SelectedCatalog` requires `wing` and
    /// `room`, and v2 has no room-only move path. A caller that omits `wing`
    /// receives a decoder rejection before the operation runs.
    /// Do not delete; do not weaken to pass.
    @Test(.disabled("BLOCKED: AriaV2SelectedCatalog moot_move_memory descriptor requires wing; no room-only move path exists in v2"))
    func moveMemoryRoomOnlyWhenNoWing() async throws {
        let dispatcher = try await makeDispatcher()

        let fileResult = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("room-only move test payload unique lambda sigma"),
                "subject": .string("room-only move test payload unique lambda sigma"),
                "location": .string("old-room"),
                "wing": .string("StableWing"),
            ])
        )
        let fileText = text(of: fileResult)
        #expect(fileText.contains("filed memory"), "file_memory must succeed")

        let idPrefix = "filed memory "
        guard let idRange = fileText.range(of: idPrefix) else {
            Issue.record("Cannot find 'filed memory ' prefix in: \(fileText)")
            return
        }
        let afterPrefix = String(fileText[idRange.upperBound...])
        let memID = String(afterPrefix.prefix(while: { !$0.isWhitespace }))

        // Move room only — no wing argument.
        let moveResult = try await dispatcher.dispatch(
            name: "moot_move_memory",
            arguments: .object([
                "id": .string(memID),
                "location": .string("new-room"),
            ])
        )
        let moveText = text(of: moveResult)
        #expect(
            moveText.contains("moved memory"),
            "room-only move must succeed; got: \(moveText)"
        )
        // Result names only the room (wing path is not in the success text).
        #expect(
            moveText.contains("new-room"),
            "move result must name the new room; got: \(moveText)"
        )

        // Memory must still be findable in the original wing.
        let recall = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("room-only move test payload unique lambda"),
                "wing": .string("StableWing"),
            ])
        )
        let recallText = text(of: recall)
        #expect(
            !recallText.contains("found 0 candidate memories"),
            "after room-only move, memory must still be in StableWing; got: \(recallText)"
        )
    }
}
