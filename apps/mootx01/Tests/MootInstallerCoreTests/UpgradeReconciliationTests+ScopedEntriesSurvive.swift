// UpgradeReconciliationTests+ScopedEntriesSurvive.swift
//
// MootInstallerCoreTests: UpgradeReconciliationTests' Codex direct-entry cleanup tests
// where a foreign-shaped, scoped or unparseable entry survives.

import Testing
import Foundation
@testable import MootInstallerCore

extension UpgradeReconciliationTests {

    // MARK: - Codex direct-entry cleanup ownership gate

    @Test("an entry not shaped like ours (unowned) survives cleanup")
    func foreignShapedEntrySurvives() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try makeCodexPluginOwner(home: home, table: """
            [mcp_servers.mootx01]
            command = "/usr/local/bin/somebody-elses-server"
            args = ["serve"]
            """)
        let before = try codexConfigText(home: home)

        let outcome = Installer.cleanupRedundantCodexDirectEntry(homeDirectory: home)

        guard case .retainedForeign = outcome else {
            Issue.record("expected .retainedForeign, got \(outcome)"); return
        }
        #expect(try codexConfigText(home: home) == before,
                "a foreign-shaped entry must survive cleanup byte-identically")
        #expect(!FileManager.default.fileExists(
            atPath: home.appendingPathComponent(".codex/config.toml.mootx01-backup").path),
                "no backup may be written when nothing is removed")
    }

    @Test("an entry scoped via a --db args override survives cleanup")
    func dbArgsScopedEntrySurvives() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try makeCodexPluginOwner(home: home, table: """
            [mcp_servers.mootx01]
            command = "/Users/dev/.mootx01/bin/mootx01"
            args = ["serve", "--db", "work"]
            """)
        let before = try codexConfigText(home: home)

        let outcome = Installer.cleanupRedundantCodexDirectEntry(homeDirectory: home)

        guard case let .retainedForeign(reason) = outcome else {
            Issue.record("expected .retainedForeign, got \(outcome)"); return
        }
        #expect(reason.contains("--db"))
        #expect(try codexConfigText(home: home) == before)
    }

    @Test("an entry scoped via an equals-form --db=<name> override survives cleanup")
    func dbEqualsFormScopedEntrySurvives() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        // ArgumentParser accepts both `--db work` and `--db=work`; the
        // classifier must treat both as an estate override on the JSON and TOML paths.
        try makeCodexPluginOwner(home: home, table: """
            [mcp_servers.mootx01]
            command = "/Users/dev/.mootx01/bin/mootx01"
            args = ["serve", "--db=work"]
            """)
        let before = try codexConfigText(home: home)

        let outcome = Installer.cleanupRedundantCodexDirectEntry(homeDirectory: home)

        guard case let .retainedForeign(reason) = outcome else {
            Issue.record("expected .retainedForeign, got \(outcome)"); return
        }
        #expect(reason.contains("--db"))
        #expect(try codexConfigText(home: home) == before)
    }

    @Test("an env child table selects no estate; a redundant entry carrying one is still removed")
    func envChildTableDoesNotProtectEntry() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try makeCodexPluginOwner(home: home, table: """
            [mcp_servers.mootx01]
            command = "/Users/dev/.mootx01/bin/mootx01"
            args = ["serve"]

            [mcp_servers.mootx01.env]
            MOOTX01_HTTP_PORT = "4242"
            """)

        let outcome = Installer.cleanupRedundantCodexDirectEntry(homeDirectory: home)

        if case .retainedForeign = outcome {
            Issue.record("an env table must not protect a default-estate entry; got \(outcome)")
        }
        #expect(!(try codexConfigText(home: home)).contains("[mcp_servers.mootx01]"))
    }

    @Test("a non-default-port URL entry survives cleanup")
    func nonDefaultPortURLEntrySurvives() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try makeCodexPluginOwner(home: home, table: """
            [mcp_servers.mootx01]
            url = "http://127.0.0.1:9999"
            """)
        let before = try codexConfigText(home: home)

        let outcome = Installer.cleanupRedundantCodexDirectEntry(homeDirectory: home)

        guard case .retainedForeign = outcome else {
            Issue.record("expected .retainedForeign, got \(outcome)"); return
        }
        #expect(try codexConfigText(home: home) == before,
                "a deliberately-scoped daemon endpoint must never be auto-removed")
    }

    @Test("a table that cannot be parsed is retained, never removed")
    func unparseableEntrySurvives() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try makeCodexPluginOwner(home: home, table: """
            [mcp_servers.mootx01]
            command = \"\"\"multi
            line\"\"\"
            """)
        let before = try codexConfigText(home: home)

        let outcome = Installer.cleanupRedundantCodexDirectEntry(homeDirectory: home)

        guard case let .retainedForeign(reason) = outcome else {
            Issue.record("expected .retainedForeign, got \(outcome)"); return
        }
        #expect(reason.contains("could not be parsed"))
        #expect(try codexConfigText(home: home) == before,
                "parse failure must fail toward leaving configuration alone")
    }
}
