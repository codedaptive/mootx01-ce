#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import ModelRuntimeKit

extension ProcessModelRuntime {
    /// The `gliclass-coreai` descriptor for a finder's GLiClass member:
    /// `selector.aimodel` as the model, `tokenizer.json` and the member
    /// manifest, so the manager hashes each file the runtime reads. The
    /// runtime reads its label capacity, sequence length, temperature and pooling
    /// mode (`class_token_pooling`) from the listed manifest. The member's graph is the fp16 Neural Engine export
    /// (`embed_l<L>` and `encode_l<L>`), hence precision `fp16`.
    public static func gliclassMemberDescriptor(directory: URL) throws -> ModelPackageDescriptor {
        var assets = try files(in: directory.appendingPathComponent("selector.aimodel"), namePrefix: "model/")
        assets.append(try file(directory.appendingPathComponent("tokenizer.json"), name: "tokenizer.json"))
        assets.append(try file(directory.appendingPathComponent(GliclassMemberManifest.fileName), name: GliclassMemberManifest.fileName))
        return try memberDescriptor(directory: directory, assets: assets, tokenizerName: "tokenizer.json",
            architecture: "gliclass-coreai", precision: "fp16", backendABI: "coreai-gliclass-v1")
    }

    public static func arcticMemberDescriptor(directory: URL) throws -> ModelPackageDescriptor {
        let tokenizer = try ArcticMemberTokenizer.File.present(in: directory)
        var assets = try files(in: directory.appendingPathComponent("selector.aimodel"), namePrefix: "model/")
        assets.append(try file(directory.appendingPathComponent(tokenizer.name), name: tokenizer.name))
        assets.append(try file(directory.appendingPathComponent(ArcticMemberManifest.fileName), name: ArcticMemberManifest.fileName))
        return try memberDescriptor(directory: directory, assets: assets,
            tokenizerName: tokenizer == .tokenizerJSON ? tokenizer.name : nil,
            architecture: "arctic-finder-member-coreai", precision: "fp16", backendABI: ArcticMemberManifest.architectureName)
    }

    private static func memberDescriptor(directory: URL, assets: [ModelAsset], tokenizerName: String?, architecture: String,
                                         precision: String, backendABI: String) throws -> ModelPackageDescriptor {
        let (assets, installed, peak) = try measuredCharge(assets, receiptAt: ModelPackageReceipt.url(in: directory))
        let draft = ModelPackageDescriptor(packageID: "",
            checkpointRevision: assets.first(where: { $0.name == GliclassMemberManifest.fileName })!.sha256,
            assets: assets, tokenizerHash: tokenizerName.map { name in assets.first(where: { $0.name == name })!.sha256 } ?? "",
            architecture: architecture, precision: precision,
            backendABI: backendABI, adapterVersion: "kgf-finders-selected-tiny-v2",
            supportedTaskKinds: ["classification"], languages: ["en"],
            inputLimit: 64 * 1024, outputLimit: 0, installedBytes: installed, estimatedPeakBytes: peak)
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
