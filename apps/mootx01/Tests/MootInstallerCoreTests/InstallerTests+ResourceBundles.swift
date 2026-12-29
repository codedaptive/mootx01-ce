// InstallerTests+ResourceBundles.swift
//
// Installer tests: placeBinary and placeMgrBinary carry .bundle siblings.

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallerTests {

    @Test("placeBinary carries every .bundle sibling into the install bin dir")
    func placeBinaryCopiesResourceBundles() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        // Build a source binary with two SPM resource bundles beside it, the way
        // `swift build` lays out `<Target>_<Target>.bundle` next to the executable.
        let (source, srcDir) = try makeFakeBinaryWithBundles(
            bundles: ["LatticeLib_LatticeLib.bundle", "EideticLib_EideticLib.bundle"]
        )
        defer { try? FileManager.default.removeItem(at: srcDir) }

        _ = try Installer.placeBinary(sourcePath: source.path, homeDirectory: home)

        let binDir = home.appendingPathComponent(".mootx01/bin")
        let fm = FileManager.default
        for name in ["LatticeLib_LatticeLib.bundle", "EideticLib_EideticLib.bundle"] {
            let dest = binDir.appendingPathComponent(name)
            #expect(fm.fileExists(atPath: dest.path),
                    "\(name) must be co-located with the placed binary")
            // The marker file inside the bundle must come across too.
            let marker = dest.appendingPathComponent("marker.json")
            #expect(fm.fileExists(atPath: marker.path),
                    "\(name) contents must be copied, not just the directory")
        }
    }

    @Test("placeMgrBinary carries every .bundle sibling into the install bin dir")
    func placeMgrBinaryCopiesResourceBundles() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        // moot-mgr is the binary that actually links LatticeLib/EideticLib, so
        // its placement path must carry the bundles too.
        let (source, srcDir) = try makeFakeBinaryWithBundles(
            bundles: ["LatticeLib_LatticeLib.bundle", "swift-crypto_Crypto.bundle"],
            named: "moot-mgr"
        )
        defer { try? FileManager.default.removeItem(at: srcDir) }

        _ = try Installer.placeMgrBinary(sourceMgrPath: source.path, homeDirectory: home)

        let binDir = home.appendingPathComponent(".mootx01/bin")
        let fm = FileManager.default
        for name in ["LatticeLib_LatticeLib.bundle", "swift-crypto_Crypto.bundle"] {
            #expect(fm.fileExists(atPath: binDir.appendingPathComponent(name).path),
                    "\(name) must be co-located with the placed moot-mgr binary")
        }
    }

    @Test("re-place refreshes stale bundle contents")
    func placeBinaryRefreshesBundleContents() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let fm = FileManager.default
        let binDir = home.appendingPathComponent(".mootx01/bin")
        let destMarker = binDir
            .appendingPathComponent("LatticeLib_LatticeLib.bundle")
            .appendingPathComponent("marker.json")

        let (first, firstDir) = try makeFakeBinaryWithBundles(
            bundles: ["LatticeLib_LatticeLib.bundle"], markerContents: "v1"
        )
        defer { try? fm.removeItem(at: firstDir) }
        _ = try Installer.placeBinary(sourcePath: first.path, homeDirectory: home)
        #expect(try String(contentsOf: destMarker, encoding: .utf8) == "v1")

        let (second, secondDir) = try makeFakeBinaryWithBundles(
            bundles: ["LatticeLib_LatticeLib.bundle"], markerContents: "v2"
        )
        defer { try? fm.removeItem(at: secondDir) }
        _ = try Installer.placeBinary(sourcePath: second.path, homeDirectory: home)
        #expect(try String(contentsOf: destMarker, encoding: .utf8) == "v2",
                "re-place must refresh bundle contents, not keep the stale copy")
    }
}
