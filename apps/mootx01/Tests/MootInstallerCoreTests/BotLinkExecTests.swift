// BotLinkExecTests.swift
//
// MootInstallerCoreTests: the built mootx01 binary exec'd through the
// mootx01-botLink symlink against LoopbackHTTPStub.

import Foundation
import Testing
import Mootx01TestSupport

@testable import MootInstallerCore

// MARK: - Exec tests through the symlink

/// Anchor class for locating the built products directory from the test
/// bundle (Swift Testing has no test class; Bundle(for:) needs one).
private final class BotLinkExecBundleFinder {}

@Suite("BotLink — exec through the mootx01-botLink symlink")
struct BotLinkExecTests {

    /// The built `mootx01` binary, sitting beside the test bundle in the
    /// products directory (SPM builds executable targets for test runs).
    private func builtBinaryURL() throws -> URL {
        let url = Bundle(for: BotLinkExecBundleFinder.self).bundleURL
            .deletingLastPathComponent()
            .appendingPathComponent("mootx01", isDirectory: false)
        try #require(FileManager.default.isExecutableFile(atPath: url.path),
                     "built mootx01 binary not found at \(url.path)")
        return url
    }

    /// Symlink the built binary as `mootx01-botLink` in a temp dir and
    /// return the symlink URL.
    private func makeSymlink() throws -> URL {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("bl1-exec-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let link = dir.appendingPathComponent(ArgvDispatch.botLinkInvocationName, isDirectory: false)
        do {
            try FileManager.default.createSymbolicLink(
                atPath: link.path, withDestinationPath: try builtBinaryURL().path)
        } catch {
            try? FileManager.default.removeItem(at: dir)
            throw error
        }
        return link
    }

    private func exec(_ executable: URL, _ args: [String]) throws -> (status: Int32, stdout: String, stderr: String) {
        let process = Process()
        process.executableURL = executable
        process.arguments = args
        let out = Pipe(), err = Pipe()
        process.standardOutput = out
        process.standardError = err
        // Empty stdin so the exec'd process never inherits or waits on the
        // test runner's stdin.
        process.standardInput = Pipe()
        try process.run()
        let stdoutData = out.fileHandleForReading.readDataToEndOfFile()
        let stderrData = err.fileHandleForReading.readDataToEndOfFile()
        process.waitForExitByPollingIsRunning()
        return (process.terminationStatus,
                String(decoding: stdoutData, as: UTF8.self),
                String(decoding: stderrData, as: UTF8.self))
    }

    @Test("execing <tmp>/mootx01-botLink ping against a stub daemon exits 0 with strict-JSON stdout")
    func execPingThroughSymlink() throws {
        // If ArgumentParser stops accepting the injected array, or
        // BotLinkCommand falls out of either subcommand list, THIS test
        // fails while every pure-array unit test stays green.
        let stub = try LoopbackHTTPStub(responseBody:
            #"{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"pong: estate work [ABC-123] is live — build 1/2"}],"isError":false}}"#)
        defer { stub.stop() }
        let link = try makeSymlink()
        defer { try? FileManager.default.removeItem(at: link.deletingLastPathComponent()) }

        let result = try exec(link, ["ping", "--http", "http://127.0.0.1:\(stub.port)"])
        #expect(result.status == 0)
        let data = Data(result.stdout.utf8)
        let obj = try #require(try JSONSerialization.jsonObject(with: data) as? [String: Any],
                               "stdout must be one strict-JSON value, got: \(result.stdout)")
        #expect(obj["ok"] as? Bool == true)
        #expect(obj["transport"] as? String == "http")
        #expect(obj["estateId"] as? String == "ABC-123")
        #expect(stub.postCount == 1, "exactly one POST for a one-shot ping")
    }

    @Test("execing the symlink with a non-loopback --http exits 64 and the stub sees ZERO requests")
    func execNonLoopbackExits64WithZeroRequests() throws {
        let stub = try LoopbackHTTPStub(responseBody: "{}")
        defer { stub.stop() }
        let link = try makeSymlink()
        defer { try? FileManager.default.removeItem(at: link.deletingLastPathComponent()) }

        let result = try exec(link, ["ping", "--http", "http://example.com"])
        #expect(result.status == 64)
        let obj = try? JSONSerialization.jsonObject(with: Data(result.stdout.utf8)) as? [String: Any]
        #expect(obj?["ok"] as? Bool == false)
        #expect(stub.postCount == 0, "a rejected URL must never produce a request — fails CLOSED")
    }
}
