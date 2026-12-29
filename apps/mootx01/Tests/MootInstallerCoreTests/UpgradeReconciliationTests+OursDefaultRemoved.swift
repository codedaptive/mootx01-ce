// UpgradeReconciliationTests+OursDefaultRemoved.swift
//
// MootInstallerCoreTests: UpgradeReconciliationTests' Codex direct-entry cleanup tests
// where the installer's own default entry is removed, and the not-owner gate.

import Testing
import Foundation
@testable import MootInstallerCore

extension UpgradeReconciliationTests {

    @Test("control: the installer's own default HTTP entry IS removed, with backup")
    func oursDefaultHTTPEntryIsRemoved() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try makeCodexPluginOwner(home: home, table: """
            [mcp_servers.mootx01]
            url = "http://127.0.0.1:\(MootPaths.defaultResidentPort)"
            """)
        let before = try codexConfigText(home: home)

        let outcome = Installer.cleanupRedundantCodexDirectEntry(homeDirectory: home)

        #expect(outcome == .removed,
                "normal reconciliation must still collapse a redundant default entry")
        let after = try codexConfigText(home: home)
        #expect(!after.contains("[mcp_servers.mootx01]"),
                "the redundant table must be gone")
        #expect(after.contains("[plugins."),
                "unrelated tables must be preserved")
        let backup = home.appendingPathComponent(".codex/config.toml.mootx01-backup")
        #expect(try String(contentsOf: backup, encoding: .utf8) == before,
                "the backup must carry the pre-removal file")
    }

    @Test("control: the installer's own default stdio entry IS removed")
    func oursDefaultStdioEntryIsRemoved() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        // The exact shape mergeIntoTOMLConfig writes for directStdio: binary
        // path ending in mootx01, serve args, MOOTX01_HTTP_PORT env (not an
        // override key).
        try makeCodexPluginOwner(home: home, table: """
            [mcp_servers.mootx01]
            command = "/Users/dev/.mootx01/bin/mootx01"
            args = ["serve"]
            env = { MOOTX01_HTTP_PORT = "" }
            """)

        let outcome = Installer.cleanupRedundantCodexDirectEntry(homeDirectory: home)

        #expect(outcome == .removed)
        #expect(try !codexConfigText(home: home).contains("[mcp_servers.mootx01]"))
    }

    // CRLF twin of the LF default-HTTP control test earlier in this file. The Swift TOML helpers split on
    // "\n", so a CRLF header keeps its trailing "\r"; they must trim it so the
    // managed entry is classified and removed. The expected bytes are the Rust
    // reference output of codex_cleanup_removes_crlf_managed_entry (depth/apply_codex_plugin_tests.rs).
    @Test("codexCleanupRemovesCrlfManagedEntry: a CRLF config with the managed default entry is cleaned up to the Rust reference bytes")
    func codexCleanupRemovesCrlfManagedEntry() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeCodexConfig(home: home, text: "model = \"test\"\r\n[plugins.\"mootx01@mootx01\"]\r\nenabled = true\r\n[mcp_servers.mootx01]\r\nurl = \"http://127.0.0.1:4242\"\r\n[other]\r\nx = true\r\n")
        try writeCodexPluginCache(home: home)
        let before = try codexConfigText(home: home)

        let outcome = Installer.cleanupRedundantCodexDirectEntry(homeDirectory: home)

        #expect(outcome == .removed,
                "a CRLF managed default entry must be recognized and collapsed")
        let after = try codexConfigText(home: home)
        #expect(after == "model = \"test\"\r\n[plugins.\"mootx01@mootx01\"]\r\nenabled = true\r\n[other]\r\nx = true\r\n",
                "only the managed table is dropped; CRLF lines of other tables stay byte-identical (Rust reference bytes)")
        let backup = home.appendingPathComponent(".codex/config.toml.mootx01-backup")
        #expect(try String(contentsOf: backup, encoding: .utf8) == before,
                "the backup must carry the pre-cleanup file")
    }

    @Test("a disabled or uninstalled plugin never triggers cleanup")
    func pluginNotOwnerLeavesEntry() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        // Plugin registered but enabled = false — the direct entry may be
        // the client's ONLY working connection.
        try writeCodexConfig(home: home, text: """
            [plugins."mootx01@mootx01"]
            enabled = false

            [mcp_servers.mootx01]
            url = "http://127.0.0.1:\(MootPaths.defaultResidentPort)"
            """)
        try writeCodexPluginCache(home: home)
        let before = try codexConfigText(home: home)

        let outcome = Installer.cleanupRedundantCodexDirectEntry(homeDirectory: home)

        #expect(outcome == .pluginNotOwner)
        #expect(try codexConfigText(home: home) == before)
    }
}
