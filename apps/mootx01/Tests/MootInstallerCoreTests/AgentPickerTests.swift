import Testing
import Foundation
@testable import MootInstallerCore

@Suite("AgentPicker")
struct AgentPickerTests {

    @Test("pick with target 'claude-desktop' returns that client")
    func pickExplicitSingle() throws {
        let home = makeSandboxHome()
        defer { cleanupSandbox(home) }

        let result = try AgentPicker.pick(yes: false, target: "claude-desktop", purpose: .install, homeDirectory: home)
        #expect(result.count == 1)
        #expect(result.first?.id == "claude-desktop")
    }

    @Test("pick with target 'claude-desktop,cursor' returns both clients")
    func pickExplicitMultiple() throws {
        let home = makeSandboxHome()
        defer { cleanupSandbox(home) }

        let result = try AgentPicker.pick(yes: false, target: "claude-desktop,cursor", purpose: .install, homeDirectory: home)
        let ids = result.map { $0.id }
        #expect(ids.contains("claude-desktop"))
        #expect(ids.contains("cursor"))
        #expect(result.count == 2)
    }

    @Test("pick with unknown target id throws unknownClient error")
    func pickUnknownClientThrows() {
        let home = makeSandboxHome()
        defer { cleanupSandbox(home) }

        #expect(throws: AgentPickerError.self) {
            _ = try AgentPicker.pick(yes: false, target: "nonexistent", purpose: .install, homeDirectory: home)
        }
    }

    @Test("pick with target handles whitespace around commas")
    func pickExplicitWithWhitespace() throws {
        let home = makeSandboxHome()
        defer { cleanupSandbox(home) }

        let result = try AgentPicker.pick(yes: false, target: "claude-desktop , cursor", purpose: .install, homeDirectory: home)
        #expect(result.count == 2)
    }

    func plantDetectedClaudeCodeAndWiredContinue(_ home: URL) throws {
        try "{}".write(
            to: home.appendingPathComponent(".claude.json"),
            atomically: true, encoding: .utf8
        )
        let continueServers = home.appendingPathComponent(".continue/mcpServers")
        try FileManager.default.createDirectory(at: continueServers, withIntermediateDirectories: true)
        try "name: mootx01\n".write(
            to: continueServers.appendingPathComponent("mootx01.yaml"),
            atomically: true, encoding: .utf8
        )
    }

    func makeSandboxHome() -> URL {
        let tmp = URL(fileURLWithPath: NSTemporaryDirectory())
            .appendingPathComponent("agentpicker-test-\(UUID().uuidString)")
        try? FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
        return tmp
    }
}
