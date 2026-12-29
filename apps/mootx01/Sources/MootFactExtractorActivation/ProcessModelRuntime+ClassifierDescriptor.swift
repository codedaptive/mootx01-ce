#if os(macOS) && canImport(CoreAI)
import Foundation
import LatticeLibProviders
import ModelRuntimeKit

extension ProcessModelRuntime {
    public static func classifierDescriptor(modelURL: URL, tokenizerURL: URL,
                                            checkpointRevision: String) throws -> ModelPackageDescriptor {
        var assets = try files(in: modelURL, namePrefix: "model/")
        assets.append(try file(tokenizerURL, name: "tokenizer.json"))
        let (charged, installed, peak) = try measuredCharge(
            assets, receiptAt: ModelRuntimeKit.ModelPackageReceipt.url(beside: modelURL))
        assets = charged
        let provisional = ModelPackageDescriptor(packageID: "",
            checkpointRevision: checkpointRevision, assets: assets,
            tokenizerHash: assets.first(where: { $0.name == "tokenizer.json" })!.sha256,
            architecture: LatticeClassifierGraph.fgzArchitecture, precision: "fp16",
            backendABI: "coreai-gliclass-v1", adapterVersion: "1",
            supportedTaskKinds: ["classification"], languages: ["en"],
            inputLimit: 64 * 1024, outputLimit: 0,
            installedBytes: installed, estimatedPeakBytes: peak)
        let descriptor = ModelPackageDescriptor(packageID: try provisional.derivedPackageID(),
            checkpointRevision: provisional.checkpointRevision, assets: provisional.assets,
            tokenizerHash: provisional.tokenizerHash, architecture: provisional.architecture,
            precision: provisional.precision, backendABI: provisional.backendABI,
            adapterVersion: provisional.adapterVersion, supportedTaskKinds: provisional.supportedTaskKinds,
            languages: provisional.languages, inputLimit: provisional.inputLimit,
            outputLimit: provisional.outputLimit, installedBytes: provisional.installedBytes,
            estimatedPeakBytes: provisional.estimatedPeakBytes)
        try descriptor.validateIdentity()
        return descriptor
    }
}
#endif
