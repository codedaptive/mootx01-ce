import Testing
import Foundation
import GeniusLocusKit
@testable import aria_mcp

@Suite("aria-mcp binary command line")
struct BinaryCommandLineTests: BinaryRunning {
    /// SPEC §3 item 1, §9 item 1 and §10: help prints usage without opening an estate.
    /// Catches opening the catalog before handling help or printing usage to stderr.
    @Test func helpPrintsTheUsageLineOnStdoutAndOpensNothing() throws {
        let binary = try #require(Self.binaryPath())
        let scratch = try Self.makeScratch()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let run = try Self.runBinary(binary, arguments: ["--help"], scratch: scratch)
        #expect(run.completed)
        #expect(run.reason == .exit)
        #expect(run.status == 0)
        #expect(run.stdout == AriaMCPMain.Arguments.usage + "\n")
        #expect(run.stderr.isEmpty)
        #expect(try FileManager.default.subpathsOfDirectory(atPath: scratch.path).isEmpty)
    }

    /// SPEC §4 items 3–4, §10 and S-14: an unknown live estate is refused.
    /// Catches treating an unregistered name as a valid estate, including in-memory.
    @Test func liveUnknownDbIsRefusedWithExitOne() throws {
        let binary = try #require(Self.binaryPath())
        for arguments in [["--db", "nosuch"], ["--in-memory", "--db", "nosuch"]] {
            let scratch = try Self.makeScratch()
            defer { try? FileManager.default.removeItem(at: scratch) }
            let run = try Self.runBinary(binary, arguments: arguments, scratch: scratch)
            #expect(run.completed)
            #expect(run.reason == .exit)
            #expect(run.status == 1)
            #expect(run.stdout.isEmpty)
            let lines = run.stderr.split(separator: "\n", omittingEmptySubsequences: false)
            #expect(lines.count == 2 && lines.last == "")
            #expect(lines.first?.hasPrefix("ARIA_MCP fatal: ") == true)
            #expect(lines.first?.contains("'nosuch' is not a registered estate") == true)
        }
    }

    /// SPEC §3 item 3 and S-3; INTERFACE §2.3: invalid arguments exit with usage.
    /// Catches reporting a command-line refusal on stdout or with a different exit status.
    @Test func refusedCommandLineExitsOneFromTheBinary() throws {
        let binary = try #require(Self.binaryPath())
        let scratch = try Self.makeScratch()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let run = try Self.runBinary(binary, arguments: ["--bogus"], scratch: scratch)
        #expect(run.completed)
        #expect(run.reason == .exit)
        #expect(run.status == 1)
        #expect(run.stdout.isEmpty)
        #expect(run.stderr == "ARIA_MCP fatal: unexpected argument '--bogus'. " + AriaMCPMain.Arguments.usage + "\n")
        #expect(try FileManager.default.subpathsOfDirectory(atPath: scratch.path).isEmpty)
    }

    /// SPEC §6 item 2 and S-17: a transient open emits no plaintext creation line.
    /// GLK resolves this path as newPlaintextDeclared (EstateOpenPosture+resolveWithKeyOriginForFileCustody.swift:59–64,
    /// EstateEncryption.swift:232). Catches reporting plaintext creation for a transient estate.
    @Test func transientOpeningPrintsNoPlaintextCreationLine() throws {
        let binary = try #require(Self.binaryPath())
        let scratch = try Self.makeScratch()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let estate = scratch.appendingPathComponent("est/x", isDirectory: true)
        let database = EstateRecord(name: "x", directory: estate, kind: .transient).databaseURL
        try FileManager.default.createDirectory(at: database, withIntermediateDirectories: true)
        let run = try Self.runBinary(binary, arguments: ["--db", estate.path], scratch: scratch)
        #expect(run.completed)
        #expect(run.reason == .exit)
        #expect(run.status == 1)
        let lines = run.stderr.split(separator: "\n")
        #expect(lines.contains("ARIA_MCP: transient estate — identity in memory, no federation, no Keychain writes"))
        #expect(lines.contains { $0.hasPrefix("ARIA_MCP fatal: cannot open SQLite at '") })
        #expect(!lines.contains { $0.contains("creating estate UNENCRYPTED") })
    }

