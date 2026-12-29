// CodexMemoryTests+CodexMemoryPaths.swift
//
// State and imports under private MOOT storage: CodexMemoryStore configuration and
// session state, CodexChronicleImporter.
// Part of the Codex memory tests; the suite is declared in CodexMemoryTests.swift.

import Foundation
import Testing
@testable import MootInstallerCore

extension CodexMemoryTests {

    @Test("configuration and session state live under private MOOT storage")
    func secureState() throws {
        let home = try sandbox()
        defer { try? FileManager.default.removeItem(at: home) }
        try CodexMemoryStore.save(CodexMemoryConfiguration(), homeDirectory: home)
        var state = CodexHookState()
        state.observedMOOTWrite = true
        try CodexMemoryStore.saveState(state, sessionID: "thread/unsafe", homeDirectory: home)
        #expect(CodexMemoryStore.load(homeDirectory: home)?.mode == .augment)
        #expect(CodexMemoryStore.loadState(sessionID: "thread/unsafe", homeDirectory: home).observedMOOTWrite)
        let stateURL = CodexMemoryPaths.stateFile(sessionID: "thread/unsafe", homeDirectory: home)
        #expect(!stateURL.lastPathComponent.contains("/"))
        let attrs = try FileManager.default.attributesOfItem(atPath: stateURL.path)
        #expect((attrs[.posixPermissions] as? NSNumber)?.intValue == 0o600)
        CodexMemoryStore.removeState(sessionID: "thread/unsafe", homeDirectory: home)
        #expect(!FileManager.default.fileExists(atPath: stateURL.path))
    }

    @Test("Chronicle import reads Markdown only and deduplicates by SHA-256")
    func chronicleImport() async throws {
        let home = try sandbox()
        defer { try? FileManager.default.removeItem(at: home) }
        let root = home.appendingPathComponent("chronicle")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        try "generated memory".write(to: root.appendingPathComponent("one.md"), atomically: true, encoding: .utf8)
        try Data([0x89, 0x50, 0x4e, 0x47]).write(to: root.appendingPathComponent("capture.png"))
        try "hidden".write(to: root.appendingPathComponent(".hidden.md"), atomically: true, encoding: .utf8)
        let daemon = CodexMemoryMockDaemon()
        let first = await CodexChronicleImporter.run(root: root, homeDirectory: home, daemon: daemon)
        let second = await CodexChronicleImporter.run(root: root, homeDirectory: home, daemon: daemon)
        #expect(first.imported == 1)
        #expect(second.duplicates == 1)
        #expect(daemon.filed.count == 1)
        #expect(daemon.filed[0].location == "codex-chronicle/one.md")
        #expect(daemon.filed[0].content.contains("confirmation: unconfirmed"))
        #expect(daemon.filed[0].content.contains("source_sha256:"))
    }
}

private final class CodexMemoryMockDaemon: DaemonClient, @unchecked Sendable {
    var filed: [(location: String, content: String)] = []
    func fileMemory(location: String, content: String, subject: String, eventTime: Date, kind: String?) async throws -> Bool {
        filed.append((location, content)); return true
    }
    func listMemories(locationPrefix: String) async throws -> [HarnessMemoryRecord] { [] }
    func getMemory(id: String) async throws -> HarnessMemoryRecord? { nil }
    func ping() async -> Bool { true }
}
