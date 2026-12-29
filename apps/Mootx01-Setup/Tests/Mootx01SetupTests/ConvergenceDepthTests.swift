// ConvergenceDepthTests.swift
//
// Unit tests for convergence: the detect-time predicate (a direct entry or an
// owning plugin makes a client already wired), client rows and pre-selection,
// depth (plugin when a plugin owns the connection, server otherwise), grouping,
// the English-default message fallback, string table and bundle lookup. The
// suite's outcome and sequential-install tests are in
// SetupViewModel+ConvergenceOutcomeTests.swift, its message-line tests in
// SetupViewModel+ConvergenceMessageTests.swift.
// PluginDetector's ownership, enabled flag and Codex signal rules are tested by
// MootInstallerCore's tests.
//
// Tests that read plugin state inject a temporary home directory, keeping those
// reads separate from the real ~/.claude and ~/.codex directories.

import Foundation
import Testing
import MootInstallerCore
@testable import Mootx01Setup

@Suite("SetupViewModel convergence depth")
struct ConvergenceDepthTests {

    // MARK: - Fixtures

    private func client(_ id: String) -> MCPClient {
        guard let found = MCPClients.supported.first(where: { $0.id == id }) else {
            fatalError("test fixture references an unknown client id: \(id)")
        }
        return found
    }

    /// A detected client whose already-wired flag is `wired`. Selection is not
    /// part of the convergence rules, so it stays false.
    private func item(_ id: String, wired: Bool) -> ClientItem {
        ClientItem(client: client(id), isSelected: false, isDetected: true, isAlreadyWired: wired)
    }

    /// Runs `body` with a fresh temporary home directory and removes it
    /// afterwards, including when `body` throws.
    private func withTempHome<T>(_ body: (URL) throws -> T) throws -> T {
        let home = FileManager.default.temporaryDirectory
            .appendingPathComponent("setup-convergence-depth-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: home, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: home) }
        return try body(home)
    }

    /// Writes the Claude Code plugin fixture: an installed entry in
    /// `.claude/plugins/installed_plugins.json` and an `enabledPlugins` flag in
    /// `.claude/settings.json`. Claude Code ownership requires both installation
    /// and an enabled flag.
    private func writeClaudePlugin(home: URL, enabled: Bool) throws {
        let claude = home.appendingPathComponent(".claude", isDirectory: true)
        let plugins = claude.appendingPathComponent("plugins", isDirectory: true)
        try FileManager.default.createDirectory(at: plugins, withIntermediateDirectories: true)
        let installed = #"{"version":2,"plugins":{"mootx01@mootx01":[{"scope":"user","installPath":"/x","version":"1.0.0"}]}}"#
        try installed.write(to: plugins.appendingPathComponent("installed_plugins.json"),
                            atomically: true, encoding: .utf8)
        // Interpolating a Bool renders the JSON literal true or false.
        let settings = "{\"enabledPlugins\":{\"mootx01@mootx01\":\(enabled)}}"
        try settings.write(to: claude.appendingPathComponent("settings.json"),
                           atomically: true, encoding: .utf8)
    }

    /// Writes a direct mootx01 entry into `.claude.json`, the file `wired()`
    /// reads for Claude Code. `wired()` checks only that the server key exists.
    private func writeClaudeDirectEntry(home: URL) throws {
        try #"{"mcpServers":{"mootx01":{}}}"#.write(
            to: home.appendingPathComponent(".claude.json"), atomically: true, encoding: .utf8)
    }

    // MARK: - Detect-time predicate (isAlreadyWired)

    @Test("direct entry only: claude-code is already wired, with no plugin installed")
    func directClaudeEntryAloneIsAlreadyWired() throws {
        try withTempHome { home in
            try writeClaudeDirectEntry(home: home)
            #expect(SetupViewModel.isAlreadyWired(client("claude-code"), homeDirectory: home))
        }
    }

    @Test("plugin only: claude-code is already wired when its plugin is installed and enabled, with no direct entry")
    func pluginOwnedClaudeCodeIsAlreadyWired() throws {
        try withTempHome { home in
            try writeClaudePlugin(home: home, enabled: true)
            // The direct-entry arm must be false here, so the plugin arm alone makes the predicate true.
            #expect(!client("claude-code").wired(homeDirectory: home))
            #expect(SetupViewModel.isAlreadyWired(client("claude-code"), homeDirectory: home))
        }
    }

    @Test("neither a direct entry nor an owning plugin: claude-code and codex are not already wired")
    func emptyHomeIsNotAlreadyWired() throws {
        try withTempHome { home in
            #expect(!SetupViewModel.isAlreadyWired(client("claude-code"), homeDirectory: home))
            #expect(!SetupViewModel.isAlreadyWired(client("codex"), homeDirectory: home))
        }
    }

    // MARK: - Detect-time client rows

