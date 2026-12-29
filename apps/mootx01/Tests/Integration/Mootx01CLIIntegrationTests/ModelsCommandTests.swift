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

/// `mootx01 models install` and the upgrade model step on placeholder
/// packages through real tarballs, `/usr/bin/tar`, temporary settings
/// folders, a FIFO and stand-in `URLProtocol` transfers: integration by path.
@Suite("models install", .sharesProcessEnvironment, .quietOutput)
struct ModelsCommandTests {

    @Test("An install places the package, writes its keys, keeps the others, and status shows the weights ID")
    func installPlacesThePackage() async throws {
        let setup = try Setup(Self.extractorFiles(receipt: Self.receipt(Self.weights)))
        let outcome = await setup.installer.install(setup.entry)
        #expect(outcome == .installed(id: "kgf-tiny-q4", directory: setup.target, weightsID: Self.weights))
        let config = try setup.config()
        #expect((config["daemon"] as? [String: Any])?["stats_store"] as? String == "/kept")
        let fact = try #require(config["fact_extraction"] as? [String: Any])
        #expect(fact["provider"] as? String == "tiny")
        #expect(fact["coreai_asset"] as? String == setup.target.appendingPathComponent("nuextract-tiny-q4.aimodel").path)
        #expect(fact["coreai_tokenizer"] as? String == setup.target.appendingPathComponent("tokenizer.json").path)
        let record = try #require(try InstalledModelPackage.read(directory: setup.target))
        try record.verify(directory: setup.target)
        #expect(record.weightsID == Self.weights)
        #expect(ModelPackageInstaller.statusLines(settingsDirectory: setup.settings)
                == ["  kgf-tiny-q4 (extractor, coreai): weights \(Self.weights)"])
        #expect(setup.leftovers().isEmpty)
    }

    @Test("A re-install of the same tarball is a no-op")
    func reinstallIsANoOp() async throws {
        let setup = try Setup(Self.extractorFiles(receipt: Self.receipt(Self.weights)))
        guard case .installed = await setup.installer.install(setup.entry) else { Issue.record("install"); return }
        let config = try Data(contentsOf: setup.settings.appendingPathComponent("config.json"))
        let weights = setup.target.appendingPathComponent("nuextract-tiny-q4.aimodel/main.mlirb")
        let modified = try FileManager.default.attributesOfItem(atPath: weights.path)[.modificationDate] as? Date
        #expect(await setup.installer.install(setup.entry) == .unchanged(id: "kgf-tiny-q4"))
        #expect(try Data(contentsOf: setup.settings.appendingPathComponent("config.json")) == config)
        #expect(try FileManager.default.attributesOfItem(atPath: weights.path)[.modificationDate] as? Date == modified)
    }

    @Test("A reinstall with a different weights ID places the package again")
    func reinstallWithDifferentWeightsIDPlacesAgain() async throws {
        let setup = try Setup(Self.extractorFiles(receipt: nil))
        guard case .installed = await setup.installer.install(setup.entry) else { Issue.record("install"); return }
        let weights = "tiny-entry/q4-s42/last@8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac"
        let entry = ModelsManifest.Entry(id: setup.entry.id, kind: setup.entry.kind, shape: setup.entry.shape,
            runtime: setup.entry.runtime, url: setup.entry.url, sha256: setup.entry.sha256, weightsID: weights,
            files: setup.entry.files, isDefault: setup.entry.isDefault)
        #expect(await setup.installer.install(entry) == .installed(id: "kgf-tiny-q4", directory: setup.target, weightsID: weights))
        let record = try #require(try InstalledModelPackage.read(directory: setup.target))
        #expect(record.weightsID == weights)
        #expect(setup.leftovers().isEmpty)
    }

    @Test("A sha256 mismatch is refused and nothing is placed")
    func shaMismatchIsRefused() async throws {
        let setup = try Setup(Self.extractorFiles(receipt: Self.receipt(Self.weights)), archive: String(repeating: "0", count: 64))
        guard case .refused(_, let reason) = await setup.installer.install(setup.entry) else { Issue.record("refused"); return }
        #expect(reason.contains("differs from the manifest's"))
        #expect(!FileManager.default.fileExists(atPath: setup.target.path))
        #expect(setup.leftovers().isEmpty)
    }

    @Test("An unsafe or linked tar member is refused")
    func unsafeMemberIsRefused() async throws {
        let setup = try Setup(Self.extractorFiles(receipt: Self.receipt(Self.weights)))
        let source = setup.root.appendingPathComponent("linked")
        try FileManager.default.createDirectory(at: source, withIntermediateDirectories: true)
        try Data("{}".utf8).write(to: source.appendingPathComponent("export-receipt.json"))
        try FileManager.default.createSymbolicLink(atPath: source.appendingPathComponent("tokenizer.json").path,
                                                   withDestinationPath: "/etc/hosts")
        let linked = setup.root.appendingPathComponent("linked.tar.gz")
        try Setup.tar(["-czf", linked.path, "-C", source.path, "."])
        var entry = ModelsManifest.Entry(id: setup.entry.id, kind: .extractor, shape: nil, runtime: "coreai", url: linked,
            sha256: try ReleaseDownloader.sha256Hex(fileURL: linked), weightsID: Self.weights, files: setup.entry.files,
            isDefault: true)
        guard case .refused(_, let linkReason) = await setup.installer.install(entry) else { Issue.record("refused"); return }
        #expect(linkReason.contains("not a regular file or directory"))
        let absolute = setup.root.appendingPathComponent("absolute.tar.gz")
        try Setup.tar(["-czPf", absolute.path, source.appendingPathComponent("export-receipt.json").path])
        entry = ModelsManifest.Entry(id: setup.entry.id, kind: .extractor, shape: nil, runtime: "coreai", url: absolute,
            sha256: try ReleaseDownloader.sha256Hex(fileURL: absolute), weightsID: Self.weights, files: setup.entry.files,
            isDefault: true)
        guard case .refused(_, let nameReason) = await setup.installer.install(entry) else { Issue.record("refused"); return }
        #expect(nameReason.contains("absolute"))
        #expect(!FileManager.default.fileExists(atPath: setup.target.path))
    }

    @Test("A receipt-less extractor installs and writes its asset key")
    func receiptlessExtractorInstalls() async throws {
        let setup = try Setup(Self.extractorFiles(receipt: nil))
        #expect(await setup.installer.install(setup.entry) == .installed(id: "kgf-tiny-q4", directory: setup.target, weightsID: Self.weights))
        #expect((try setup.config()["fact_extraction"] as? [String: Any])?["coreai_asset"] as? String
            == setup.target.appendingPathComponent("nuextract-tiny-q4.aimodel").path)
        #expect(setup.leftovers().isEmpty)
    }

    @Test("A receipt weights ID other than the manifest's is refused")
    func receiptWeightsIDMustMatch() async throws {
        let setup = try Setup(Self.extractorFiles(receipt: Self.receipt(Self.weights.replacingOccurrences(of: "best", with: "last"))))
        guard case .refused(_, let reason) = await setup.installer.install(setup.entry) else { Issue.record("refused"); return }
        #expect(reason.contains("differs from the manifest's"))
    }

    /// A manifest that does not load is one stderr line and exit 1, never
    /// usage text (a `ValidationError`).
    @Test("models install exits 1 for a manifest that does not load")
    func unloadableManifestExitsOne() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("models-exit-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let absent = root.appendingPathComponent("absent.json").path
        let command = try ModelsInstallCommand.parse(["kgf-tiny", "--manifest", absent,
                                                      "--db", root.appendingPathComponent("estate").path])
        // The command's own stderr lines, through its stream seam, so the
        // refusal that fired is read back: the manifest's, naming its path, not
        // the estate's or the executable's. Nothing else in the process writes
        // here, so the line is the only one.
        var lines: [String] = []
        do {
            try await command.run(errorLine: { lines.append($0) })
            Issue.record("an unloadable manifest must fail")
        } catch let code as ExitCode {
            #expect(code == ExitCode.failure)
        }
        #expect(lines.count == 1 && lines[0].hasPrefix("mootx01 models install: ") && lines[0].contains(absent),
                "the manifest refusal names the manifest: \(lines)")
    }
}
#endif
