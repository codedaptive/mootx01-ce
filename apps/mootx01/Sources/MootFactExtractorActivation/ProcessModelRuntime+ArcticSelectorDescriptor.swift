#if os(macOS) && canImport(CoreAI)
import CorpusKitProviders
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import LatticeLibProviders
import ModelRuntimeKit
import ModelRuntimeKitProviders
import MootProductIdentity

extension ProcessModelRuntime {
    /// The standalone Arctic selector package's descriptor: the Core AI
    /// selector, its templates, vocabulary and manifest, charged the measured
    /// peak of the receipt beside `selector.aimodel` (`measuredCharge`).
    public static func arcticSelectorDescriptor(directory: URL) throws -> ModelPackageDescriptor {
        let manifest = try ArcticSelectorManifest(directory: directory)
        var assets = try files(in: directory.appendingPathComponent("selector.aimodel"), namePrefix: "model/")
        assets += try files(in: directory.appendingPathComponent("templates"), namePrefix: "templates/")
        assets.append(try file(directory.appendingPathComponent("vocab.txt"), name: "vocab.txt"))
        assets.append(try file(directory.appendingPathComponent("selector_manifest.json"), name: "selector_manifest.json"))
        // The package directory may also hold other backends' files, so the
        // receipt is named for the Core AI asset it measured.
        let (charged, installed, peak) = try measuredCharge(assets,
            receiptAt: ModelPackageReceipt.url(
                beside: directory.appendingPathComponent("selector.aimodel")))
        assets = charged
        let draft = ModelPackageDescriptor(packageID: "", checkpointRevision: manifest.templateSHA256,
            // Empty: the manager's asset check requires the tokenizer hash to belong to an asset
            // named for a tokenizer, and this package's vocabulary is `vocab.txt`, hashed as an asset.
            assets: assets, tokenizerHash: "",
            architecture: "arctic-template-selector-coreai", precision: "fp16",
            backendABI: "arctic-cls-multihead-v1", adapterVersion: "arctic-selected-tiny-v2",
            supportedTaskKinds: ["classification"], languages: ["en"], inputLimit: 64 * 1024,
            outputLimit: 0, installedBytes: installed, estimatedPeakBytes: peak)
        let result = ModelPackageDescriptor(packageID: try draft.derivedPackageID(),
            checkpointRevision: draft.checkpointRevision, assets: draft.assets, tokenizerHash: draft.tokenizerHash,
            architecture: draft.architecture, precision: draft.precision, backendABI: draft.backendABI,
            adapterVersion: draft.adapterVersion, supportedTaskKinds: draft.supportedTaskKinds,
            languages: draft.languages, inputLimit: draft.inputLimit, outputLimit: draft.outputLimit,
            installedBytes: draft.installedBytes, estimatedPeakBytes: draft.estimatedPeakBytes)
        try result.validateIdentity()
        return result
    }
}
#endif
