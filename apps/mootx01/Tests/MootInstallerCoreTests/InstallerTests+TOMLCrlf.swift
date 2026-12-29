// InstallerTests+TOMLCrlf.swift
//
// Installer tests: CRLF TOML merge and remove vectors shared with the Rust port.

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallerTests {

    // CRLF TOML writer vectors. The input is the CRLF form of the Rust fixture
    // CRLF_CODEX_CONFIG in rust/src/core/merge/test_support.rs; the expected strings are the
    // Rust reference bytes, copied literally. Foreign lines keep their "\r"; the
    // separator and the appended table are LF-only, as replacingTOMLTable joins
    // with "\n". Both ports must produce exactly these bytes.

    @Test("tomlMergeReplacesCrlfTableInPlace: merge on a CRLF config replaces the mootx01 table and keeps foreign lines byte-identical")
    func tomlMergeReplacesCrlfTableInPlace() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "codex" }!
        let configURL = home.appendingPathComponent("config.toml")
        let seed = "# my codex config\r\nmodel = \"o3\"\r\n\r\n[profiles.fast]\r\nmodel = \"o4-mini\"\r\n\r\n[mcp_servers.mootx01]\r\nurl = \"http://127.0.0.1:9999\"\r\n\r\n[mcp_servers.other]\r\ncommand = \"x\"\r\n"
        try seed.write(to: configURL, atomically: true, encoding: .utf8)

        try Installer.mergeIntoTOMLConfig(
            at: configURL, client: client,
            binaryPath: "/b",
            daemonURL: "http://127.0.0.1:4242"
        )

        let text = try String(contentsOf: configURL, encoding: .utf8)
        #expect(text == "# my codex config\r\nmodel = \"o3\"\r\n\r\n[profiles.fast]\r\nmodel = \"o4-mini\"\r\n\r\n[mcp_servers.other]\r\ncommand = \"x\"\r\n\n[mcp_servers.mootx01]\nurl = \"http://127.0.0.1:4242\"\n",
                "one mootx01 table, appended last, foreign CRLF lines byte-identical (Rust reference bytes)")
    }

    @Test("tomlRemoveStripsCrlfTable: removing the entry from a CRLF config drops the mootx01 table and keeps foreign lines byte-identical")
    func tomlRemoveStripsCrlfTable() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let configURL = home.appendingPathComponent("config.toml")
        let seed = "# my codex config\r\nmodel = \"o3\"\r\n\r\n[profiles.fast]\r\nmodel = \"o4-mini\"\r\n\r\n[mcp_servers.mootx01]\r\nurl = \"http://127.0.0.1:9999\"\r\n\r\n[mcp_servers.other]\r\ncommand = \"x\"\r\n"
        try seed.write(to: configURL, atomically: true, encoding: .utf8)

        try Installer.removeFromTOMLConfig(at: configURL, serverName: "mootx01")

        let text = try String(contentsOf: configURL, encoding: .utf8)
        #expect(text == "# my codex config\r\nmodel = \"o3\"\r\n\r\n[profiles.fast]\r\nmodel = \"o4-mini\"\r\n\r\n[mcp_servers.other]\r\ncommand = \"x\"\r\n",
                "mootx01 table gone, foreign CRLF lines byte-identical, one trailing CRLF (Rust reference bytes)")
    }
}
