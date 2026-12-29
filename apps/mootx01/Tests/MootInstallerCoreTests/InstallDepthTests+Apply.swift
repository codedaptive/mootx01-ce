// InstallDepthTests+Apply.swift
//
// DepthInstaller.apply: server no-op, skills and plugin payloads where the
// install-map says, and the plugin → skills fallback.
// Part of the InstallDepthTests suite (described in InstallDepthTests.swift).

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallDepthTests {

    // MARK: - apply()

    @Test("server depth is a no-op for any client")
    func serverDepthNoop() throws {
        let home = sandbox()
        defer { cleanup(home) }
        let outcome = try DepthInstaller.apply(clientID: "claude-code", depth: .server, homeDirectory: home, binaryPath: "/safe/bin/mootx01")
        #expect(outcome == .server)
    }

    @Test("skills depth writes the canonical SKILL.md to the install-map path")
    func skillsDepthWritesSkill() throws {
        let home = sandbox()
        defer { cleanup(home) }
        let outcome = try DepthInstaller.apply(clientID: "claude-code", depth: .skills, homeDirectory: home, binaryPath: "/safe/bin/mootx01")
        // ~/.claude/skills/mootx01-memory/SKILL.md
        let dest = home.appendingPathComponent(".claude/skills/mootx01-memory/SKILL.md")
        guard case let .skills(path) = outcome else {
            Issue.record("expected .skills, got \(outcome)"); return
        }
        #expect(path == dest.path)
        let written = try String(contentsOf: dest, encoding: .utf8)
        #expect(written == InstallBundle.embedded.skillMarkdown(forHostID: "claude-code"))
    }

    @Test("plugin depth installs the package tree for a manifest-bundle host")
    func pluginDepthInstallsPackage() throws {
        let home = sandbox()
        defer { cleanup(home) }
        let outcome = try DepthInstaller.apply(clientID: "claude-code", depth: .plugin, homeDirectory: home, binaryPath: "/safe/bin/mootx01")
        guard case let .plugin(path) = outcome else {
            Issue.record("expected .plugin, got \(outcome)"); return
        }
        // ~/.claude/mootx01-plugin (parent of skills/).
        let root = home.appendingPathComponent(".claude/mootx01-plugin")
        #expect(path == root.path)
        // The package's SKILL.md and manifest landed.
        let skill = root.appendingPathComponent("skills/mootx01-memory/SKILL.md")
        let manifest = root.appendingPathComponent(".claude-plugin/plugin.json")
        #expect(FileManager.default.fileExists(atPath: skill.path))
        #expect(FileManager.default.fileExists(atPath: manifest.path))
        // Claude Code's embedded package wires the resident
        // daemon's loopback HTTP endpoint, not a bare `command` placeholder
        // — there is nothing for rewriteBareMootCommand to rewrite, and
        // nothing SHOULD need the placed binary path baked in (HTTP entries
        // carry no absolute path at all).
        let mcp = root.appendingPathComponent(".mcp.json")
        let mcpContents = try String(contentsOf: mcp, encoding: .utf8)
        #expect(mcpContents.contains("\"type\" : \"http\""))
        #expect(mcpContents.contains("\"url\" : \"\(MootPaths.residentEndpointURL)\""))
        #expect(!mcpContents.contains("\"command\""))
    }

    @Test("plugin depth falls back to skills (reported) for a module-code host")
    func pluginFallsBackToSkills() throws {
        let home = sandbox()
        defer { cleanup(home) }
        let outcome = try DepthInstaller.apply(clientID: "opencode", depth: .plugin, homeDirectory: home, binaryPath: "/safe/bin/mootx01")
        guard case let .pluginFellBackToSkills(path, reason) = outcome else {
            Issue.record("expected fallback, got \(outcome)"); return
        }
        #expect(!reason.isEmpty)
        // ~/.config/opencode/skills/mootx01-memory/SKILL.md
        let dest = home.appendingPathComponent(".config/opencode/skills/mootx01-memory/SKILL.md")
        #expect(path == dest.path)
        #expect(FileManager.default.fileExists(atPath: dest.path))
    }
}
