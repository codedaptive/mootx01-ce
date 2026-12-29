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
    @Test("The upgrade step installs the shipped defaults and passes without a manifest")
    func upgradeStepInstallsTheDefaults() async throws {
        let setup = try Setup(Self.extractorFiles(receipt: Self.receipt(Self.weights)))
        let executable = setup.root.appendingPathComponent("prefix/bin/mootx01")
        try FileManager.default.createDirectory(at: executable.deletingLastPathComponent(), withIntermediateDirectories: true)
        // The binary whose install directory holds the shipped manifest.
        try Data("placeholder".utf8).write(to: executable)
        let none = await ModelsCommand.installShippedDefaults(settingsDirectory: setup.settings, executableURL: executable,
            compiledCacheRoot: setup.root.appendingPathComponent("coreai-cache"), compile: nil)
        #expect(none.succeeded && none.lines == ["✓ model packages: no models manifest"])
        let share = setup.root.appendingPathComponent("prefix/share/mootx01")
        try FileManager.default.createDirectory(at: share, withIntermediateDirectories: true)
        let pins = setup.entry.files.map { ["path": $0.path, "sha256": $0.sha256, "bytes": $0.bytes] as [String: Any] }
        try Setup.manifest(tarball: setup.entry.url, archive: setup.entry.sha256, pins: pins, weights: Self.weights)
            .write(to: share.appendingPathComponent("models.json"))
        let outcome = await ModelsCommand.installShippedDefaults(settingsDirectory: setup.settings, executableURL: executable,
            compiledCacheRoot: setup.root.appendingPathComponent("coreai-cache"), compile: nil)
        #expect(outcome.succeeded, "\(outcome.lines)")
        #expect(outcome.lines.first?.hasPrefix("✓ kgf-tiny-q4: installed at ") == true)
        #expect(FileManager.default.fileExists(atPath: setup.target.appendingPathComponent(InstalledModelPackage.fileName).path))
    }

    @Test("Defaults install the finders, then an extractor, then a judge validated against the finders, and the judge is on by its package's default",
          arguments: ["", "nuextract-tiny-v1.5/"])
    func findersThenJudge(extractorFolder: String) async throws {
        let setup = try Setup(Self.extractorFiles(receipt: Self.receipt(Self.weights)))
        let (finderFiles, digest) = try Self.finderFiles()
        let finders = try Self.entry("kgf-finders", kind: .finder,
            tarballOf: try Self.source(finderFiles, in: setup.root, name: "finders"), in: setup.root)
        let judge = try Self.entry("kgf-judge", kind: .judge,
            tarballOf: try Self.source(Self.judgeFiles(templateSHA256: digest), in: setup.root, name: "judge"), in: setup.root)
        let extractorFiles = Self.extractorFiles(receipt: Self.receipt(Self.weights)).map { (extractorFolder + $0.0, $0.1) }
        let extractor = try Self.entry("kgf-tiny-q4", kind: .extractor,
            tarballOf: try Self.source(extractorFiles, in: setup.root, name: "tiny"), in: setup.root)
        let outcomes = await setup.installer.installDefaults(try Self.defaultsManifest([judge, extractor, finders]))
        let allSucceeded = outcomes.allSatisfy { $0.succeeded }
        #expect(allSucceeded, "\(outcomes)")
        let ids = outcomes.compactMap { outcome -> String? in
            guard case .installed(let id, _, _) = outcome else { return nil }
            return id
        }
        #expect(ids == ["kgf-finders", "kgf-tiny-q4", "kgf-judge"])
        let fact = try #require(try setup.config()["fact_extraction"] as? [String: Any])
        #expect(fact["selector_package"] as? String == setup.models.appendingPathComponent("kgf-finders").path)
        #expect(fact["judge_package"] as? String == setup.models.appendingPathComponent("kgf-judge").path)
        let tiny = setup.models.appendingPathComponent("kgf-tiny-q4/\(extractorFolder)")
        #expect(fact["coreai_asset"] as? String == tiny.appendingPathComponent("nuextract-tiny-q4.aimodel").path)
        #expect(fact["coreai_tokenizer"] as? String == tiny.appendingPathComponent("tokenizer.json").path)
        #expect(ModelPackageInstaller.statusLines(settingsDirectory: setup.settings) == [
            "  kgf-finders (finder, coreai): weights \(Self.weights)",
            "  kgf-judge (judge, coreai): weights \(Self.weights)",
            "  kgf-tiny-q4 (extractor, coreai): weights \(Self.weights)"])
        #expect(fact["judge"] == nil)
        #expect(FactChainSwitches.statusLines(settingsDirectory: setup.settings, preferences: .unset)[1] == "Fact judge: on (package)")
    }

    @Test("A default judge without a finder is refused on a new install and writes no judge key")
    func judgeWithoutFinder() async throws {
        let setup = try Setup(Self.extractorFiles(receipt: Self.receipt(Self.weights)))
        let (_, digest) = try Self.finderFiles()
        let judge = try Self.entry("kgf-judge", kind: .judge,
            tarballOf: try Self.source(Self.judgeFiles(templateSHA256: digest), in: setup.root, name: "judge"), in: setup.root)
        let outcomes = await setup.installer.installDefaults(try Self.defaultsManifest([judge, setup.entry]))
        #expect(outcomes.map { $0.succeeded } == [true, false], "\(outcomes)")
        #expect(outcomes.last == .refused(id: "kgf-judge",
            reason: "the package does not validate: a judge package needs the finder package installed first"))
        let fact = try #require(try setup.config()["fact_extraction"] as? [String: Any])
        #expect(fact["judge_package"] == nil)
        #expect(fact["judge"] == nil)
        #expect(!FileManager.default.fileExists(atPath: setup.models.appendingPathComponent("kgf-judge").path))
    }
}
#endif
