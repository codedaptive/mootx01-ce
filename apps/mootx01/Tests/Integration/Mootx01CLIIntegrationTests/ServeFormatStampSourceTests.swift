// ServeFormatStampSourceTests.swift

#if os(macOS)
import Foundation
import Testing

@Suite("Serve format stamp check source pins")
struct ServeFormatStampSourceTests {
    // MARK: Source pins (the `--http auto` hunt and the live-resident refusal)

    /// Read a production function, not a copied fixture. The closing brace at the
    /// declaration's indentation bounds the pin to that function, so a helper or comment
    /// elsewhere in the file cannot stand in for a missing call.
    private static func serveFunctionSource(_ declaration: String) throws -> String {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Sources/mootx01/Commands/ServeCommand.swift")
        let source = try String(contentsOf: url, encoding: .utf8)
        let start = try #require(source.range(of: declaration), "ServeCommand.swift is missing \(declaration)")
        let end = try #require(
            source.range(of: "\n    }\n", range: start.upperBound..<source.endIndex),
            "ServeCommand.swift is missing the end of \(declaration)")
        return String(source[start.upperBound..<end.lowerBound])
    }

    /// Missing statements fail rather than silently satisfying an ordering assertion.
    private static func sourcePosition(_ statement: String, in source: String) throws -> String.Index {
        try #require(source.range(of: statement), "ServeCommand.swift is missing \(statement)").lowerBound
    }

    // `--http auto` cannot be driven in-process: `ServePortHunt` binds real loopback ports
    // to find a free one, and the test cannot choose which are free. The hunt runs in
    // `resolveResidentPort`, called from `run` before the new-estate classification and
    // the stamp check. This pin records that order and the order of the check against the
    // classification and the raw open. Everything after the check is the same code for
    // `--http auto` and `--http <port>`, and the explicit-port tests below cover it.
    @Test("HTTP --http auto hunts its port before the new-estate classification, and the stamp check follows the raw open")
    func httpAutoHuntPrecedesTheStampCheck() throws {
        let run = try Self.serveFunctionSource("func run() async throws {")
        let hunt = try Self.sourcePosition("try Self.resolveResidentPort(flag: http, environment: environment)", in: run)
        let classify = try Self.sourcePosition("let isFirstRun = inMemory || Self.isNewEstate(estate)", in: run)
        let rawOpen = try Self.sourcePosition("storage = try Self.openSQLiteStorage(", in: run)
        let existingCheck = try Self.sourcePosition("if !isFirstRun {", in: run)
        let stampCheck = try Self.sourcePosition("try await Self.requireCurrentEstateFormat(", in: run)

        #expect(hunt < classify, "the --http auto hunt is the step before the classification")
        #expect(classify < rawOpen && rawOpen < existingCheck && existingCheck < stampCheck,
                "the classification, the raw storage open and the existing-estate stamp check must run in that order")
        #expect(!run.contains("LocusKit.Estate.create(") && !run.contains("kit.open("),
                "run must not initialize an estate outside the checked openAndWire path")
    }

    // The live-resident refusal needs a second process whose executable is named mootx01
    // and whose start token matches the marker (`ProcessIdentity.isLiveProcess`,
    // `ResidentMarker.namesLiveResident`). An in-process test cannot start such a process,
    // so the order is read from source: the refusal throws inside its liveness branch, and
    // that branch comes before the marker removal, the marker write and the cleanup.
    @Test("HTTP refuses another live resident before removing, overwriting or registering cleanup of its PID marker")
    func httpSecondResidentRefusalPreservesItsPIDMarker() throws {
        let run = try Self.serveFunctionSource("func run() async throws {")
        let residentGuard = try Self.sourcePosition("if residentPort != nil, onDisk,", in: run)
        let read = try Self.sourcePosition("let existing = ResidentMarker.read(at: pidURL)", in: run)
        let otherProcess = try Self.sourcePosition("existing.pid != ProcessInfo.processInfo.processIdentifier", in: run)
        let liveGuard = try Self.sourcePosition("if existing.namesLiveResident {", in: run)
        let liveEnd = try #require(run.range(of: "\n            }", range: liveGuard..<run.endIndex),
                                   "the live-resident refusal branch must be present")
        let liveBranch = run[liveGuard..<liveEnd.lowerBound]
        let pidRemoval = try Self.sourcePosition("try? FileManager.default.removeItem(at: pidURL)", in: run)
        let markerWrite = try Self.sourcePosition("try? ResidentMarker.current(port: residentPort).write(to: pidURL)", in: run)
        let cleanup = try Self.sourcePosition("defer {", in: run)

        #expect(residentGuard < read && read < otherProcess && otherProcess < liveGuard,
                "the HTTP PID guard must read and identity-check the other resident")
        #expect(liveBranch.contains("throw ExitCode.failure"),
                "another live resident must be refused inside its liveness branch")
        #expect(liveEnd.upperBound < pidRemoval,
                "another live resident must be refused before PID removal")
        #expect(liveEnd.upperBound < markerWrite,
                "another live resident must be refused before marker overwrite")
        #expect(liveEnd.upperBound < cleanup,
                "another live resident must be refused before registering PID cleanup")
    }
}

#endif
