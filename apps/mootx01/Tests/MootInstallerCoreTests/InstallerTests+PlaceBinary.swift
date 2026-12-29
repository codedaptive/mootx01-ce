// InstallerTests+PlaceBinary.swift
//
// Installer tests: placeBinary copies the binary and writes the PATH wrapper.

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallerTests {

    // MARK: - Binary placement

    @Test("placeBinary copies the binary to ~/.mootx01/bin/mootx01 and makes it executable")
    func placeBinaryCopiesAndChmods() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let source = try makeFakeBinary()
        defer { try? FileManager.default.removeItem(at: source) }

        let placed = try Installer.placeBinary(sourcePath: source.path, homeDirectory: home)

        let expected = home.appendingPathComponent(".mootx01/bin/mootx01")
        #expect(placed == expected.path, "placeBinary must return the installed absolute path")
        #expect(FileManager.default.fileExists(atPath: expected.path))

        // Executable bit (0755) must be set.
        let attrs = try FileManager.default.attributesOfItem(atPath: expected.path)
        let perms = (attrs[.posixPermissions] as? NSNumber)?.intValue ?? 0
        #expect(perms & 0o111 != 0, "placed binary must be executable")
    }

    @Test("placeBinary creates a PATH wrapper that execs the placed binary")
    func placeBinaryCreatesExecWrapper() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let source = try makeFakeBinary()
        defer { try? FileManager.default.removeItem(at: source) }

        let placed = try Installer.placeBinary(sourcePath: source.path, homeDirectory: home)

        // The PATH entry must be an exec WRAPPER SCRIPT, not a symlink: the
        // runtime resolves SPM resource bundles from the invoked path's
        // directory without following a symlink there, so a symlinked entry
        // crashes every Bundle.module target on first resource touch.
        let entry = home.appendingPathComponent(".local/bin/mootx01")
        let fm = FileManager.default
        #expect((try? fm.destinationOfSymbolicLink(atPath: entry.path)) == nil,
                "PATH entry must not be a symlink")
        let script = try String(contentsOfFile: entry.path, encoding: .utf8)
        #expect(script.hasPrefix("#!/bin/sh"), "wrapper must be a shell script")
        #expect(script.contains("exec '\(placed)' \"$@\""),
                "wrapper must exec the placed binary, forwarding all args")
        let attrs = try fm.attributesOfItem(atPath: entry.path)
        let perms = (attrs[.posixPermissions] as? NSNumber)?.intValue ?? 0
        #expect(perms & 0o111 != 0, "wrapper must be executable")
    }

    @Test("placeBinary replaces a legacy PATH symlink with the wrapper")
    func placeBinaryReplacesLegacySymlink() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let fm = FileManager.default

        // Simulate a pre-wrapper install: a symlink at the PATH entry.
        let localBin = home.appendingPathComponent(".local/bin")
        try fm.createDirectory(at: localBin, withIntermediateDirectories: true)
        let entry = localBin.appendingPathComponent("mootx01")
        try fm.createSymbolicLink(
            at: entry, withDestinationURL: home.appendingPathComponent(".mootx01/bin/mootx01"))

        let source = try makeFakeBinary()
        defer { try? fm.removeItem(at: source) }
        let placed = try Installer.placeBinary(sourcePath: source.path, homeDirectory: home)

        #expect((try? fm.destinationOfSymbolicLink(atPath: entry.path)) == nil,
                "legacy symlink must be replaced by the wrapper")
        let script = try String(contentsOfFile: entry.path, encoding: .utf8)
        #expect(script.contains("exec '\(placed)' \"$@\""))
    }

    @Test("placeBinary overwrites an existing install (re-install is safe)")
    func placeBinaryReinstallOverwrites() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let first = try makeFakeBinary(contents: "v1")
        defer { try? FileManager.default.removeItem(at: first) }
        _ = try Installer.placeBinary(sourcePath: first.path, homeDirectory: home)

        let second = try makeFakeBinary(contents: "v2")
        defer { try? FileManager.default.removeItem(at: second) }
        let placed = try Installer.placeBinary(sourcePath: second.path, homeDirectory: home)

        let content = try String(contentsOfFile: placed, encoding: .utf8)
        #expect(content == "v2", "re-install must overwrite the prior binary")
    }

    @Test("placeBinary re-run from the PATH entry does not clobber the real binary")
    func placeBinaryReinstallFromPlacedBinaryDoesNotLoop() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let source = try makeFakeBinary(contents: "real")
        defer { try? FileManager.default.removeItem(at: source) }
        let placed = try Installer.placeBinary(sourcePath: source.path, homeDirectory: home)

        let fm = FileManager.default
        let pathEntry = home.appendingPathComponent(".local/bin/mootx01").path

        // Regression: `mootx01 install` run from the installed binary arrives
        // here with sourcePath = the ~/.local/bin/mootx01 PATH entry (or the
        // resolved installed path). A naive copy would copy the LINK and produce a
        // self-referential symlink (ELOOP), or land the SHELL SCRIPT over the real
        // binary. resolvePathWrapper must see through the wrapper.
        _ = try Installer.placeBinary(sourcePath: pathEntry, homeDirectory: home)
        _ = try Installer.placeBinary(sourcePath: placed, homeDirectory: home)

        // Dest must stay the REAL binary — never a symlink, loop, or wrapper.
        #expect((try? fm.destinationOfSymbolicLink(atPath: placed)) == nil,
                "placed binary must remain a regular file, not a symlink")
        #expect(fm.fileExists(atPath: placed), "placed binary must still exist")
        #expect(try String(contentsOfFile: placed, encoding: .utf8) == "real",
                "the real binary content must survive re-install from itself")
        let wrapper = try String(contentsOfFile: pathEntry, encoding: .utf8)
        #expect(wrapper.contains("exec '\(placed)' \"$@\""),
                "PATH wrapper still execs the real placed binary")
    }
}
