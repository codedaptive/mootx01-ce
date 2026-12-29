// ClientDetectionTests+IsPresent.swift
//
// MCPClient.isPresent against a sandboxed home: false in an empty sandbox,
// true when the client's probe path exists.

import Testing
@testable import MootInstallerCore
import Foundation

extension ClientDetectionTests {

    // MARK: - isPresent: nil detectPath

    @Test("nil detectPath always returns true regardless of home")
    func nilDetectPathAlwaysPresent() {
        let alwaysWire = MCPClient(
            id: "test", displayName: "Test",
            configPath: "some/path.json", serverName: "test",
            detectPath: nil
        )
        // homeDirectory deliberately points at a non-existent path
        let noSuchDir = URL(fileURLWithPath: "/no/such/path/\(ProcessInfo.processInfo.globallyUniqueString)")
        #expect(alwaysWire.isPresent(homeDirectory: noSuchDir))
    }

    // MARK: - isPresent: Continue (.continue directory)

    @Test("continue isPresent returns false in empty sandbox")
    func continueAbsentInEmptySandbox() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = try requiredClient("continue")
        #expect(!client.isPresent(homeDirectory: home))
    }

    @Test("continue isPresent returns true when .continue directory exists")
    func continuePresentWhenDirectoryExists() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        try FileManager.default.createDirectory(
            at: home.appendingPathComponent(".continue"),
            withIntermediateDirectories: true
        )

        let client = try requiredClient("continue")
        #expect(client.isPresent(homeDirectory: home))
    }

    // MARK: - isPresent: Grok CLI (.grok directory)

    @Test("grok isPresent returns false in empty sandbox")
    func grokAbsentInEmptySandbox() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = try requiredClient("grok")
        #expect(!client.isPresent(homeDirectory: home))
    }

    @Test("grok isPresent returns true when .grok directory exists")
    func grokPresentWhenDirectoryExists() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        try FileManager.default.createDirectory(
            at: home.appendingPathComponent(".grok"),
            withIntermediateDirectories: true
        )

        let client = try requiredClient("grok")
        #expect(client.isPresent(homeDirectory: home))
    }

    // MARK: - isPresent: Claude Code (.claude.json file)

    @Test("claude-code isPresent returns false without .claude.json in empty sandbox")
    func claudeCodeAbsentInEmptySandbox() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = try requiredClient("claude-code")
        #expect(!client.isPresent(homeDirectory: home))
    }

    @Test("claude-code isPresent returns true when .claude.json exists")
    func claudeCodePresentWhenConfigExists() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        try "{}".write(
            to: home.appendingPathComponent(".claude.json"),
            atomically: true,
            encoding: .utf8
        )

        let client = try requiredClient("claude-code")
        #expect(client.isPresent(homeDirectory: home))
    }

    // MARK: - isPresent: Cline (VS Code extension glob)

    @Test("cline isPresent returns false without extensions directory in empty sandbox")
    func clineAbsentInEmptySandbox() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = try requiredClient("cline")
        #expect(!client.isPresent(homeDirectory: home))
    }

    @Test("cline isPresent returns false when extensions directory has no matching entry")
    func clineAbsentWhenExtensionsDirExistsButNoMatch() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        // Create the extensions directory with an unrelated extension
        try FileManager.default.createDirectory(
            at: home.appendingPathComponent(".vscode/extensions/other.extension-1.0.0"),
            withIntermediateDirectories: true
        )

        let client = try requiredClient("cline")
        #expect(!client.isPresent(homeDirectory: home))
    }

    @Test("cline isPresent returns true when saoudrizwan.claude-dev-* extension is present")
    func clinePresentWhenExtensionMatches() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        // Version suffix varies across installs; use a representative version
        try FileManager.default.createDirectory(
            at: home.appendingPathComponent(".vscode/extensions/saoudrizwan.claude-dev-4.1.0"),
            withIntermediateDirectories: true
        )

        let client = try requiredClient("cline")
        #expect(client.isPresent(homeDirectory: home))
    }

    private func makeSandboxHome() throws -> URL {
        let tmp = URL(fileURLWithPath: NSTemporaryDirectory())
            .appendingPathComponent("mootx01-test-\(ProcessInfo.processInfo.globallyUniqueString)")
        try FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
        return tmp
    }
}
