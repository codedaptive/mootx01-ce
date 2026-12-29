// InstallDepthTests+ModeAndBundle.swift
//
// --mode parsing, the embedded install bundle and a staged bundle fixture.
// Part of the InstallDepthTests suite (described in InstallDepthTests.swift).

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallDepthTests {

    // MARK: - --mode parsing

    @Test("InstallDepth parses the three mode flag values")
    func parsesModeFlag() {
        #expect(InstallDepth(modeFlag: "server") == .server)
        #expect(InstallDepth(modeFlag: "skills") == .skills)
        #expect(InstallDepth(modeFlag: "plugin") == .plugin)
        #expect(InstallDepth(modeFlag: "PLUGIN") == .plugin)   // case-insensitive
        #expect(InstallDepth(modeFlag: "bogus") == nil)        // unrecognised → nil
    }

    @Test("default depth is plugin (§4.4 Full Plugin)")
    func defaultIsPlugin() {
        #expect(InstallDepth.default == .plugin)
    }

    // MARK: - Embedded bundle

    @Test("embedded bundle decodes and carries the canonical skill + ten hosts")
    func bundleDecodes() {
        let b = InstallBundle.embedded
        #expect(b.skillMarkdown.contains("name: mootx01-memory"))
        #expect(b.ariaVersion == InstallBundle.selectedARIAReleaseVersion)
        #expect(b.ariaBundleIdentity.hasPrefix("mootx01/\(b.ariaVersion)/"))
        // Ten matrix hosts — assert the exact set, not a bare count, so a
        // failure names the drifted host when one is added or removed.
        let expected: Set<String> = [
            "antigravity", "claude-code", "cline", "codex", "cursor",
            "gemini-cli", "github-copilot", "hermes", "opencode", "xcode",
        ]
        #expect(Set(b.hosts.keys) == expected)
        // MCP-only installer clients have no matrix row.
        #expect(b.host(forClientID: "claude-desktop") == nil)
        #expect(b.host(forClientID: "continue") == nil)
        #expect(b.host(forClientID: "kiro") == nil)
    }

    @Test("selected v2 embedded bundle identity agrees with the ARIA Registry")
    func v2EmbeddedBundleIdentityMatchesRegistry() throws {
        let root = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
        let registryURL = root.appendingPathComponent(
            "packages/kits/AriaMcpKit/Registry/aria-v2-selected-release.json")
        let registry = try #require(try JSONSerialization.jsonObject(
            with: Data(contentsOf: registryURL)) as? [String: String])
        let catalogIdentity = try #require(registry["catalogIdentity"])
        let bundle = InstallBundle.embedded
        #expect(registry["ariaVersion"] == "v2")
        #expect(bundle.ariaVersion == "v2")
        #expect(bundle.ariaBundleIdentity == "mootx01/v2/\(catalogIdentity)")
    }

    @Test("manifest-bundle hosts support plugin; module/ide hosts ceil at skills")
    func pluginCeiling() {
        let b = InstallBundle.embedded
        #expect(b.host(forClientID: "claude-code")?.supportsPlugin == true)
        #expect(b.host(forClientID: "cursor")?.supportsPlugin == true)
        #expect(b.host(forClientID: "codex")?.supportsPlugin == true)
        #expect(b.host(forClientID: "gemini-cli")?.supportsPlugin == true)
        #expect(b.host(forClientID: "antigravity")?.supportsPlugin == true)
        // §4.4 ceiling: these have no plugin format.
        #expect(b.host(forClientID: "opencode")?.supportsPlugin == false)
        #expect(b.host(forClientID: "cline")?.supportsPlugin == false)
        #expect(b.host(forClientID: "hermes")?.supportsPlugin == false)
    }

    @Test("every manifest-bundle host has an embedded package")
    func packagesPresent() {
        let b = InstallBundle.embedded
        for id in ["claude-code", "cursor", "codex", "gemini-cli", "antigravity"] {
            #expect(!b.packageFiles(forHostID: id).isEmpty, "missing package for \(id)")
        }
        // The package SKILL.md is byte-identical to the canonical skill (§0.4).
        let pkgSkill = b.packageFiles(forHostID: "claude-code")["skills/mootx01-memory/SKILL.md"]
        #expect(pkgSkill == b.skillMarkdown(forHostID: "claude-code"))
    }

    @Test("staged bundle selects the host payload and writes only in a fixture home")
    func stagedBundleSelectsHostPayload() throws {
        let bundle = try InstallBundle(json: stagedBundleJSON(version: InstallBundle.selectedARIAReleaseVersion))
        #expect(bundle.ariaBundleIdentity == "mootx01/fixture/selected")
        #expect(bundle.skillMarkdown(forHostID: "codex") == "codex teaching")
        #expect(bundle.skillMarkdown(forHostID: "unknown") == "shared teaching")

        let home = sandbox()
        defer { cleanup(home) }
        let host = try #require(bundle.host(forClientID: "codex"))
        _ = try DepthInstaller.writeSkill(host: host, bundle: bundle, homeDirectory: home)
        let written = try String(
            contentsOf: home.appendingPathComponent(".codex/skills/mootx01-memory/SKILL.md"),
            encoding: .utf8
        )
        #expect(written == "codex teaching")
    }

    @Test("staged bundle rejects a release not selected by the executable")
    func stagedBundleRejectsUnselectedRelease() {
        let other = InstallBundle.selectedARIAReleaseVersion == "v1" ? "v2" : "v1"
        #expect(throws: InstallBundleError.self) {
            try InstallBundle(json: stagedBundleJSON(version: other))
        }
    }

    private func stagedBundleJSON(version: String) -> String {
        """
        {
          "schemaVersion": 1,
          "ariaVersion": "\(version)",
          "ariaBundleIdentity": "mootx01/fixture/selected",
          "skillMarkdown": "shared teaching",
          "skillMarkdownByHost": {
            "claude-code": "claude teaching",
            "codex": "codex teaching"
          },
          "installMap": {
            "hosts": [
              {
                "id": "codex",
                "displayName": "Codex",
                "family": "manifestBundle",
                "mcpMapKey": "mcpServers",
                "mcpUserFormat": "json",
                "mcpUserPath": "~/.codex/config.json",
                "roadmap": "now",
                "skillUserPath": "~/.codex/skills/mootx01-memory/SKILL.md"
              }
            ]
          },
          "packages": {}
        }
        """
    }
}
