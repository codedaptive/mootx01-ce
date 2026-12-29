// RecallPerfCorrectnessTests+NoBlobPath.swift
//
// The no-blob part of RecallPerfCorrectnessTests: what each hydration level returns.

import Testing
import Foundation
@testable import LocusKit

extension RecallPerfCorrectnessTests {

    // MARK: - No-blob path — .structured gets content-stripped rows, .full gets blobs

    /// When the frame's hydrationLevel is `.structured` and the filter chain
    /// has no content predicate, the locus lane loads candidates at `.structured`
    /// (no-blob SQL projection) and emits those rows unchanged. Tied bodies
    /// may be read separately as sort keys without changing emitted content.
    ///
    /// This test verifies:
    ///   - `.structured` recall with no content predicate returns `content = ""`
    ///     from the projected row.
    ///   - Structured fields (room, bitmaps) are intact — the row is otherwise correct.
    @Test("structured recall with no content predicate returns correct content-stripped rows (no re-fetch)")
    func structuredRecallNoContentPredicateReturnsStrippedRows() async throws {
        let (estate, url) = try await makeSQLiteEstate()

        let captured = try await estate.capture(CaptureFrame(
            content: "known-content-xyz",
            channel: .typed,
            room: "study",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "agent",
            embeddingModelID: "minilm-v6"
        ), now: Date(timeIntervalSince1970: 1_700_000_000))

        // Recall at .structured — no content predicate, so no-blob scan runs.
        // The projected rows are emitted unchanged; tie keys may be read separately.
        let recallFrame = RecallFrame(
            filterChain: [.currentlyBelieve, .unconfirmed],
            hydrationLevel: .structured
        )
        let stream = await estate.recall(recallFrame, now: TestInstant.now)
        var rows: [Drawer] = []
        for await page in stream { rows.append(contentsOf: page.rows) }

        #expect(rows.count == 1, "expected exactly one drawer")
        // This projected scan emits empty content at .structured.
        #expect(rows[0].content == "",
                "structured recall must return content-stripped rows (content = ''); got '\(rows[0].content)'")
        // Structural fields must be intact — the row is otherwise correct.
        #expect(rows[0].id == captured.id, "id must be stable across no-blob scan")
        #expect(rows[0].adjectiveBitmap == captured.adjectiveBitmap,
                "adjectiveBitmap must survive no-blob scan")
    }

    /// When the frame's hydrationLevel is `.full`, the locus lane loads
    /// candidates at `.structured` (no-blob) to run the filter pass, then
    /// re-fetches all live candidates at `.full` so the caller receives their
    /// content bodies, including candidates the evaluator may later exclude.
    @Test("full recall re-fetches content blob for matched rows")
    func fullRecallRehydratesContentBlob() async throws {
        let (estate, url) = try await makeSQLiteEstate()

        _ = try await estate.capture(CaptureFrame(
            content: "full-content-body",
            channel: .typed,
            room: "library",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "agent",
            embeddingModelID: "minilm-v6"
        ), now: Date(timeIntervalSince1970: 1_700_000_000))

        // Recall at .full — the no-blob scan is followed by a live-candidate re-fetch.
        let recallFrame = RecallFrame(
            filterChain: [.currentlyBelieve, .unconfirmed],
            hydrationLevel: .full
        )
        let stream = await estate.recall(recallFrame, now: TestInstant.now)
        var rows: [Drawer] = []
        for await page in stream { rows.append(contentsOf: page.rows) }

        #expect(rows.count == 1, "expected exactly one drawer")
        // .full means blob loaded: content must be the original body.
        #expect(rows[0].content == "full-content-body",
                "full recall must re-fetch and return the content blob; got '\(rows[0].content)'")
    }

    /// When the frame's hydrationLevel is `.bitmapOnly`, no re-hydration pass
    /// runs (caller does not need content). The returned drawer must have empty
    /// content — same as `.structured`, but RecallStream strips the blob at
    /// page-emission time as the additional enforcement layer.
    @Test("bitmapOnly hydration returns content-stripped rows")
    func bitmapOnlyDoesNotRehydrate() async throws {
        let (estate, url) = try await makeSQLiteEstate()

        _ = try await estate.capture(CaptureFrame(
            content: "some-content",
            channel: .typed,
            room: "study",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "agent",
            embeddingModelID: "minilm-v6"
        ), now: Date(timeIntervalSince1970: 1_700_000_000))

        let recallFrame = RecallFrame(
            filterChain: [.currentlyBelieve, .unconfirmed],
            hydrationLevel: .bitmapOnly   // caller explicitly wants no content
        )
        let stream = await estate.recall(recallFrame, now: TestInstant.now)
        var rows: [Drawer] = []
        for await page in stream { rows.append(contentsOf: page.rows) }

        #expect(rows.count == 1)
        #expect(rows[0].content == "",
                "bitmapOnly recall must return empty content; got '\(rows[0].content)'")
    }
}
