import Testing
import Foundation

@Suite("aria-mcp frozen in-memory and HTTP refusal")
struct FrozenInMemoryRefusalTests: BinaryRunning {
    private static let refusal = "ARIA_MCP fatal: frozen mode requires an existing estate over stdio."

    @Test func frozenInMemoryExitsBeforeCatalogWrites() throws {
        try Self.assertFrozenRefusal(arguments: ["--in-memory"])
    }

    @Test func frozenInMemoryRefusalPrecedesUnknownDb() throws {
        try Self.assertFrozenRefusal(arguments: ["--in-memory", "--db", "nosuch"])
    }

    /// Binary-level: frozen with `MOOTX01_HTTP_PORT` and no arguments exits 1
    /// before the catalog open. Rust's twin is `frozen_with_http_port_exits_before_catalog_writes`.
    @Test func frozenWithHTTPPortExitsBeforeCatalogWrites() throws {
        try Self.assertFrozenRefusal(arguments: [], extraEnvironment: ["MOOTX01_HTTP_PORT": "8080"])
    }

    private static func assertFrozenRefusal(
        arguments: [String],
        extraEnvironment: [String: String] = [:]
    ) throws {
        let binary = try #require(Self.binaryPath(), "The test build must provide its aria-mcp executable")
        let scratch = try Self.makeScratch()
        defer { try? FileManager.default.removeItem(at: scratch) }

        var environment = ["MOOTX01_FROZEN": "1"]
        environment.merge(extraEnvironment) { _, extra in extra }
        let run = try Self.runBinary(binary, arguments: arguments, scratch: scratch,
                                     extraEnvironment: environment)

        #expect(run.completed, "aria-mcp exceeded ten seconds: \(run.stderr)")
        #expect(run.reason == .exit)
        #expect(run.status == 1, "stderr: \(run.stderr)")
        #expect(run.stderr == Self.refusal + "\n")
        #expect(run.stdout.isEmpty)
        let entries = try FileManager.default.contentsOfDirectory(atPath: scratch.path)
        #expect(entries.isEmpty, "startup wrote to scratch: \(entries)")
    }
}