    @Test("plugin-owned-only client row is already wired and not preselected")
    func pluginOwnedClientItemIsAlreadyWiredAndDeselected() throws {
        try withTempHome { home in
            try writeClaudePlugin(home: home, enabled: true)
            try "{}".write(to: home.appendingPathComponent(".claude.json"),
                           atomically: true, encoding: .utf8)
            let claude = client("claude-code")
            #expect(!claude.wired(homeDirectory: home))
            let items = SetupViewModel.clientItems(for: [claude], homeDirectory: home)
            #expect(items.count == 1)
            let row = try #require(items.first)
            #expect(row.id == "claude-code")
            #expect(row.isDetected)
            #expect(row.isAlreadyWired)
            #expect(!row.isSelected)
        }
    }

    @Test("detected client row without a direct entry or owning plugin is preselected")
    func detectedUnwiredClientItemIsSelected() throws {
        try withTempHome { home in
            try "{}".write(to: home.appendingPathComponent(".claude.json"),
                           atomically: true, encoding: .utf8)
            let items = SetupViewModel.clientItems(for: [client("claude-code")], homeDirectory: home)
            #expect(items.count == 1)
            let row = try #require(items.first)
            #expect(row.id == "claude-code")
            #expect(row.isDetected)
            #expect(!row.isAlreadyWired)
            #expect(row.isSelected)
        }
    }

    // MARK: - Depth

    @Test("claude-code: plugin installed and enabled converges at plugin depth")
    func claudeCodePluginInstalledAndEnabledIsPlugin() throws {
        try withTempHome { home in
            try writeClaudePlugin(home: home, enabled: true)
            #expect(SetupViewModel.convergenceDepth(forClientID: "claude-code", homeDirectory: home) == .plugin)
        }
    }

    @Test("empty home: claude-code and codex both converge at server depth")
    func emptyHomeIsServerForClaudeCodeAndCodex() throws {
        try withTempHome { home in
            #expect(SetupViewModel.convergenceDepth(forClientID: "claude-code", homeDirectory: home) == .server)
            #expect(SetupViewModel.convergenceDepth(forClientID: "codex", homeDirectory: home) == .server)
        }
    }

    // MARK: - Groups

