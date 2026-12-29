// FdcCaptureTests+SeamParity.swift: moot_file_memory and direct capture share one seam, an explicit udcCode is preserved, and a captured drawer carries its parentNodeId.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

// Pin fixture filing independently of wall-clock dispatch and trace reads.
private let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

extension FdcCaptureTests {

    // MARK: - Cross-door parity: file_memory and direct capture share ONE seam

    /// Filing the SAME classifiable content through `moot_file_memory` (the MCP
    /// tool path) and through a direct `kit.capture(_:_:mode:now:)` call (what
    /// VaultKit's import path does) must produce drawers with the SAME `udcCode`.
    ///
    /// Both paths pass the "000" unclassified sentinel to `capture(_:_:mode:now:)`.
    /// This test checks that their resulting codes agree and are not the sentinel.
    @Test func fileMemoryAndDirectCaptureProduceSameUdcCode() async throws {
        let classifiable = "Biology is the scientific study of life and living organisms, including their physical structure, chemical processes, molecular interactions, physiological mechanisms, and evolution."

        // Path 1 — moot_file_memory tool (the MCP caller path).
        let (dispatcher, kit1, handle1) = try await makeDispatcher()
        let result = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content":  .string(classifiable),
                "subject":  .string(String(classifiable.prefix(120))),
                "location": .string("science-room"),
            ])
        )
        #expect(!isError(result), "file_memory must succeed; got: \(result)")

        let drawers1 = try await kit1.recall(
            handle1,
            RecallFrame(filterChain: [], hydrationLevel: .structured, limit: nil, ordering: .byEventTimeDesc),
            now: fixtureCaptureInstant
        )
        let codeViaToolPath = drawers1.first?.udcCode ?? ""

        // Path 2 — direct kit.capture(_:_:mode:now:) with the canonical "000"
        //           sentinel (mirrors what VaultKit's makeCaptureFrame produces
        //           when a note has no explicit frontmatter `udc`).
        let (_, kit2, handle2) = try await makeDispatcher()
        let frame2 = CaptureFrame(
            content: classifiable,
            channel: .importedFile,   // vault import channel — matches VaultKit
            room: "science-room",
            latticeAnchor: LatticeAnchor(udcCode: "000"),  // canonical sentinel
            addedBy: "test-added-by",
            embeddingModelID: "test-model"
        )

        _ = try await kit2.capture(handle2, frame2, mode: .regular, now: fixtureCaptureInstant)

        let drawers2 = try await kit2.recall(
            handle2,
            RecallFrame(filterChain: [], hydrationLevel: .structured, limit: nil, ordering: .byEventTimeDesc),
            now: fixtureCaptureInstant
        )
        let codeViaDirectPath = drawers2.first?.udcCode ?? ""

        // Both paths must produce the same code.
        #expect(
            codeViaToolPath == codeViaDirectPath,
            "file_memory and direct capture must produce the same udcCode for classifiable content (one-door); tool=\(codeViaToolPath), direct=\(codeViaDirectPath)"
        )
        // And neither should be the unclassified sentinel.
        #expect(
            codeViaToolPath != "000",
            "classifiable content must not remain at the '000' sentinel via the tool path; got: '\(codeViaToolPath)'"
        )
    }

    /// When a capture frame carries an EXPLICIT non-sentinel `udcCode` (e.g.
    /// from vault frontmatter `udc`), the `capture(_:_:mode:now:)` seam must
    /// preserve it — it must NOT re-classify an already-classified anchor.
    ///
    /// This is the "explicit frontmatter `udc` is preserved" invariant. The seam's
    /// guard checks `latticeAnchor.udcCode == Self.unclassifiedSentinel`: an
    /// anchor that differs from "000" passes through unchanged.
    @Test func explicitUdcCodeOnCaptureFrameIsPreservedBySeam() async throws {
        let (_, kit, handle) = try await makeDispatcher()

        // Explicit UDC code from vault frontmatter (not the sentinel).
        // "610" = Medicine & Health — a well-established code far from "000".
        let explicitCode = "610"

        let frame = CaptureFrame(
            content: "Biology is the scientific study of life.",  // classifiable content
            channel: .importedFile,
            room: "medicine-room",
            latticeAnchor: LatticeAnchor(udcCode: explicitCode),  // explicit — seam must preserve
            addedBy: "test-added-by",
            embeddingModelID: "test-model"
        )

        _ = try await kit.capture(handle, frame, mode: .regular, now: fixtureCaptureInstant)

        let drawers = try await kit.recall(
            handle,
            RecallFrame(filterChain: [], hydrationLevel: .structured, limit: nil, ordering: .byEventTimeDesc),
            now: fixtureCaptureInstant
        )

        #expect(drawers.count == 1, "exactly one drawer")
        let storedCode = drawers.first?.udcCode ?? ""
        #expect(
            storedCode == explicitCode,
            "seam must preserve an explicit non-sentinel udcCode, not re-classify; expected: '\(explicitCode)', got: '\(storedCode)'"
        )
    }

    // MARK: - node-tree integrity: parentNodeId populated on capture

    /// Filing a memory through `moot_file_memory` must produce a drawer whose
    /// `parentNodeId` is populated (non-empty). node-tree integrity requires every drawer
    /// to reference its containing room node; the GLK capture seam resolves
    /// wing+room names to node IDs at write time.
    @Test func capturedDrawerHasParentNodeId() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()

        let result = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content":  .string("node-tree integrity parentNodeId verification content"),
                "subject":  .string("node-tree integrity parentNodeId verification content"),
                "location": .string("test-room"),
            ])
        )

        #expect(!isError(result), "file_memory must succeed; got: \(result)")

        let drawers = try await kit.recall(
            handle,
            RecallFrame(filterChain: [], hydrationLevel: .structured, limit: nil, ordering: .byEventTimeDesc),
            now: fixtureCaptureInstant
        )

        #expect(drawers.count == 1, "exactly one drawer must exist")

        let drawer = drawers[0]
        // parentNodeId must be a non-empty UUID string referencing
        // the room node that contains this drawer in the estate's node tree.
        #expect(
            !drawer.parentNodeId.isEmpty,
            "captured drawer must have a non-empty parentNodeId"
        )
    }
}
