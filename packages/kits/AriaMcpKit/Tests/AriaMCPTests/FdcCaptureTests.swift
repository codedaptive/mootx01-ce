// FdcCaptureTests.swift
//
// FDC seam classification verification and error message quality.
//
// One-door principle: FDC classification happens in the GeniusLocusKit
// capture seam (`capture(_:_:mode:now:)`) — not per-caller. All capture paths
// (file_memory, vault import, branch promotion) funnel through the seam;
// the seam classifies content that arrives with the "000" sentinel via
// EideticLib.lookup. The canonical unclassified sentinel is "000" (the UDC
// three-digit root); "000.000" is a child node and is not the sentinel.
//
// These tests:
//   1. Verify that filing content with a clear domain signature produces a
//      non-"000" udc_code on the stored drawer (seam classified it).
//   2. Verify the fallback: unclassifiable noise content does NOT crash and
//      produces a valid (possibly "000") code.
//   3. Verify that error messages at the MCP boundary are actionable English
//      phrases, not Swift type-chain strings.
//
// This file holds the suite and the one-door classification tests (1 and 2).
// The error-message tests (3) and the reviewed-alias test are in
// FdcCaptureTests+ErrorsAndAliases.swift; cross-door parity, explicit-code
// preservation and parentNodeId are in FdcCaptureTests+SeamParity.swift; the
// shared harness is in FdcCaptureTests+Support.swift.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

@Suite("FDC seam classification + error message quality (one-door / B-6)", .serialized)
struct FdcCaptureTests {

    // MARK: - One-door: classification happens in the seam, not per-caller

    /// Filing content with a clear scientific-domain signature must produce a
    /// drawer whose `udcCode` is a real FDC code — not the "000" sentinel.
    ///
    /// "Biology is the scientific study of life" reliably resolves into the
    /// FDC natural-sciences region. Any non-"000" result confirms the
    /// seam's EideticLib.lookup path is live.
    @Test func fileMemoryClassifiesContentViaDFC() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        let classifiable = "Biology is the scientific study of life and living organisms, including their physical structure, chemical processes, molecular interactions, physiological mechanisms, and evolution."
        let result = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content":  .string(classifiable),
                "subject":  .string(String(classifiable.prefix(120))),
                "location": .string("science-room"),
            ])
        )

        #expect(!isError(result), "file_memory must succeed for classifiable content; got: \(result)")

        // Read back the stored drawer to inspect udcCode.
        let drawers = try await kit.recall(
            handle,
            RecallFrame(filterChain: [], hydrationLevel: .structured, limit: nil, ordering: .byEventTimeDesc),
            now: now
        )

        #expect(drawers.count == 1, "exactly one drawer must exist after one file_memory call")

        let udcCode = drawers.first?.udcCode ?? ""
        // The unclassified sentinel is "000" (the UDC root, not the child
        // "000.000"). A classified drawer must carry a more specific code.
        #expect(
            udcCode != "000",
            "file_memory with classifiable content must produce a real udc_code, not the '000' unclassified sentinel; got: '\(udcCode)'"
        )
        #expect(
            !udcCode.isEmpty,
            "udcCode must not be empty after classification"
        )
    }

    /// Filing noise content (no meaningful FDC signature) must NOT crash and
    /// must NOT produce an error tool result. The implementation uses `"000"`
    /// as the canonical unclassified UDC sentinel; the test only requires a
    /// non-empty `udcCode`. The important invariant is that the tool succeeds.
    @Test func fileMemoryWithUnclassifiableContentSucceeds() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        let noise = "zzq xkj blrt fnp"
        let result = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content":  .string(noise),
                "subject":  .string(String(noise.prefix(120))),
                "location": .string("noise-room"),
            ])
        )

        #expect(
            !isError(result),
            "file_memory must succeed even when FDC cannot classify; got: \(result)"
        )

        let drawers = try await kit.recall(
            handle,
            RecallFrame(filterChain: [], hydrationLevel: .structured, limit: nil, ordering: .byEventTimeDesc),
            now: now
        )

        #expect(drawers.count == 1, "one drawer must be stored regardless of FDC outcome")
        // udcCode must be non-empty — either the root or a classified code.
        let udcCode = drawers.first?.udcCode ?? ""
        #expect(!udcCode.isEmpty, "udcCode must never be empty, even for unclassifiable content")
    }
}
