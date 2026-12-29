import Foundation
import Testing
import ModelRuntimeKit

/// One row of `modelLocations()`: the listed assets as (name, path) pairs and
/// the expected file URLs as literal strings, nil when it throws `assetMismatch`.
struct ModelLocationsCase: Sendable, CustomTestStringConvertible {
    let testDescription: String
    let assets: [(name: String, path: String)]
    let model: String?
    let tokenizer: String?
}

@Suite("ModelPackageDescriptor.modelLocations")
struct ModelPackageDescriptorModelLocationsTests {
    @Test("modelLocations gives the model directory and the tokenizer from the asset paths, or assetMismatch", arguments: [
        ModelLocationsCase(testDescription: "found",
            assets: [("model/weights.bin", "/pkg/m/weights.bin"), ("tokenizer.json", "/pkg/tok/tokenizer.json")],
            model: "file:///pkg/m/", tokenizer: "file:///pkg/tok/tokenizer.json"),
        ModelLocationsCase(testDescription: "nested member: the directory is the root of model/",
            assets: [("tokenizer.json", "/t/tokenizer.json"), ("model/c.aimodel/w.bin", "/x/m/c.aimodel/w.bin")],
            model: "file:///x/m/", tokenizer: "file:///t/tokenizer.json"),
        ModelLocationsCase(testDescription: "tokenizer missing",
            assets: [("model/weights.bin", "/pkg/m/weights.bin")], model: nil, tokenizer: nil),
        ModelLocationsCase(testDescription: "model member missing",
            assets: [("tokenizer.json", "/pkg/tok/tokenizer.json"), ("weights.bin", "/pkg/m/weights.bin")],
            model: nil, tokenizer: nil),
        ModelLocationsCase(testDescription: "member path does not end with its name",
            assets: [("model/weights.bin", "/pkg/m/other.bin"), ("tokenizer.json", "/pkg/tok/tokenizer.json")],
            model: nil, tokenizer: nil)
    ])
    func modelLocations(row: ModelLocationsCase) throws {
        let descriptor = ModelPackageDescriptor(packageID: "p", checkpointRevision: "r",
            assets: row.assets.map { ModelAsset(name: $0.name, path: $0.path, sha256: "", bytes: 0) }, tokenizerHash: "",
            architecture: "a", precision: "fp16", backendABI: "b", adapterVersion: "v", supportedTaskKinds: [],
            languages: [], inputLimit: 1, outputLimit: 0, installedBytes: 0, estimatedPeakBytes: 1)
        guard let model = row.model, let tokenizer = row.tokenizer else {
            #expect(throws: RuntimeFailure.assetMismatch) { try descriptor.modelLocations() }
            return
        }
        let locations = try descriptor.modelLocations()
        #expect(locations.model.absoluteString == model)
        #expect(locations.model.hasDirectoryPath)
        #expect(locations.tokenizer.absoluteString == tokenizer)
        #expect(!locations.tokenizer.hasDirectoryPath)
    }
}
