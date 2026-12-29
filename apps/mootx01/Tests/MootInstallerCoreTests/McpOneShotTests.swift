// McpOneShotTests.swift
//
// MootInstallerCoreTests: McpOneShot's generalized subprocess JSON-RPC
// path, driven by a fake `serve` shell script that speaks canned
// newline-delimited JSON-RPC, and the fake-serve helpers only this suite uses.
//
// One behaviour's tests (the McpOneShot subprocess path), kept together under the small-files test rule.

import Foundation
import Testing

@testable import MootInstallerCore

// MARK: - Subprocess stub helpers

/// Write an executable shell script that plays the `mootx01 serve` role:
/// reads newline-delimited JSON-RPC frames from stdin and answers with the
/// canned response lines wired per method substring. Exits on stdin EOF,
/// exactly like the real serve loop.
private func makeFakeServe(_ caseLines: String) throws -> URL {
    let body = """
    #!/bin/sh
    while read line; do
      case "$line" in
    \(caseLines)
      esac
    done
    """
    let dir = FileManager.default.temporaryDirectory
        .appendingPathComponent("bl1-fake-serve-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    let script = dir.appendingPathComponent("fake-serve.sh", isDirectory: false)
    do {
        try body.write(to: script, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: script.path)
    } catch {
        try? FileManager.default.removeItem(at: dir)
        throw error
    }
    return script
}

private func cleanupFakeServe(_ script: URL) {
    try? FileManager.default.removeItem(at: script.deletingLastPathComponent())
}

// MARK: - McpOneShot (generalized subprocess path)

@Suite("McpOneShot — generalized subprocess JSON-RPC")
struct McpOneShotTests {

    struct FrameRow: Sendable, CustomTestStringConvertible {
        let id: Int?
        let method: String
        let params: [String: String]
        let expected: String
        var testDescription: String { method }
    }

    @Test("encodeFrame writes the JSON-RPC 2.0 frame bytes", arguments: [
        FrameRow(id: 9, method: "tools/call", params: ["name": "moot_x"],
                 expected: #"{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"moot_x"}}"#),
        FrameRow(id: nil, method: "initialized", params: [:],
                 expected: #"{"jsonrpc":"2.0","method":"initialized","params":{}}"#),
    ])
    func encodeFrameBytes(_ row: FrameRow) {
        #expect(McpOneShot.encodeFrame(id: row.id, method: row.method, params: row.params) == row.expected)
    }

    @Test("tools/list drives the subprocess path against a stub serve")
    func toolsListThroughSubprocessStub() async throws {
        // tools/list case first: the `initialized` notification contains the
        // substring "initialize", so the initialize arm must come after any
        // more-specific match and double-firing on it is harmless (the reader
        // matches by response id, not by line count).
        let script = try makeFakeServe("""
            *tools/list*) echo '{"jsonrpc":"2.0","id":7,"result":{"tools":[{"name":"moot_estate_ping","description":"liveness"}]}}' ;;
            *initialize*) echo '{"jsonrpc":"2.0","id":1,"result":{}}' ;;
        """)
        defer { cleanupFakeServe(script) }

        let frame = McpOneShot.encodeFrame(id: 7, method: "tools/list", params: [:])
        let response = try await McpOneShot.subprocessCall(
            binaryPath: script.path,
            serveArgs: ["serve"],
            frame: frame,
            expectID: 7,
            clientName: "bl1-test",
            settle: .none
        )
        let result = try #require(response?["result"] as? [String: Any])
        let tools = try #require(result["tools"] as? [[String: Any]])
        #expect(tools.count == 1)
        #expect(tools.first?["name"] as? String == "moot_estate_ping")
    }

    @Test("a notification frame (nil expectID) returns nil and does not wait for a response")
    func notificationFrameReturnsNil() async throws {
        let script = try makeFakeServe("""
            *initialize*) echo '{"jsonrpc":"2.0","id":1,"result":{}}' ;;
        """)
        defer { cleanupFakeServe(script) }

        let frame = McpOneShot.encodeFrame(
            id: nil, method: "notifications/cancelled", params: [:])
        let response = try await McpOneShot.subprocessCall(
            binaryPath: script.path,
            serveArgs: ["serve"],
            frame: frame,
            expectID: nil,
            clientName: "bl1-test",
            settle: .none
        )
        #expect(response == nil, "a notification has no response frame")
    }

    @Test("no matching response id throws noResponse")
    func missingResponseThrows() async throws {
        let script = try makeFakeServe("""
            *initialize*) echo '{"jsonrpc":"2.0","id":1,"result":{}}' ;;
        """)
        defer { cleanupFakeServe(script) }

        let frame = McpOneShot.encodeFrame(id: 9, method: "tools/call", params: ["name": "moot_x"])
        await #expect(throws: McpOneShotError.self) {
            _ = try await McpOneShot.subprocessCall(
                binaryPath: script.path,
                serveArgs: ["serve"],
                frame: frame,
                expectID: 9,
                clientName: "bl1-test",
                settle: .none
            )
        }
    }

    /// A frame written to a subprocess that closed its stdin is
    /// `writeFailed`, never a SIGPIPE that would end this test process. The
    /// stub signals stdin closure with a flag file; the test-only readiness
    /// wait keeps the second frame behind that event without a settle sleep.
    @Test("a frame written to a subprocess that closed its stdin is writeFailed, never SIGPIPE")
    func writeToADeadSubprocessIsTyped() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("bl1-closed-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let script = dir.appendingPathComponent("closed-serve.sh")
        let closedFlag = dir.appendingPathComponent("stdin-closed")
        try "#!/bin/sh\nexec 0<&-\n: > \"\(closedFlag.path)\"\nexec sleep 3\n".write(to: script, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: script.path)
        do {
            _ = try await McpOneShot.subprocessCall(binaryPath: script.path, serveArgs: ["serve"],
                frame: McpOneShot.encodeFrame(id: 2, method: "tools/list", params: [:] as [String: Any]),
                expectID: 2, clientName: "bl1-test",
                settle: McpOneShot.Settle(afterInitialize: .zero, afterCall: .zero, afterInitializeWait: {
                    let clock = ContinuousClock()
                    let deadline = clock.now.advanced(by: .seconds(2))
                    while !FileManager.default.fileExists(atPath: closedFlag.path) {
                        guard clock.now < deadline else {
                            Issue.record("the subprocess did not signal stdin closure before the deadline")
                            throw CocoaError(.fileReadUnknown)
                        }
                        await Task.yield()
                    }
                }))
            Issue.record("a subprocess that closed its stdin answered")
        } catch let error as McpOneShotError {
            guard case .writeFailed = error else { Issue.record("expected writeFailed, got \(error)"); return }
        }
    }

    @Test("string response ids match string expectIDs (rpc escape-hatch parity)")
    func stringIDMatch() async throws {
        let script = try makeFakeServe("""
            *tools/call*) echo '{"jsonrpc":"2.0","id":"abc","result":{"content":[],"isError":false}}' ;;
            *initialize*) echo '{"jsonrpc":"2.0","id":1,"result":{}}' ;;
        """)
        defer { cleanupFakeServe(script) }

        let frame = #"{"jsonrpc":"2.0","id":"abc","method":"tools/call","params":{"name":"moot_estate_ping","arguments":{}}}"#
        let response = try await McpOneShot.subprocessCall(
            binaryPath: script.path,
            serveArgs: ["serve"],
            frame: frame,
            expectID: "abc",
            clientName: "bl1-test",
            settle: .none
        )
        #expect(response?["result"] is [String: Any])
    }
}
