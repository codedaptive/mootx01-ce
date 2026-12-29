#if os(macOS) && canImport(CoreAI)
import CryptoKit
import FactExtractionKitProviders
import Foundation
import ModelRuntimeKit
import Testing

private enum ArcticExportFixture {
    static var directory: URL? {
        guard let path = ProcessInfo.processInfo.environment["MOOT_SELECTOR_CONTRACT_FIXTURE"], !path.isEmpty else { return nil }
        return URL(fileURLWithPath: path, isDirectory: true)
    }

    static func descriptor(_ directory: URL) throws -> ModelPackageDescriptor {
        let enumerator = try #require(FileManager.default.enumerator(at: directory, includingPropertiesForKeys: [.isRegularFileKey]))
        var assets: [ModelAsset] = []
        for case let url as URL in enumerator {
            guard try url.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile == true else { continue }
            let name = String(url.path.dropFirst(directory.path.count + 1))
            let data = try Data(contentsOf: url)
            let digest = SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
            assets.append(ModelAsset(name: name, path: url.path, sha256: digest, bytes: Int64(data.count)))
        }
        let installed = assets.reduce(Int64(0)) { $0 + $1.bytes }
        return ModelPackageDescriptor(packageID: "", checkpointRevision: "r1", assets: assets, tokenizerHash: "",
            architecture: "arctic-template-selector-coreai", precision: "fp32", backendABI: "arctic-cls-multihead-v1",
            adapterVersion: "1", supportedTaskKinds: ["classification"], languages: ["en"], inputLimit: 65536,
            outputLimit: 0, installedBytes: installed, estimatedPeakBytes: installed)
    }
}

/// Exported routing-head probabilities match the reference logits to 1e-5.
/// Swift unload is terminal, its factory has no digest parameter, and categorical heads are unscored.
@Test("exported selector forward parity", .enabled(if: ArcticExportFixture.directory != nil,
    "set MOOT_SELECTOR_CONTRACT_FIXTURE to an exported selector fixture"))
func exportedSelectorForwardParity() async throws {
    let directory = try #require(ArcticExportFixture.directory)
    let manifest = try ArcticSelectorManifest(directory: directory)
    let reference = try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: directory.appendingPathComponent("reference.json"))) as? [String: Any])
    let text = try #require(reference["text"] as? String)
    let logits = try #require(reference["logits"] as? [String: [Double]])
    let backend = try await CoreAIArcticSelectorFactory(directory: directory).load(descriptor: ArcticExportFixture.descriptor(directory))
    let response = try await backend.classify(ClassificationRequest(requestID: UUID(), text: text, labels: manifest.routingLabels,
        multiLabel: true, taskRecipe: "arctic-template-selector-v1", limit: manifest.routingLabels.count,
        deadline: Date().addingTimeInterval(60)))
    let scores = Dictionary(uniqueKeysWithValues: response.scores.map { ($0.labelID, $0.value) })
    for head in manifest.headOrder where head == "categories" || head.hasPrefix("variant__") {
        let labels = try #require(manifest.heads[head]?.labels)
        let values = try #require(logits[head])
        #expect(labels.count == values.count)
        for (label, logit) in zip(labels, values) {
            let score = try #require(scores[head + "/" + label])
            #expect(abs(score - 1 / (1 + exp(-logit))) < 1e-5, "\(head)/\(label)")
        }
    }
    await backend.unload()
}
#endif
