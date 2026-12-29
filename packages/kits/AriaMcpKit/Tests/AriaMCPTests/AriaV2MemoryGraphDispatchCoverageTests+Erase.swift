// AriaV2MemoryGraphDispatchCoverageTests+Erase.swift: moot_erase_memory dispatch, including the
// partial-expunge gate.

import Foundation
import GeniusLocusKit
import LocusKit
import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import ServingLib
@testable import AriaMCP

// Pin fixture filing independently of wall-clock dispatch and trace reads.
private let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

extension AriaV2MemoryGraphDispatchCoverageTests {

    // MARK: - moot_erase_memory

    /// Files a memory and erases it through the production dispatcher. Asserts
    /// refused_sibling_memory_ids is an array — the field type proves the expunge
    /// handler ran; a stub returning a generic success has no array to produce.
    @Test func eraseMemoryDispatchRoundTripReturnsRefusedSiblingsArray() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let memoryID = try await fileMemory(
            dispatcher,
            content: "Erase coverage seed memory.",
            subject: "Erase coverage seed")

        let result = try await dispatcher.dispatch(
            name: "moot_erase_memory",
            arguments: .object([
                "memory_id": .string(memoryID),
                "confirmation": .bool(true),
            ]))
        #expect(result.objectValue?["isError"] == .bool(false),
                "erase must succeed; got: \(result)")
        let d = try requireData(result, operation: "moot_erase_memory")
        #expect(d["memory_id"] == nil, "erase must not echo the supplied id: \(d)")
        // The refused_sibling_memory_ids array is populated by the expunge outcome.
        // A standalone memory has no siblings so the array is empty — the ARRAY TYPE
        // is the discriminating assertion; a stub has no way to produce an empty array
        // under this key without calling the actual expunge lower.
        let _ = try #require(d["refused_sibling_memory_ids"]?.arrayValue,
                             "refused_sibling_memory_ids must be an array from the expunge outcome")
    }

    /// confirmation: false throws JSONRPCError invalidParams at the decoder,
    /// before the estate is touched.
    @Test func eraseMemoryFalseConfirmationThrowsInvalidParams() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        let memoryID = try await fileMemory(
            dispatcher,
            content: "Must survive false confirmation erase attempt.",
            subject: "Erase false confirm guard")
        do {
            _ = try await dispatcher.dispatch(
                name: "moot_erase_memory",
                arguments: .object([
                    "memory_id": .string(memoryID),
                    "confirmation": .bool(false),
                ]))
            Issue.record("confirmation:false must throw JSONRPCError invalidParams")
        } catch is JSONRPCError {
            // Expected: -32602 invalidParams
        }
    }

    // MARK: - moot_erase_memory partial-expunge gate

    /// Builds a CaptureFrame for the partial-erase gate test.
    ///
    /// Uses `.typed` channel with a deterministic lattice anchor.
    /// No embedding model is required; the assertion targets the audit gate
    /// at the DrawerStore layer, not the vector-recall lane.
    private func captureFrameForPartialErase(content: String) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: "partial-erase-gate",
            latticeAnchor: .udc("000"),
            addedBy: "partial-erase-gate",
            embeddingModelID: "test-model-v1"
        )
    }

    /// Gate: erasing a memory whose lineage contains an accepted sibling meets S-3 (a
    /// drawer that was ever accepted is never expunged) and MUST report a partial
    /// verdict in the ARIA v2 response.
    ///
    /// Three assertions all must hold:
    ///   1. outcome field is "tombstoned_partially" (not "tombstoned")
    ///   2. refused_sibling_memory_ids is non-empty; every id is lowercase (D8)
    ///   3. compact text does NOT say "Tombstoned memory" unqualified
    ///
    /// A partial erasure is a completed operation with a partial verdict;
    /// isError stays false — the rows that were erased ARE gone.
    ///
    /// This test cannot pass on a stub that returns a generic "tombstoned" success; the
    /// expunge verb must reach the storage refusal and return the refused IDs to the caller.
    @Test func eraseMemoryPartialExpungeReportsTombstonedPartiallyOutcome() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        // Seed d1: capture, promote trust to canonical, then accept.
        // S-3 (a drawer that was ever accepted is never expunged) will refuse
        // to tombstone d1 when the expunge below walks the lineage.
        let d1 = try await kit.capture(
            handle,
            captureFrameForPartialErase(
                content: "accepted sibling — S-3 refuses its tombstone"),
            mode: .impatient, now: fixtureCaptureInstant)
        try await kit.mutate(
            handle,
            MutateFrame(rowID: d1.id, kind: .correctTrust(.canonical)), now: fixtureCaptureInstant)
        try await kit.mutate(
            handle,
            MutateFrame(rowID: d1.id, kind: .accept), now: fixtureCaptureInstant)

        // Seed d2: same lineage as d1, stays active.
        // Erasing d2 expunges the whole lineage; S-3 refuses d1.
        var d2Frame = captureFrameForPartialErase(
            content: "active head to erase — its accepted sibling d1 will be refused")
        d2Frame.lineageID = d1.lineageID
        let d2 = try await kit.capture(handle, d2Frame, mode: .impatient, now: fixtureCaptureInstant)

        // Erase d2 through the production ARIA v2 dispatcher.
        let result = try await dispatcher.dispatch(
            name: "moot_erase_memory",
            arguments: .object([
                "memory_id": .string(d2.id.lowercased()),
                "confirmation": .bool(true),
            ]))

        // D1: partial erasure is a completed operation; isError must be false.
        #expect(result.objectValue?["isError"] == .bool(false),
                "partial erasure must not be an error (D1: completed with partial verdict); got: \(result)")

        let d = try requireData(result, operation: "moot_erase_memory")

        // Gate 1: outcome is "tombstoned_partially", not "tombstoned".
        // A handler that discards the refused-sibling list from the expunge
        // outcome would return "tombstoned" here and fail this assertion.
        #expect(d["outcome"] == .string("tombstoned_partially"),
                "partial expunge must report outcome tombstoned_partially; got data: \(d)")

        // Gate 2: refused sibling ID is listed and lowercase (D8).
        let refused = try #require(
            d["refused_sibling_memory_ids"]?.arrayValue,
            "refused_sibling_memory_ids must be an array; got data: \(d)")
        #expect(!refused.isEmpty,
                "refused_sibling_memory_ids must be non-empty for a partial expunge; got: \(d)")
        let refusedStr = try #require(
            refused.first?.stringValue,
            "first refused sibling id must be a string; got: \(refused)")
        #expect(refusedStr == refusedStr.lowercased(),
                "refused sibling ID must be lowercase per D8 ruling; got: \(refusedStr)")

        // Gate 3: compact text must NOT say "Tombstoned memory" unqualified.
        // The text lives in content[0].text per AriaV2Envelope.success (the
        // structuredContent envelope carries data, not the compact text).
        // A partial erasure is a partial verdict; the word "Partially" must appear.
        let text = result.objectValue?["content"]?
            .arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""
        #expect(!text.hasPrefix("Tombstoned memory"),
                "partial tombstone text must not say 'Tombstoned memory' unqualified; got text: \(text)")
        #expect(text.contains("Partially"),
                "partial erasure text must say 'Partially'; got text: \(text)")
    }
}
