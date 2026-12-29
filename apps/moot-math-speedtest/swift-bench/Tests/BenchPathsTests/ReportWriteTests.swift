// BenchPathsTests/ReportWriteTests.swift
//
// Pins fdc-bench report writing: the file write and its diagnostic, and the
// writeReport seam's exit mapping through a controlled write boundary.

import Foundation
import Testing
@testable import BenchPaths

@Suite("Report write")
struct ReportWriteTests {
    private func temporaryFolder() throws -> URL {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        return folder
    }

    /// Missing parents are created and the report bytes are written exactly.
    @Test func fdcBenchCreatesMissingOutParent() throws {
        let folder = try temporaryFolder()
        defer { try? FileManager.default.removeItem(at: folder) }
        let destination = folder.appendingPathComponent("a/b/f.json")
        let data = Data("{}".utf8)

        try writeReportFile(data, to: destination.path)

        #expect(FileManager.default.fileExists(atPath: destination.path))
        #expect(try Data(contentsOf: destination) == data)
    }

    /// An unwritable destination throws, and the diagnostic names the path and the error.
    @Test func fdcBenchUnwritableOutMessageNamesPath() throws {
        let folder = try temporaryFolder()
        defer { try? FileManager.default.removeItem(at: folder) }
        try Data().write(to: folder.appendingPathComponent("blocker"))
        let target = folder.appendingPathComponent("blocker/f.json").path
        let error = try #require(#expect(throws: (any Error).self) {
            try writeReportFile(Data("{}".utf8), to: target)
        })
        let message = cannotWriteMessage(tool: "fdc-bench", destination: target, error: error)
        #expect(message.contains(target))
        #expect(message == "fdc-bench: cannot write \(target): \(error)")
    }

    /// A failed write maps to exit 1 with the full diagnostic.
    @Test func fdcBenchWriteFailureExitsOne() {
        struct Denied: Error, CustomStringConvertible { var description: String { "denied" } }
        #expect(
            writeReport(
                tool: "fdc-bench", to: "/r/f.json", encode: { Data("{}".utf8) },
                write: { _, _ in throw Denied() })
                == ReportWriteFailure(exitCode: 1, message: "fdc-bench: cannot write /r/f.json: denied"))
    }

    /// A successful write returns nil and hands the encoded bytes and destination to the writer once.
    @Test func fdcBenchWriteReportPassesContentsThrough() {
        var calls: [(Data, String)] = []
        let failure = writeReport(
            tool: "fdc-bench", to: "/r/f.json", encode: { Data("{}".utf8) },
            write: { data, destination in calls.append((data, destination)) })
        #expect(failure == nil)
        #expect(calls.count == 1)
        #expect(calls.first?.0 == Data("{}".utf8))
        #expect(calls.first?.1 == "/r/f.json")
    }
}
