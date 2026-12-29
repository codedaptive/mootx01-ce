import Foundation
import Testing
@testable import mootx01
import MootInstallerCore

@Suite("Enable harness-memory ingest offer")
struct EnableCommandIngestOfferTests {
    static let header = """
        Found memories to ingest:
          a-proj: 1 file(s)
          b-proj: 1 file(s)

        Note: existing project memories will be MOVED into the estate (source files
        removed after confirmed writes). Estate machinery grades claims over time;
        old secrets should be withdrawn or re-filed restricted after ingest.


        """

    static let all = header + """
          Ingest 1 file(s) from 'a-proj'? [y/N/all]   a-proj: filed 1, matched 0, discarded indexes 0, removed 1, skipped 0
          b-proj: filed 1, matched 0, discarded indexes 0, removed 1, skipped 0

        Ingest complete: filed 2, matched 0, discarded indexes 0, removed 2, skipped 0; declined 0

        """

    static let declined = header + """
          Ingest 1 file(s) from 'a-proj'? [y/N/all]   Skipped 'a-proj'
          Ingest 1 file(s) from 'b-proj'? [y/N/all]   Skipped 'b-proj'

        Ingest complete: filed 0, matched 0, discarded indexes 0, removed 0, skipped 0; declined 2

        """

    static let ingestAllFlag = header + """
          a-proj: filed 1, matched 0, discarded indexes 0, removed 1, skipped 0
          b-proj: filed 1, matched 0, discarded indexes 0, removed 1, skipped 0

        Ingest complete: filed 2, matched 0, discarded indexes 0, removed 2, skipped 0; declined 0

        """

    static let rows: [(name: String, withFixture: Bool, ingestAll: Bool, input: [String?], expected: String)] = [
        ("all", true, false, ["all", nil], all),
        ("n then EOF", true, false, ["n", nil], declined),
        ("no projects dir", false, false, [], "No existing project memories found — nothing to ingest.\n"),
        ("--ingest-all", true, true, [], ingestAllFlag),
    ]

    @Test("runIngestOffer prints the sweep text", arguments: rows)
    func runIngestOfferPrintsSweepText(
        row: (name: String, withFixture: Bool, ingestAll: Bool, input: [String?], expected: String)
    ) async throws {
        let home = FileManager.default.temporaryDirectory
            .appendingPathComponent("ingest-offer-\(UUID().uuidString)", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: home) }
        try FileManager.default.createDirectory(at: home, withIntermediateDirectories: true)
        if row.withFixture {
            let projects = home.appendingPathComponent(".claude/projects", isDirectory: true)
            for (slug, files) in [("a-proj", [("x.md", "x\n")]), ("b-proj", [("y.md", "y\n"), (".hidden", "h\n")])] {
                let memory = projects.appendingPathComponent("\(slug)/memory", isDirectory: true)
                try FileManager.default.createDirectory(at: memory, withIntermediateDirectories: true)
                for (name, body) in files {
                    try body.write(to: memory.appendingPathComponent(name), atomically: true, encoding: .utf8)
                }
            }
        }

        var input = row.input
        var printed = ""
        await EnableCommand.runIngestOffer(
            homeDirectory: home,
            daemon: IngestOfferDaemonStub(),
            ingestAll: row.ingestAll,
            input: { input.isEmpty ? nil : input.removeFirst() },
            output: { printed += $0 }
        )

        #expect(printed == row.expected, "\(row.name)")
    }
}
