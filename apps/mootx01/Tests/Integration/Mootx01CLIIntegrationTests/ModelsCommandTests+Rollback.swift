// ModelsCommandTests+Rollback.swift
//
// ModelsCommandTests: leftovers, the pinned-bytes cap, and restoring or keeping the
// earlier package when an install fails.

#if os(macOS) && canImport(CoreAI)
import ArgumentParser
import CryptoKit
import Foundation
import ModelRuntimeKit
import MootInstallerCore
@testable import Mootx01TestSupport
import Testing
@testable import mootx01
import FactExtractionKit
import GeniusLocusKit
import MootFactExtractorActivation

extension ModelsCommandTests {
    @Test("A read-only directory in a tarball leaves nothing behind, refused or installed")
    func readOnlyDirectoryLeavesNothingBehind() async throws {
        let setup = try Setup(Self.extractorFiles(receipt: Self.receipt(Self.weights)))
        // Setup removes its directory in deinit. Defers run last-in first-out, so
        // this one runs after the restore below and keeps setup alive until then:
        // the 0o555 directory cannot be emptied while it stays read-only.
        defer { withExtendedLifetime(setup) {} }
        let source = try Self.source(Self.extractorFiles(receipt: Self.receipt(Self.weights)) + [("ro/x", Data("x".utf8))],
                                     in: setup.root, name: "ro")
        try FileManager.default.setAttributes([.posixPermissions: 0o555], ofItemAtPath: source.appendingPathComponent("ro").path)
        defer { try? FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: source.appendingPathComponent("ro").path) }
        let unlisted = try Self.entry("kgf-tiny-q4", kind: .extractor, tarballOf: source, in: setup.root, pinned: { $0 != "ro/x" })
        guard case .refused(_, let reason) = await setup.installer.install(unlisted) else { Issue.record("refused"); return }
        #expect(reason.contains("ro/x, which its record does not list"))
        #expect(setup.leftovers().isEmpty, "\(setup.leftovers())")
        let listed = try Self.entry("kgf-tiny-q4", kind: .extractor, tarballOf: source, in: setup.root)
        guard case .installed = await setup.installer.install(listed) else { Issue.record("installed"); return }
        try Data("{ }".utf8).write(to: source.appendingPathComponent("tokenizer.json"))
        let changed = try Self.entry("kgf-tiny-q4", kind: .extractor, tarballOf: source, in: setup.root)
        guard case .installed = await setup.installer.install(changed) else { Issue.record("installed"); return }
        #expect(setup.leftovers().isEmpty, "\(setup.leftovers())")
    }

    @Test("A tarball past its pinned bytes is refused before it is copied")
    func tarballPastItsCapIsRefused() async throws {
        let setup = try Setup(Self.extractorFiles(receipt: Self.receipt(Self.weights)))
        // An unlisted 3 MiB file of incompressible bytes makes the tarball larger than its pins allow.
        var noise = Data(count: 3 << 20)
        var state: UInt64 = 0x9E37_79B9_7F4A_7C15
        noise.withUnsafeMutableBytes { bytes in
            for i in 0..<bytes.count {
                state ^= state << 13; state ^= state >> 7; state ^= state << 17   // xorshift64: incompressible
                bytes[i] = UInt8(truncatingIfNeeded: state)
            }
        }
        let source = try Self.source(Self.extractorFiles(receipt: Self.receipt(Self.weights)) + [("noise.bin", noise)],
                                     in: setup.root, name: "big")
        let entry = try Self.entry("kgf-tiny-q4", kind: .extractor, tarballOf: source, in: setup.root, pinned: { $0 != "noise.bin" })
        guard case .refused(_, let reason) = await setup.installer.install(entry) else { Issue.record("refused"); return }
        #expect(reason.contains("more than its pinned files allow"))
        #expect(setup.leftovers().isEmpty)
    }

    @Test("A key that cannot be written restores the earlier package")
    func keyWriteFailureRestoresTheEarlierPackage() async throws {
        let setup = try Setup(Self.extractorFiles(receipt: Self.receipt(Self.weights)))
        guard case .installed = await setup.installer.install(setup.entry) else { Issue.record("installed"); return }
        let record = setup.target.appendingPathComponent(InstalledModelPackage.fileName)
        let earlier = try Data(contentsOf: record)
        try Data("[1]".utf8).write(to: setup.settings.appendingPathComponent("config.json"))
        var files = Self.extractorFiles(receipt: Self.receipt(Self.weights))
        files[1] = ("tokenizer.json", Data("{ }".utf8))
        let next = try Self.entry("kgf-tiny-q4", kind: .extractor, tarballOf: try Self.source(files, in: setup.root, name: "next"), in: setup.root)
        guard case .refused(_, let reason) = await setup.installer.install(next) else { Issue.record("refused"); return }
        #expect(reason == "config.json is not a JSON object")
        #expect(try Data(contentsOf: setup.settings.appendingPathComponent("config.json")) == Data("[1]".utf8), "neither key is written")
        #expect(try Data(contentsOf: record) == earlier)
        #expect(try Data(contentsOf: setup.target.appendingPathComponent("tokenizer.json")) == Data("{}".utf8))
        #expect(setup.leftovers().isEmpty)
    }

    @Test("An earlier package that cannot be restored is kept where the reason names it")
    func unrestorableEarlierPackageIsKept() async throws {
        let setup = try Setup(Self.extractorFiles(receipt: Self.receipt(Self.weights)))
        guard case .installed = await setup.installer.install(setup.entry) else { Issue.record("installed"); return }
        var installer = setup.installer
        // Placing the new package fails, and so does putting the earlier one back.
        installer.move = { source, destination in
            if source.lastPathComponent.hasPrefix(".staging-") || source.lastPathComponent.hasPrefix(".replaced-") {
                throw ModelInstallError("refused move to \(destination.path)")
            }
            try FileManager.default.moveItem(at: source, to: destination)
        }
        var files = Self.extractorFiles(receipt: Self.receipt(Self.weights))
        files[1] = ("tokenizer.json", Data("{ }".utf8))
        let next = try Self.entry("kgf-tiny-q4", kind: .extractor, tarballOf: try Self.source(files, in: setup.root, name: "next"), in: setup.root)
        guard case .refused(_, let reason) = await installer.install(next) else { Issue.record("refused"); return }
        let kept = try #require(reason.components(separatedBy: "is kept at ").last?.components(separatedBy: ":").first)
        #expect(FileManager.default.fileExists(atPath: URL(fileURLWithPath: kept).appendingPathComponent(InstalledModelPackage.fileName).path), "\(reason)")
        #expect(!FileManager.default.fileExists(atPath: setup.target.path))
        // Status shows the kept package, so its bytes are not lost from view.
        let name = URL(fileURLWithPath: kept).lastPathComponent
        #expect(ModelPackageInstaller.statusLines(settingsDirectory: setup.settings) == [
            "  \(name): earlier package kgf-tiny-q4 (weights \(Self.weights)) kept after a failed install; move it back or remove it"])
    }
}
#endif
