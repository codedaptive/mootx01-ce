import Foundation
import Testing
@testable import VaultKit

private let lineage7 = UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7))
private let lineage8 = UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8))

@Suite("ResidentExportRecord")
struct ResidentExportRecordTests {
    private static func exported(_ path: String) -> ResidentExportedNote {
        ResidentExportedNote(lineageID: lineage7, vaultPath: path, text: "rendered", estateContent: "body")
    }

    /// Each row renders its batches in order; the record keeps only the last batch's paths.
    @Test(arguments: [
        ([[String]](), [String]()),
        ([["a.md", "b.md"]], ["a.md", "b.md"]),
        ([["a.md"], ["b.md"]], ["b.md"]),
    ])
    func renderedNotesAreKept(batches: [[String]], kept: [String]) {
        let record = ResidentExportRecord()
        for batch in batches { record.rendered(batch.map(Self.exported)) }
        let notes = record.snapshot().notes
        #expect(notes.map(\.vaultPath) == kept)
        #expect(notes.allSatisfy { $0.text == "rendered" && $0.estateContent == "body" })
    }

    /// Each row projects its maps in order; the record keeps only the last map.
    @Test(arguments: [
        ([[UUID: String]](), [UUID: String]()),
        ([[lineage7: "row-7"]], [lineage7: "row-7"]),
        ([[lineage7: "row-7"], [lineage8: "row-8"]], [lineage8: "row-8"]),
    ])
    func projectedRowIDsAreKept(projections: [[UUID: String]], kept: [UUID: String]) {
        let record = ResidentExportRecord()
        for projection in projections { record.projected(projection) }
        #expect(record.snapshot().drawerIDByLineage == kept)
    }

    /// Each row skips its sets in order; the record keeps their union.
    @Test(arguments: [
        ([Set<String>](), Set<String>()),
        ([["a.md"]], ["a.md"]),
        ([["a.md"], ["b.md", "a.md"]], ["a.md", "b.md"]),
        ([["a.md"], []], ["a.md"]),
    ] as [([Set<String>], Set<String>)])
    func skippedPathsAreKept(skips: [Set<String>], kept: Set<String>) {
        let record = ResidentExportRecord()
        for paths in skips { record.skip(paths) }
        #expect(record.snapshot().skipped == kept)
    }

    /// The written flag is false until `markWritten`, and rendering does not set it.
    @Test(arguments: [(false, false, false), (true, false, false), (false, true, true), (true, true, true)])
    func writtenFlagFollowsMarkWritten(render: Bool, mark: Bool, written: Bool) {
        let record = ResidentExportRecord()
        if render { record.rendered([Self.exported("a.md")]) }
        if mark { record.markWritten() }
        #expect(record.snapshot().written == written)
    }
}
