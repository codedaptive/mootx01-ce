#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import ModelRuntimeKit
import ModelRuntimeKitTestSupport
import Testing
@testable import MootFactExtractorActivation
@testable import Mootx01TestSupport

@Suite("Installed package activation")
struct InstalledPackageActivationTests {
    static let weights = "tiny-entry/q4-s42/best@8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac"

    /// Write the install record for every regular file under `directory`.
    static func writeRecord(_ directory: URL, kind: String) throws {
        let files = try InstalledModelPackage.regularFiles(under: directory).sorted().map { path in
            let data = try Data(contentsOf: directory.appendingPathComponent(path))
            return InstalledModelPackage.File(path: path, sha256: FinderPackageFixture.sha(data), bytes: Int64(data.count))
        }
        try InstalledModelPackage(id: "p", kind: kind, runtime: "coreai", archiveSHA256: String(repeating: "a", count: 64),
            weightsID: weights, files: files).encoded().write(to: directory.appendingPathComponent(InstalledModelPackage.fileName))
    }

    static func tinyPackage(assetName: String = "nuextract-tiny-q4.aimodel", prefix: String = "") throws -> (root: URL, asset: URL, tokenizer: URL) {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("installed-tiny-\(UUID().uuidString)")
            .resolvingSymlinksInPath()
        do {
            let directory = prefix.isEmpty ? root : root.appendingPathComponent(prefix)
            let asset = directory.appendingPathComponent(assetName)
            let tokenizer = directory.appendingPathComponent("tokenizer.json")
            try FileManager.default.createDirectory(at: asset, withIntermediateDirectories: true)
            try Data("placeholder weights".utf8).write(to: asset.appendingPathComponent("main.mlirb"))
            try Data("{}".utf8).write(to: tokenizer)
            try Data(#"{"schema_version":1,"precision":"q4","weights_id":"\#(weights)","prefill_tokens":1024,"measured_peak_bytes":2291009624}"#.utf8)
                .write(to: directory.appendingPathComponent(NuExtractExportReceipt.fileName))
            try writeRecord(root, kind: "extractor")
            return (root, asset, tokenizer)
        } catch {
            try? FileManager.default.removeItem(at: root)
            throw error
        }
    }

    @Test("A tampered and an oversized pinned file are each refused before any load", arguments: ["", "tiny/"])
    func tamperedAndOversizedFilesAreRefused(prefix: String) throws {
        let package = try Self.tinyPackage(prefix: prefix)
        defer { try? FileManager.default.removeItem(at: package.root) }
        func activate() throws {
            _ = try ProcessModelRuntime.extractor(assetURL: package.asset, tokenizerURL: package.tokenizer,
                modelVersion: "test")
        }
        #expect(try ProcessModelRuntime.validateInstalledPackage(kind: "extractor", directory: package.root,
            selectorDirectory: nil) == Self.weights)
        try activate()
        let weights = package.asset.appendingPathComponent("main.mlirb")
        try Data("placeholder weighTs".utf8).write(to: weights)
        #expect(throws: FactExtractionError.invalidRequest(
            "installed model package refused: \(prefix)nuextract-tiny-q4.aimodel/main.mlirb does not match its pinned sha256")) { try activate() }
        try Data("placeholder weights, and more".utf8).write(to: weights)
        #expect(throws: FactExtractionError.invalidRequest(
            "installed model package refused: \(prefix)nuextract-tiny-q4.aimodel/main.mlirb is 29 bytes; the manifest pins 19")) { try activate() }
    }

    @Test("Compile-ahead refuses a tampered extractor before any descriptor")
    func compileAheadRefusesATamperedExtractor() throws {
        let package = try Self.tinyPackage()
        defer { try? FileManager.default.removeItem(at: package.root) }
        try Data("placeholder weighTs".utf8).write(to: package.asset.appendingPathComponent("main.mlirb"))
        #expect(throws: FactExtractionError.invalidRequest(
            "installed model package refused: nuextract-tiny-q4.aimodel/main.mlirb does not match its pinned sha256")) {
            try ProcessModelRuntime.compileDescriptors(packageDirectory: package.root, selectorDirectory: nil)
        }
    }

    @Test("The receipt's weights ID is the Tiny descriptor's checkpoint revision")
    func weightsIDRidesTheCheckpointRevision() throws {
        let package = try Self.tinyPackage()
        defer { try? FileManager.default.removeItem(at: package.root) }
        let descriptor = try ProcessModelRuntime.tinyDescriptor(assetURL: package.asset, tokenizerURL: package.tokenizer,
            modelVersion: "fallback")
        #expect(descriptor.checkpointRevision == Self.weights)
        #expect(try ProcessModelRuntime.validateInstalledPackage(kind: "extractor", directory: package.root,
            selectorDirectory: nil) == Self.weights)
        #expect(try ProcessModelRuntime.installedPackageKeys(kind: "extractor", directory: package.root)
                == ["coreai_asset": package.asset.path, "coreai_tokenizer": package.tokenizer.path])
    }

    @Test("Extractor install validation accepts absent or unparsable receipts and resolves precision", arguments: [
        (receipt: Optional<String>.none, assetName: "tiny-q4.aimodel", precision: Optional<String>.none, missingPrecision: false),
        (receipt: Optional("not json"), assetName: "tiny-q4.aimodel", precision: Optional<String>.none, missingPrecision: false),
        (receipt: Optional(#"{"schema_version":1}"#), assetName: "tiny-q4.aimodel", precision: Optional<String>.none, missingPrecision: false),
        (receipt: Optional<String>.none, assetName: "tiny.aimodel", precision: Optional("q8"), missingPrecision: false),
        (receipt: Optional<String>.none, assetName: "tiny.aimodel", precision: Optional<String>.none, missingPrecision: true)
    ])
    func extractorInstallValidation(row: (receipt: String?, assetName: String, precision: String?, missingPrecision: Bool)) throws {
        let package = try Self.tinyPackage()
        defer { try? FileManager.default.removeItem(at: package.root) }
        try FileManager.default.removeItem(at: package.root.appendingPathComponent(InstalledModelPackage.fileName))
        let receipt = package.root.appendingPathComponent(NuExtractExportReceipt.fileName)
        try FileManager.default.removeItem(at: receipt)
        if let text = row.receipt { try Data(text.utf8).write(to: receipt) }
        try FileManager.default.moveItem(at: package.asset, to: package.root.appendingPathComponent(row.assetName))
        try Self.writeRecord(package.root, kind: "extractor")
        if row.missingPrecision {
            #expect(throws: FactExtractionError.invalidRequest(CoreAITinyPackage.missingPrecisionReason)) {
                try ProcessModelRuntime.validateInstalledPackage(kind: "extractor", directory: package.root,
                    selectorDirectory: nil, coreAIPrecision: row.precision)
            }
        } else {
            #expect(try ProcessModelRuntime.validateInstalledPackage(kind: "extractor", directory: package.root,
                selectorDirectory: nil, coreAIPrecision: row.precision) == nil)
        }
    }

    @Test("Extractor install validation refuses an oversized receipt as tampering")
    func extractorInstallValidationRefusesOversizedReceipt() throws {
        let package = try Self.tinyPackage()
        defer { try? FileManager.default.removeItem(at: package.root) }
        try FileManager.default.removeItem(at: package.root.appendingPathComponent(InstalledModelPackage.fileName))
        try Data(repeating: 32, count: 65_537).write(to: package.root.appendingPathComponent(NuExtractExportReceipt.fileName))
        try Self.writeRecord(package.root, kind: "extractor")
        #expect(throws: FactExtractionError.invalidRequest(
            "the export receipt is refused: NuExtract receipt tampered: export receipt is not a regular file within the size bound")) {
            try ProcessModelRuntime.validateInstalledPackage(kind: "extractor", directory: package.root, selectorDirectory: nil)
        }
    }

    @Test("Install validation is the activation's: a finder and a judge validate, a package without a record does not")
    func finderAndJudgeValidate() throws {
        let selector = try FinderPackageFixture.make()
        defer { try? FileManager.default.removeItem(at: selector) }
        #expect(throws: FactExtractionError.invalidRequest("installed model package has no install record")) {
            _ = try ProcessModelRuntime.validateInstalledPackage(kind: "finder", directory: selector, selectorDirectory: nil)
        }
        try Self.writeRecord(selector, kind: "finder")
        #expect(try ProcessModelRuntime.validateInstalledPackage(kind: "finder", directory: selector, selectorDirectory: nil) == nil)
        // A stub judge over the finder package's library; its record sits beside its manifest.
        let judge = FileManager.default.temporaryDirectory.appendingPathComponent("installed-judge-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: judge) }
        try FileManager.default.createDirectory(at: judge, withIntermediateDirectories: true)
        let table = Data(#"{"default_confidence":0.4,"entries":[]}"#.utf8)
        try table.write(to: judge.appendingPathComponent("stub_judge_table.json"))
        let digest = try SelectorTemplatePackage.installedLibrary(directory: selector).digest
        try JSONSerialization.data(withJSONObject: ["schema_version": 2, "architecture": "stub-judge-v1",
            "prompt_format": "judge-prompt-v1", "template_sha256": digest,
            "files_sha256": ["stub_judge_table.json": FinderPackageFixture.sha(table)]])
            .write(to: judge.appendingPathComponent("judge_manifest.json"))
        try Self.writeRecord(judge, kind: "judge")
        #expect(try ProcessModelRuntime.validateInstalledPackage(kind: "judge", directory: judge, selectorDirectory: selector) == nil)
        #expect(throws: FactExtractionError.invalidRequest("a judge package needs the finder package installed first")) {
            _ = try ProcessModelRuntime.validateInstalledPackage(kind: "judge", directory: judge, selectorDirectory: nil)
        }
    }

    @Test(arguments: [
        (overrides: [String: String](), refusal: Optional<String>.none),
        (overrides: ["adapter_inputs": "[]"], refusal: Optional("the base package is refused: base manifest is malformed: adapter_inputs is not a non-empty array")),
        (overrides: ["checkpoint_sha256": #""abc""#], refusal: Optional("the base package is refused: base manifest is malformed: checkpoint_sha256 is not 64 lowercase hex characters"))
    ])
    func aBasePackageReturnsItsCheckpointDigestAndNoKeys(row: (overrides: [String: String], refusal: String?)) throws {
        let directory = try LoRAFixtureWriter.temporaryDirectory().resolvingSymlinksInPath()
        defer { try? FileManager.default.removeItem(at: directory) }
        try LoRAFixtureWriter.baseManifest(overrides: row.overrides)
            .write(to: directory.appendingPathComponent(LoRABaseManifest.fileName))
        try Self.writeRecord(directory, kind: "base")
        if let refusal = row.refusal {
            #expect(throws: FactExtractionError.invalidRequest(refusal)) {
                try ProcessModelRuntime.validateInstalledPackage(kind: "base", directory: directory, selectorDirectory: nil)
            }
        } else {
            #expect(try ProcessModelRuntime.validateInstalledPackage(kind: "base", directory: directory,
                selectorDirectory: nil) == LoRAFixtureWriter.checkpoint)
        }
        #expect(try ProcessModelRuntime.installedPackageKeys(kind: "base", directory: directory) == [:])
    }

    @Test(arguments: [
        (form: "runtime-lora-v1", name: "layers.0.q_proj.a", end: 8, refusal: Optional<String>.none),
        (form: "runtime-lora-v0", name: "layers.0.q_proj.a", end: 8,
         refusal: Optional("the adapter package is refused: adapter qa manifest is malformed: form runtime-lora-v0 is not runtime-lora-v1")),
        (form: "runtime-lora-v1", name: "missing", end: 8,
         refusal: Optional(#"the adapter package is refused: adapter qa tensor names differ: missing ["missing"], unexpected ["layers.0.q_proj.a"]"#)),
        (form: "runtime-lora-v1", name: "layers.0.q_proj.a", end: 6,
         refusal: Optional("the adapter package is refused: adapter qa tensor layers.0.q_proj.a byte size does not match its shape"))
    ])
    func anAdapterPackageValidatesItsTensorsWithoutABaseAndReturnsNoKeys(
        row: (form: String, name: String, end: Int, refusal: String?)
    ) throws {
        let root = try LoRAFixtureWriter.temporaryDirectory().resolvingSymlinksInPath()
        defer { try? FileManager.default.removeItem(at: root) }
        let directory = root.appendingPathComponent("qa")
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        try LoRAFixtureWriter.adapterManifest(id: "qa", overrides: [
            "form": #""\#(row.form)""#, "rank": "2",
            "tensors": #"[{"name":"\#(row.name)","shape":[2,2],"dtype":"float16"}]"#
        ]).write(to: directory.appendingPathComponent(LoRAAdapterManifest.fileName))
        let header = #"{"layers.0.q_proj.a":{"dtype":"F16","shape":[2,2],"data_offsets":[0,\#(row.end)]}}"#
        try LoRAFixtureWriter.safetensors(header: Data(header.utf8), body: Array(repeating: 0, count: 8))
            .write(to: directory.appendingPathComponent(LoRATensorFile.fileName))
        try Self.writeRecord(directory, kind: "adapter")
        if let refusal = row.refusal {
            #expect(throws: FactExtractionError.invalidRequest(refusal)) {
                try ProcessModelRuntime.validateInstalledPackage(kind: "adapter", directory: directory, selectorDirectory: nil)
            }
        } else {
            #expect(try ProcessModelRuntime.validateInstalledPackage(kind: "adapter", directory: directory,
                selectorDirectory: nil) == "2711c495332fbd9ab5890d520e59d5348668b5ed622cabb88a9ad9447479bde4")
        }
        #expect(try ProcessModelRuntime.installedPackageKeys(kind: "adapter", directory: directory) == [:])
    }
}
#endif