    @Test(arguments: [
        ([String](), "bogus"),
        (["--in-memory"], "bogus"),
        (["--db", "nosuch"], "+80"),
        (["--db", "nosuch"], "65536"),
        (["--db", "nosuch"], " 80"),
    ])
    func invalidHTTPPortIsAStartupFailure(arguments: [String], port: String) throws {
        let binary = try #require(Self.binaryPath())
        let scratch = try Self.makeScratch()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let run = try Self.runBinary(binary, arguments: arguments, scratch: scratch,
                                     extraEnvironment: ["MOOTX01_HTTP_PORT": port], timeout: 60)
        #expect(run.completed)
        #expect(run.reason == .exit)
        #expect(run.status == 1)
        #expect(run.stdout.isEmpty)
        #expect(run.stderr == "ARIA_MCP fatal: MOOTX01_HTTP_PORT='\(port)' is not a valid TCP port (0–65535).\n")
        #expect(try FileManager.default.subpathsOfDirectory(atPath: scratch.path).isEmpty)
    }

    @Test func leadingZeroHTTPPortPassesThePortCheck() throws {
        let binary = try #require(Self.binaryPath())
        let scratch = try Self.makeScratch()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let run = try Self.runBinary(binary, arguments: ["--db", "nosuch"], scratch: scratch,
                                     extraEnvironment: ["MOOTX01_HTTP_PORT": "080"], timeout: 60)
        #expect(run.completed)
        #expect(run.reason == .exit)
        #expect(run.status == 1)
        #expect(!run.stderr.contains("is not a valid TCP port"))
        #expect(run.stderr.contains("'nosuch' is not a registered estate"))
    }

    /// ARIA_MCP_SERVER_SPEC §8: stdio serves requests and exits and is reaped on stdin close;
    /// §5 item 2: --in-memory is transient, and the scratch home can be removed after exit.
    /// Catches a missing tool, a child left running or unreaped, or a scratch home that cannot be removed.
    @Test func stdioToolsListNamesFileMemoryAndMemorySearchAndExitsOnStdinClose() throws {
        let binary = try #require(Self.binaryPath())
        let scratch = try Self.makeScratch()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let input = """
        {"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"binary-test","version":"1.0"}}}
        {"jsonrpc":"2.0","method":"notifications/initialized"}
        {"jsonrpc":"2.0","id":2,"method":"tools/list"}

        """
        let run = try Self.runBinary(binary, arguments: ["--in-memory"], scratch: scratch,
                                     stdin: input, timeout: 30)
        #expect(run.completed)
        #expect(run.reason == .exit)
        #expect(run.status == 0)
        #expect(run.pidGone)
        #expect(!run.isRunning)
        try FileManager.default.removeItem(at: scratch)
        #expect(!FileManager.default.fileExists(atPath: scratch.path))
        #expect(run.stderr.contains("IN-MEMORY backend — exists only for this process; served transient: no federation, no charters"))

        let responses = try run.stdout.split(separator: "\n").map {
            try #require(JSONSerialization.jsonObject(with: Data($0.utf8)) as? [String: Any])
        }
        let initialized = try #require(responses.first { $0["id"] as? Int == 1 })
        #expect(initialized["result"] != nil)
        #expect(initialized["error"] == nil)
        let listed = try #require(responses.first { $0["id"] as? Int == 2 })
        let result = try #require(listed["result"] as? [String: Any])
        let tools = try #require(result["tools"] as? [[String: Any]])
        let names = tools.compactMap { $0["name"] as? String }
        #expect(names.contains("moot_file_memory"))
        #expect(names.contains("moot_memory_search"))
    }
}