    @Test("mixed wired clients: plugin group first, then server group; an unwired client is excluded")
    func groupsPutPluginFirstAndExcludeUnwired() throws {
        try withTempHome { home in
            try writeClaudePlugin(home: home, enabled: true)
            let items = [
                item("cursor", wired: true),
                item("claude-code", wired: true),
                item("codex", wired: false),
            ]
            #expect(SetupViewModel.convergenceGroups(for: items, homeDirectory: home) == [
                ConvergenceGroup(depth: .plugin, clientIDs: ["claude-code"], displayNames: [client("claude-code").displayName]),
                ConvergenceGroup(depth: .server, clientIDs: ["cursor"], displayNames: [client("cursor").displayName]),
            ])
        }
    }

    @Test("a group keeps the clients' own order; with no plugin-owned client the plugin group is omitted")
    func serverGroupKeepsClientOrderAndPluginGroupOmitted() throws {
        try withTempHome { home in
            let items = [
                item("codex", wired: true),
                item("cursor", wired: true),
                item("claude-code", wired: true),
            ]
            #expect(SetupViewModel.convergenceGroups(for: items, homeDirectory: home) == [
                ConvergenceGroup(depth: .server,
                                 clientIDs: ["codex", "cursor", "claude-code"],
                                 displayNames: [client("codex").displayName, client("cursor").displayName, client("claude-code").displayName]),
            ])
        }
    }

    @Test("only plugin-owned clients wired: the server group is omitted")
    func serverGroupOmittedWhenEmpty() throws {
        try withTempHome { home in
            try writeClaudePlugin(home: home, enabled: true)
            let items = [item("claude-code", wired: true)]
            #expect(SetupViewModel.convergenceGroups(for: items, homeDirectory: home) == [
                ConvergenceGroup(depth: .plugin, clientIDs: ["claude-code"], displayNames: [client("claude-code").displayName]),
            ])
        }
    }

    @Test("a plugin-owned client the predicate marks wired is a convergence target in the plugin group")
    func pluginOwnedOnlyClientIsTargetInPluginGroup() throws {
        try withTempHome { home in
            try writeClaudePlugin(home: home, enabled: true)
            let claude = client("claude-code")
            // Built the way detect() builds each item: the predicate sets isAlreadyWired.
            let items = [ClientItem(
                client: claude, isSelected: false, isDetected: true,
                isAlreadyWired: SetupViewModel.isAlreadyWired(claude, homeDirectory: home))]
            #expect(SetupViewModel.convergenceTargetIDs(for: items) == ["claude-code"])
            #expect(SetupViewModel.convergenceGroups(for: items, homeDirectory: home) == [
                ConvergenceGroup(depth: .plugin, clientIDs: ["claude-code"], displayNames: [client("claude-code").displayName]),
            ])
        }
    }

    @Test("nothing wired: no groups at all")
    func nothingWiredIsNoGroups() throws {
        try withTempHome { home in
            let items = [item("claude-code", wired: false), item("cursor", wired: false)]
            #expect(SetupViewModel.convergenceGroups(for: items, homeDirectory: home).isEmpty)
        }
    }

    // MARK: - Message lines

    @Test("a bundle without Localizable.strings renders the English success and issue defaults")
    func missingStringTableUsesEnglishDefaults() throws {
        try withTempHome { home in
            let emptyBundle = try #require(Bundle(url: home))
            #expect(emptyBundle.url(forResource: "Localizable", withExtension: "strings") == nil)
            let locale = Locale(identifier: "en")
            let vectors: [(ConvergenceOutcome, [String])] = [
                (.reinstalled([
                    ConvergedClient(displayName: "Claude Code", depth: .plugin),
                    ConvergedClient(displayName: "Cursor", depth: .server),
                ]), [
                    "reinstalled match existing settings: Claude Code (plugin) and Cursor (server)",
                    "run mootx01 install to change settings level",
                ]),
                (.issue(["mootx01 install exited 1", "boom"]), [
                    "Could not reinstall existing connections:", "mootx01 install exited 1", "boom",
                ]),
                (.partial(reinstalled: [ConvergedClient(displayName: "Cursor", depth: .server)],
                          issue: ["mootx01 install exited 1", "boom"]), [
                    "reinstalled match existing settings: Cursor (server)",
                    "run mootx01 install to change settings level",
                    "Could not reinstall existing connections:", "mootx01 install exited 1", "boom",
                ]),
            ]
            for (outcome, expected) in vectors {
                let fallback = SetupViewModel.convergenceMessageLines(
                    for: outcome, bundle: emptyBundle, locale: locale)
                #expect(fallback == expected)
                #expect(fallback == SetupViewModel.convergenceMessageLines(
                    for: outcome, bundle: Bundle.module, locale: locale))
            }
        }
    }

    // MARK: - String table

    @Test("every convergence, install and setup key resolves in en.lproj")
    func everyKeyResolvesInEnglishTable() throws {
        // The nine convergence and install keys, then every SetupText key. The
        // plural key setup.selecting.detected is checked separately below.
        let keys = [
            "setup.convergence.reinstalled",
            "setup.convergence.client",
            "setup.convergence.depth.plugin",
            "setup.convergence.depth.server",
            "setup.convergence.depth.skills",
            "setup.convergence.hint",
            "setup.convergence.issue",
            "setup.install.exited",
            "setup.install.couldNotRun",
        ] + SetupText.allCases.map(\.key)
        // Read the en.lproj bundle itself, not Bundle.module's preferred
        // localization: a test run on a non-English machine must still check
        // the English table this test names.
        let lproj = try #require(Bundle.module.url(forResource: "en", withExtension: "lproj"))
        let english = try #require(Bundle(url: lproj))
        let sentinel = "\u{0}MISSING"
        for key in keys {
            #expect(english.localizedString(forKey: key, value: sentinel, table: nil) != sentinel,
                    "key missing from en.lproj/Localizable.strings: \(key)")
        }
        // A plural lives in Localizable.stringsdict, which the .strings lookup above
        // cannot see. Check the entry itself: it must be a dictionary carrying the
        // format key that %#@clients@ resolves through.
        let stringsdict = try #require(english.url(forResource: "Localizable", withExtension: "stringsdict"))
        let plist = try PropertyListSerialization.propertyList(from: Data(contentsOf: stringsdict), format: nil)
        let entries = try #require(plist as? [String: Any])
        let entry = try #require(entries["setup.selecting.detected"] as? [String: Any])
        #expect(entry["NSStringLocalizedFormatKey"] != nil,
                "key missing from en.lproj/Localizable.stringsdict: setup.selecting.detected")
    }

    // MARK: - Bundle location

    @Test("locate: skips nil and missing candidates and returns the first real bundle")
    func locateReturnsFirstExistingBundle() throws {
        try withTempHome { home in
            let real = home.appendingPathComponent(SetupStrings.bundleName, isDirectory: true)
            try FileManager.default.createDirectory(at: real, withIntermediateDirectories: true)
            let missing = home.appendingPathComponent("missing/\(SetupStrings.bundleName)", isDirectory: true)
            let located = try #require(SetupStrings.locate(candidates: [nil, missing, real]))
            #expect(located.bundleURL.resolvingSymlinksInPath().path
                == real.resolvingSymlinksInPath().path)
        }
    }

    @Test("locate: nil when no candidate exists")
    func locateReturnsNilWhenNothingExists() throws {
        try withTempHome { home in
            let first = home.appendingPathComponent("first/\(SetupStrings.bundleName)", isDirectory: true)
            let second = home.appendingPathComponent("second/\(SetupStrings.bundleName)", isDirectory: true)
            #expect(SetupStrings.locate(candidates: [nil, first, second]) == nil)
        }
    }
}
