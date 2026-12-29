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
    @Test("A finder install refuses schema 1, missing pooling and an unknown pooling mode, and installs a schema-2 first-pooling member")
    func finderInstallRefusesASchemaOneGliclassMemberAndInstallsAFirstPoolingOne() async throws {
        let setup = try Setup(Self.extractorFiles(receipt: Self.receipt(Self.weights)))
        let (finderFiles, _) = try Self.finderFiles()
        let directory = try Self.source(finderFiles, in: setup.root, name: "finders")
        let memberPath = "factoid_gliclass/member_manifest.json"
        let original = try #require(finderFiles.first { $0.0 == memberPath }?.1)
        let manifestURL = directory.appendingPathComponent(memberPath)
        let originalManifest = try #require(try JSONSerialization.jsonObject(with: original) as? [String: Any])
        let cases: [(schemaVersion: Int, pooling: String?)] = [(1, "first"), (2, nil), (2, "max")]
        for invalid in cases {
            var manifest = originalManifest
            manifest["schema_version"] = invalid.schemaVersion
            if let pooling = invalid.pooling { manifest["class_token_pooling"] = pooling }
            else { manifest.removeValue(forKey: "class_token_pooling") }
            try JSONSerialization.data(withJSONObject: manifest).write(to: manifestURL)
            let invalidMember = try Self.entry("kgf-finders", kind: .finder, tarballOf: directory, in: setup.root)
            let refused = await setup.installer.install(invalidMember)
            #expect(refused == .refused(id: "kgf-finders",
                                       reason: "the package does not validate: invalid GLiClass finder member"))
            #expect(!FileManager.default.fileExists(atPath: setup.models.appendingPathComponent("kgf-finders").path))
            let refusedConfig = try #require(try setup.config()["fact_extraction"] as? [String: Any])
            #expect(refusedConfig["selector_package"] == nil)
            #expect(setup.leftovers().isEmpty)
        }

        try original.write(to: manifestURL)
        let firstPooling = try Self.entry("kgf-finders", kind: .finder, tarballOf: directory, in: setup.root)
        let installed = await setup.installer.install(firstPooling)
        guard case .installed(let id, _, _) = installed else {
            Issue.record("the schema-2 first-pooling finder must install: \(installed)"); return
        }
        #expect(id == "kgf-finders")
        let installedConfig = try #require(try setup.config()["fact_extraction"] as? [String: Any])
        #expect(installedConfig["selector_package"] as? String == setup.models.appendingPathComponent("kgf-finders").path)
        #expect(setup.leftovers().isEmpty)
    }

    @Test("The install places a finder whose member has no receipt")
    func installPlacesFinderMemberWithoutReceipt() async throws {
        let setup = try Setup(Self.extractorFiles(receipt: Self.receipt(Self.weights)))
        let (finderFiles, _) = try Self.finderFiles()
        let finders = try Self.entry("kgf-finders", kind: .finder, tarballOf: try Self.source(
            finderFiles.filter { $0.0 != "fact_arctic/export-receipt.json" }, in: setup.root, name: "finders"), in: setup.root)
        guard case .installed(let id, _, _) = await setup.installer.install(finders) else {
            Issue.record("a finder whose member has no receipt must install"); return
        }
        #expect(id == "kgf-finders")
    }

    /// A Core AI cache entry the Neural Engine refuses aborts every load of its asset until it is
    /// removed, so installing a finder or judge (or finding it installed, as `mootx01 upgrade` does) removes its
    /// assets' entries for the product's process names under every OS version, and nothing else.
    @Test("Installing a finder removes exactly its assets' compiled Core AI cache entries, again when already installed; an extractor's stay")
    func installClearsTheCompiledCacheEntriesOfFinders() async throws {
        let setup = try Setup(Self.extractorFiles(receipt: Self.receipt(Self.weights)))
        let hash = Data((0..<32).map { UInt8($0) })
        let hex = hash.map { String(format: "%02x", $0) }.joined()
        let cache = setup.root.appendingPathComponent("coreai-cache")
        // The asset's entries for the CLI and the daemon (two OS versions), another program's entry for the same
        // asset, and the product's entry for another asset.
        let entries = [("26A1", "mootx01", hex), ("26B5", "mootx01-daemon", hex), ("26A1", "org.python.python", hex),
                       ("26A1", "mootx01", String(repeating: "ab", count: 32))]
            .map { cache.appendingPathComponent($0.0).appendingPathComponent($0.1).appendingPathComponent($0.2) }
        func seed() throws {
            for entry in entries {
                try FileManager.default.createDirectory(at: entry, withIntermediateDirectories: true)
                try Data("graph".utf8).write(to: entry.appendingPathComponent("program.bin"))
            }
        }
        func present() -> [Bool] { entries.map { FileManager.default.fileExists(atPath: $0.path) } }
        let installer = ModelsCommand.installer(settingsDirectory: setup.settings, compiledCacheRoot: cache)
        let (finderFiles, _) = try Self.finderFiles()
        let finders = try Self.entry("kgf-finders", kind: .finder, tarballOf: try Self.source(
            finderFiles + [("fact_arctic/selector.aimodel/main.hash", hash)], in: setup.root, name: "finders"), in: setup.root)
        try seed()
        guard case .installed = await installer.install(finders) else { Issue.record("the finders installed"); return }
        #expect(present() == [false, false, true, true])
        try seed()
        #expect(await installer.install(finders) == .unchanged(id: "kgf-finders"))
        #expect(present() == [false, false, true, true])
        let tiny = try Self.entry("kgf-tiny-q4", kind: .extractor, tarballOf: try Self.source(
            Self.extractorFiles(receipt: Self.receipt(Self.weights)) + [("nuextract-tiny-q4.aimodel/main.hash", hash)],
            in: setup.root, name: "tiny"), in: setup.root)
        try seed()
        guard case .installed = await installer.install(tiny) else { Issue.record("the extractor installed"); return }
        #expect(present() == [true, true, true, true])
    }
}
#endif
