import CryptoKit
import Foundation
import Testing
import FactExtractionKitTestSupport
import ModelRuntimeKit

enum RuntimeAssetFixtures {
    #if os(macOS) && canImport(CoreAI)
    static func standalonePackage() throws -> URL {
        let directory = try arcticPackage(conformance: TemplateProjectionConformanceTests.conformance, extra: [:]).resolvingSymlinksInPath()
        try modelAndVocabulary(directory)
        return directory
    }
    #endif

    static func memberPackage() throws -> URL {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent("runtime-assets-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        try modelAndVocabulary(directory)
        let manifest = #"{"schema_version":1,"architecture":"arctic-finder-member-v1","heads":{"categories":{"kind":"multilabel","labels":["age"]}},"head_hidden_size":1,"temperature":1}"#
        try Data(manifest.utf8).write(to: directory.appendingPathComponent("member_manifest.json"))
        return directory
    }

    static func modelAndVocabulary(_ directory: URL) throws {
        try Data("dummy model".utf8).write(to: directory.appendingPathComponent("selector.aimodel"))
        try Data("[PAD]\n[UNK]\n[CLS]\n[SEP]\n".utf8).write(to: directory.appendingPathComponent("vocab.txt"))
    }

    #if os(macOS) && canImport(CoreAI)
    static func descriptor(_ directory: URL, member: Bool) throws -> ModelPackageDescriptor {
        let tokenizers = ["vocab.txt", "tokenizer.json"].filter {
            FileManager.default.fileExists(atPath: directory.appendingPathComponent($0).path)
        }
        let names = ["selector.aimodel"] + tokenizers + (member
            ? ["member_manifest.json"] : ["selector_manifest.json", "templates/age.json"])
        let templateFiles = FileManager.default.enumerator(at: directory.appendingPathComponent("templates"),
            includingPropertiesForKeys: nil)?.allObjects.compactMap { $0 as? URL } ?? []
        let assets = try names.map { name in
            let url = name == "templates/age.json"
                ? try #require(templateFiles.first { $0.lastPathComponent == "age.json" })
                : directory.appendingPathComponent(name)
            let bytes = try Data(contentsOf: url)
            return ModelAsset(name: name, path: url.path,
                sha256: SHA256.hash(data: bytes).map { String(format: "%02x", $0) }.joined(), bytes: Int64(bytes.count))
        }
        let descriptor = ModelPackageDescriptor(packageID: "fixture", checkpointRevision: "fixture", assets: assets,
            tokenizerHash: "", architecture: member ? "arctic-finder-member-coreai" : "arctic-template-selector-coreai",
            precision: "fp16", backendABI: member ? "arctic-finder-member-v1" : "arctic-cls-multihead-v1",
            adapterVersion: "fixture", supportedTaskKinds: ["classification"], languages: ["en"],
            inputLimit: 1024, outputLimit: 0, installedBytes: assets.reduce(0) { $0 + $1.bytes }, estimatedPeakBytes: 1024)
        var roots = ["selector.aimodel"] + tokenizers
        roots += member ? ["member_manifest.json"] : ["selector_manifest.json", "templates"]
        try descriptor.validateAssetCoverage(roots: roots.map { directory.appendingPathComponent($0) })
        return descriptor
    }
    #endif
}
