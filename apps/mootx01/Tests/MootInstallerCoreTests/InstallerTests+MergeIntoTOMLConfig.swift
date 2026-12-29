// InstallerTests+MergeIntoTOMLConfig.swift
//
// Installer tests: mergeIntoTOMLConfig (Codex) writes, preserves, replaces and refuses.

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallerTests {

    // MARK: - mergeIntoTOMLConfig (Codex)

    @Test("mergeIntoTOMLConfig writes a fresh [mcp_servers.mootx01] url table")
    func mergeIntoTOMLFreshCommand() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "codex" }!
        let configURL = home.appendingPathComponent("config.toml")
        try Installer.mergeIntoTOMLConfig(
            at: configURL, client: client,
            binaryPath: "/usr/local/bin/mootx01",
            daemonURL: MootPaths.residentEndpointURL
        )

        let text = try String(contentsOf: configURL, encoding: .utf8)
        #expect(text.contains("[mcp_servers.mootx01]"), "TOML server table must be present")
        // Codex rides the resident daemon endpoint (accepted loopback
        // posture) — a url table, not a command/stdio one.
        #expect(text.contains("url = \"\(MootPaths.residentEndpointURL)\""),
                "url entry must target the resident daemon")
        #expect(!text.contains("command = "), "HTTP-wired table carries no command entry")
        #expect(text.first != "{", "must be TOML, not JSON")
    }

    @Test("mergeIntoTOMLConfig writes Codex command, serve args, and vault-off env in direct mode")
    func mergeIntoTOMLDirectStdio() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "codex" }!
        let configURL = home.appendingPathComponent("config.toml")
        try Installer.mergeIntoTOMLConfig(
            at: configURL,
            client: client,
            binaryPath: "/usr/local/bin/mootx01",
            daemonURL: MootPaths.residentEndpointURL,
            directStdio: true,
            vaultOff: true
        )

        let text = try String(contentsOf: configURL, encoding: .utf8)
        #expect(text.contains("command = \"/usr/local/bin/mootx01\""))
        #expect(text.contains("args = [\"serve\"]"))
        #expect(text.contains("env = { MOOTX01_HTTP_PORT = \"\", MOOTX01_VAULT = \"0\" }"))
        #expect(!text.contains("url = "), "direct stdio table must not retain a daemon URL")
    }

    @Test("mergeIntoTOMLConfig escapes the command path as a TOML basic string")
    func tomlEscapingCasesConfig() throws {
        let cases = [
            (#"C:\Users\bob\.mootx01\bin\mootx01.exe"#, #"command = "C:\\Users\\bob\\.mootx01\\bin\\mootx01.exe""#),
            (#"/home/o"x/bin/mootx01"#, #"command = "/home/o\"x/bin/mootx01""#),
        ]
        let client = MCPClients.supported.first { $0.id == "codex" }!
        var actual: [String] = []
        for (binary, _) in cases {
            let home = try makeSandboxHome()
            defer { cleanupSandbox(home) }
            let configURL = home.appendingPathComponent("config.toml")
            try Installer.mergeIntoTOMLConfig(
                at: configURL, client: client,
                binaryPath: binary,
                daemonURL: MootPaths.residentEndpointURL,
                directStdio: true
            )
            let text = try String(contentsOf: configURL, encoding: .utf8)
            actual.append(contentsOf: text.split(separator: "\n").filter { $0.hasPrefix("command = ") }.map(String.init))
        }
        #expect(actual == cases.map(\.1))
    }

    @Test("mergeIntoTOMLConfig preserves top-level keys and other tables")
    func mergeIntoTOMLPreservesUnrelated() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "codex" }!
        let configURL = home.appendingPathComponent("config.toml")
        // Seed a realistic Codex config: a top-level key and an unrelated server.
        let seed = """
        notify = ["/path/to/hook", "turn-ended"]

        [mcp_servers.other]
        url = "http://127.0.0.1:9999"
        """
        try seed.write(to: configURL, atomically: true, encoding: .utf8)

        try Installer.mergeIntoTOMLConfig(
            at: configURL, client: client,
            binaryPath: "/usr/local/bin/mootx01",
            daemonURL: MootPaths.residentEndpointURL
        )

        let text = try String(contentsOf: configURL, encoding: .utf8)
        #expect(text.contains("notify = [\"/path/to/hook\", \"turn-ended\"]"),
                "top-level key must survive")
        #expect(text.contains("[mcp_servers.other]"), "unrelated server table must survive")
        #expect(text.contains("http://127.0.0.1:9999"), "unrelated server url must survive")
        #expect(text.contains("[mcp_servers.mootx01]"), "mootx01 table must be added")
    }

    @Test("mergeIntoTOMLConfig replaces an existing mootx01 table without duplicating it")
    func mergeIntoTOMLReplacesExisting() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "codex" }!
        let configURL = home.appendingPathComponent("config.toml")
        let seed = """
        [mcp_servers.mootx01]
        url = "http://127.0.0.1:1111"
        """
        try seed.write(to: configURL, atomically: true, encoding: .utf8)

        try Installer.mergeIntoTOMLConfig(
            at: configURL, client: client,
            binaryPath: "/usr/local/bin/mootx01",
            daemonURL: MootPaths.residentEndpointURL
        )
        // Run twice — must remain a single table and be stable.
        let first = try String(contentsOf: configURL, encoding: .utf8)
        try Installer.mergeIntoTOMLConfig(
            at: configURL, client: client,
            binaryPath: "/usr/local/bin/mootx01",
            daemonURL: MootPaths.residentEndpointURL
        )
        let second = try String(contentsOf: configURL, encoding: .utf8)

        let occurrences = first.components(separatedBy: "[mcp_servers.mootx01]").count - 1
        #expect(occurrences == 1, "must not duplicate the mootx01 table")
        #expect(!first.contains("127.0.0.1:1111"), "stale url must be replaced")
        #expect(first == second, "merge must be idempotent")
    }

    @Test("mergeIntoTOMLConfig refuses a config.toml that contains JSON (prior broken install)")
    func mergeIntoTOMLRefusesJSONCorruption() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "codex" }!
        let configURL = home.appendingPathComponent("config.toml")
        // Guards the failure mode where JSON is written into config.toml.
        let corrupted = "{\n  \"mcpServers\" : {\n    \"mootx01\" : {\n      \"url\" : \"http://127.0.0.1:4242\"\n    }\n  }\n}"
        try corrupted.write(to: configURL, atomically: true, encoding: .utf8)

        #expect(throws: InstallerError.self) {
            try Installer.mergeIntoTOMLConfig(
                at: configURL, client: client,
                binaryPath: "/usr/local/bin/mootx01",
                daemonURL: MootPaths.residentEndpointURL
            )
        }
        let after = try String(contentsOf: configURL, encoding: .utf8)
        #expect(after == corrupted, "a JSON-corrupted file must be left untouched for the user to recover")
    }
}
