// PluginDedupeTests+CodexLineEndings.swift
//
// MootInstallerCoreTests: PluginDedupeTests' CRLF and mixed line-ending config.toml tests.

import Testing
import Foundation
@testable import MootInstallerCore

extension PluginDedupeTests {

    // MARK: - Codex line endings (CRLF config.toml)
    //
    // A config.toml may use Windows line endings ("\r\n"). The reader must
    // strip the "\r" from headers and values, so these CRLF and mixed-ending
    // fixtures read like their LF twins. The Rust twins are in rust/src/core/mcp_ownership/ (is_codex_plugin_enabled_tests.rs and the other *_tests.rs).

    @Test("a CRLF config.toml enables the Codex plugin, as its LF twin does")
    func codexPluginEnabledReadsCrlfConfig() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeCodexConfig(home: home, text: [
            "[plugins.\"\(pluginID)\"]",
            "enabled = true",
            "",
        ].joined(separator: "\r\n"))
        #expect(PluginDetector.isCodexPluginEnabled(pluginID: pluginID, homeDirectory: home),
                "CRLF table header and value must read as enabled")
    }

    @Test("a CRLF config.toml with enabled = false does not enable the Codex plugin")
    func codexPluginDisabledReadsCrlfConfig() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeCodexConfig(home: home, text: [
            "[plugins.\"\(pluginID)\"]",
            "enabled = false",
            "",
        ].joined(separator: "\r\n"))
        #expect(!PluginDetector.isCodexPluginEnabled(pluginID: pluginID, homeDirectory: home),
                "a CRLF false value must not read as enabled")
    }

    @Test("mixed line endings in either order still enable the Codex plugin")
    func codexPluginEnabledReadsMixedLineEnds() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeCodexConfig(home: home, text: "[plugins.\"\(pluginID)\"]\r\nenabled = true\n")
        #expect(PluginDetector.isCodexPluginEnabled(pluginID: pluginID, homeDirectory: home),
                "CRLF header with LF value must read as enabled")
        try writeCodexConfig(home: home, text: "[plugins.\"\(pluginID)\"]\nenabled = true\r\n")
        #expect(PluginDetector.isCodexPluginEnabled(pluginID: pluginID, homeDirectory: home),
                "LF header with CRLF value must read as enabled")
    }
}
