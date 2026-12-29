// InstallerTests+MOOTmd.swift
//
// Installer tests: writeMOOTmd.

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallerTests {

    // MARK: - MOOT.md

    @Test("writeMOOTmd creates MOOT.md when absent")
    func writeMOOTmdCreatesFile() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        try Installer.writeMOOTmd(
            homeDirectory: home, local: false,
            workingDirectory: URL(fileURLWithPath: "/tmp")
        )

        let mootmd = home.appendingPathComponent(".claude/MOOT.md")
        #expect(FileManager.default.fileExists(atPath: mootmd.path))
    }

    @Test("writeMOOTmd does not overwrite existing MOOT.md")
    func writeMOOTmdSkipsExisting() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let dir = home.appendingPathComponent(".claude")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let mootmd = dir.appendingPathComponent("MOOT.md")
        try "custom content".write(to: mootmd, atomically: true, encoding: .utf8)

        try Installer.writeMOOTmd(
            homeDirectory: home, local: false,
            workingDirectory: URL(fileURLWithPath: "/tmp")
        )

        let content = try String(contentsOf: mootmd, encoding: .utf8)
        #expect(content == "custom content")
    }
}
