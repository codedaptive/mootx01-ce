#if os(macOS)
import Foundation
import Testing

@Suite("ServeEncoderComputeUnits", .catalogScope, .sharesProcessEnvironment, .serialized)
struct ServeEncoderComputeUnitsTests {
    @Test("serve uses the transient estate's encoder settings")
    func serveUsesEstateEncoderSettings() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let directory = scratch.estates.appendingPathComponent("encoder-settings", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        try Data(#"{"encoder":{"compute_unit":"gpu","bulk_compute_unit":"cpu"}}"#.utf8)
            .write(to: directory.appendingPathComponent("config.json"))

        let run = try await FormatStampFixture.withSubjectRiderOff {
            try await FormatStampFixture.withStandardInputAtEnd {
                try await MultiEstateMountCLI.run(["serve", "--db", directory.path], in: scratch, timeout: .seconds(180))
            }
        }
        #expect(!run.timedOut)
        #expect(run.exit == 0, "\(run.stderr)")
        let lines = run.stderr.split(separator: "\n").filter { $0.hasPrefix("mootx01 encoder: estate ") }
        for (lane, unit) in [("recall", "gpu"), ("bulk", "cpu")] {
            #expect(lines.contains { line in
                line.contains(" \(lane) on ") &&
                    (line.contains("(requested \(unit))") ||
                     (!line.contains("(requested ") && line.contains(" \(lane) on \(unit)")))
            }, "missing \(lane) requested \(unit); stderr: \(run.stderr)")
        }
    }
}
#endif
