import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@_spi(Testing) @testable import GeniusLocusKit

// SubjectBackfillCycleTests: over-length producer answers cut to the 120-character contract.

extension SubjectBackfillCycleTests {

    /// A long answer becomes a subject of at most 120 characters (grapheme
    /// clusters), cut at its last word boundary; an answer with no boundary is
    /// cut at the limit, so the drawer never ends without a subject. Twin of
    /// Rust `over_length_answers_are_cut_at_a_word_boundary`.
    @Test func overLengthAnswersAreCutAtAWordBoundary() async throws {
        let (kit, handle, estate) = try await openEstate(owner: "over-length")
        defer { Task { try? await kit.close(handle) } }
        for (i, content) in ["words drawer", "identifier drawer", "accent drawer"].enumerated() {
            _ = try await kit.capture(handle, CaptureFrame(
                content: content, channel: .typed, room: "backfill-tests",
                latticeAnchor: LatticeAnchor(udcCode: "000"),
                addedBy: "subject-backfill-tests", embeddingModelID: "test-model-v1"), now: Self.captureNow.addingTimeInterval(TimeInterval(i)))
        }
        try await kit.registerSubjectProducer(OverLengthProducer(), for: handle)
        let report = try await kit.subjectBackfillSweep(handle, now: Date(timeIntervalSince1970: 1_700_000_010))
        #expect((report.written, report.refused, report.skippedInadmissible) == (3, 0, 0))
        let drawers = try await estate.allDrawers()
        func subject(_ prefix: String) -> String? { drawers.first { $0.content.hasPrefix(prefix) }?.subject }
        // The last space within the first 121 characters is at index 119, after w30.
        #expect(subject("words") == (1...30).map { String(format: "w%02d", $0) }.joined(separator: " "))
        #expect(subject("identifier") == String(repeating: "x", count: 120))
        let accent = try #require(subject("accent"))
        #expect(accent == String(repeating: "e\u{301}", count: 120))
        #expect(accent.count == 120)
    }
}
