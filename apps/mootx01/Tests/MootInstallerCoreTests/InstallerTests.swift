// InstallerTests.swift
//
// The Installer suite and the sandbox and fake-binary helpers its parts share.
// The tests live in InstallerTests+*.swift: proxy bridge wiring, headless stdio
// guards, config discovery and merging (JSON/JSONC/YAML/TOML clients),
// install/uninstall round-trips, idempotency, refusal paths, backup behavior,
// bundle-copy behavior, MOOT.md creation, placeBinary placement and force
// parameter, Continue/Hermes/Codex/opencode client wiring, and local-mode
// installs. All I/O uses sandbox home and working directories; no real user
// configs are touched.

import Testing
import Foundation
@testable import MootInstallerCore

@Suite("Installer")
struct InstallerTests {

    func makeSandboxHome() throws -> URL {
        let tmp = URL(fileURLWithPath: NSTemporaryDirectory())
            .appendingPathComponent("installer-test-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
        return tmp
    }

    /// Create a throwaway file that stands in for the `mootx01` binary
    /// in placement tests. Written to a temp dir distinct from any
    /// sandbox home so tests can assert the config path is NOT the
    /// source path.
    func makeFakeBinary(contents: String = "#!/bin/sh\nexit 0\n") throws -> URL {
        let url = URL(fileURLWithPath: NSTemporaryDirectory())
            .appendingPathComponent("fake-mootx01-\(UUID().uuidString)")
        try contents.write(to: url, atomically: true, encoding: .utf8)
        return url
    }

    /// Create a fake binary in its own dedicated directory with SPM-style
    /// resource bundles beside it, mirroring `swift build`'s release layout
    /// (`<binary>` + `<Target>_<Target>.bundle/` siblings). Each bundle gets a
    /// `marker.json` so tests can assert the bundle contents were copied, not
    /// just an empty directory. Returns the binary URL and the enclosing dir
    /// (delete the dir to clean up everything).
    func makeFakeBinaryWithBundles(
        bundles: [String],
        named binaryName: String = "mootx01",
        markerContents: String = "x"
    ) throws -> (binary: URL, dir: URL) {
        let fm = FileManager.default
        let dir = URL(fileURLWithPath: NSTemporaryDirectory())
            .appendingPathComponent("fake-build-\(UUID().uuidString)")
        try fm.createDirectory(at: dir, withIntermediateDirectories: true)

        // Every write below can throw after the directory exists. The catch
        // deletes the directory so a failed write leaves nothing behind; on
        // success the caller owns the directory and deletes it.
        do {
            let binary = dir.appendingPathComponent(binaryName)
            try "#!/bin/sh\nexit 0\n".write(to: binary, atomically: true, encoding: .utf8)

            for name in bundles {
                let bundleDir = dir.appendingPathComponent(name, isDirectory: true)
                try fm.createDirectory(at: bundleDir, withIntermediateDirectories: true)
                try markerContents.write(
                    to: bundleDir.appendingPathComponent("marker.json"),
                    atomically: true, encoding: .utf8)
            }
            return (binary, dir)
        } catch {
            try? fm.removeItem(at: dir)
            throw error
        }
    }
}
