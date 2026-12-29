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
    /// The Tiny extractor's preferred compute unit for this process
    /// (`fact_extraction.extractor_unit`): `extractor` sets it from the served
    /// estate's row before the Tiny loads, and `tinyFactory` reads it at each
    /// load. Process-wide because the manager and its models are (the
    /// encoders' `MOOTX01_ENCODER_UNIT` is too). The GPU until set.
    static let tinyUnit = TinyUnit()

    /// A lock-guarded `FactComputeUnit`, the one mutable setting `tinyFactory` reads.
    final class TinyUnit: @unchecked Sendable {
        private let lock = NSLock()
        private var unit: FactComputeUnit = .gpu
        /// The unit in force.
        var value: FactComputeUnit { lock.withLock { unit } }
        /// Set the unit for every later Tiny load.
        func set(_ value: FactComputeUnit) { lock.withLock { unit = value } }
    }

    static func tinyFactory(mootai: MootAIChildSlot = ProcessModelRuntime.mootaiChild)
        -> NuExtractRuntimeBackendFactory {
        NuExtractRuntimeBackendFactory(
            makeExtractor: { descriptor in
                try CoreAITinyPackage.validate(descriptor)
                let (modelURL, tokenizerURL) = try descriptor.modelLocations()
                let listed = try NuExtractReceiptFields.listed(in: descriptor)
                try descriptor.validateAssetCoverage(roots: [modelURL, tokenizerURL] + (listed.map { [$0.url] } ?? []))
                guard let child = mootai.child else { throw RuntimeFailure.unavailableBackend }
                return try CoreAINuExtractFactExtractor(
                    child: child,
                    assetURL: modelURL, tokenizerURL: tokenizerURL,
                    modelVersion: descriptor.checkpointRevision, prefillTokens: listed?.fields.prefillTokens, engine: .tiny,
                    preferredUnit: ProcessModelRuntime.tinyUnit.value)
            },
            unload: { extractor in
                if let hosted = extractor as? CoreAINuExtractFactExtractor { await hosted.unload() }
            },
            observedMemory: { extractor, now in
                if let hosted = extractor as? CoreAINuExtractFactExtractor {
                    return RuntimeMemorySample(residentBytes: nil,
                        workerBytes: await hosted.workerResidentBytes(), sampledAt: now)
                }
                return RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
            })
    }

    static func tinyDescriptor(assetURL: URL, tokenizerURL: URL, modelVersion: String,
                               coreAIPrecision: String? = nil) throws -> ModelPackageDescriptor {
        guard let precision = CoreAITinyPackage.precision(setting: coreAIPrecision, assetURL: assetURL) else {
            throw RuntimeFailure.unsupportedPackage
        }
        var assets = try files(in: assetURL, namePrefix: "model/")
        let tokenizer = try file(tokenizerURL, name: "tokenizer.json")
        assets.append(tokenizer)
        let receiptURL = ModelRuntimeKit.ModelPackageReceipt.url(beside: assetURL)?
            .deletingLastPathComponent().appendingPathComponent(NuExtractExportReceipt.fileName, isDirectory: false)
        let receipt: (bytes: Data, fields: NuExtractReceiptFields)?
        do { receipt = try receiptURL.flatMap(NuExtractReceiptFields.read(at:)) }
        catch FactExtractionError.invalidRequest { throw RuntimeFailure.unsupportedPackage }
        if let receiptURL, let receipt {
            assets.append(ModelAsset(name: NuExtractExportReceipt.fileName, path: receiptURL.path,
                sha256: sha256Hex(receipt.bytes), bytes: Int64(receipt.bytes.count)))
        }
        let installed = try assets.reduce(into: Int64(0)) { total, asset in
            let (sum, overflow) = total.addingReportingOverflow(asset.bytes)
            guard !overflow else { throw RuntimeFailure.unsupportedPackage }
            total = sum
        }
        let provisional = ModelPackageDescriptor(packageID: "", checkpointRevision: receipt?.fields.weightsID ?? modelVersion,
            assets: assets, tokenizerHash: tokenizer.sha256,
            architecture: CoreAITinyPackage.architecture,
            precision: precision,
            backendABI: CoreAITinyPackage.backendABI,
            adapterVersion: "tiny-fact-values-v7",
            supportedTaskKinds: ["structured-generation"], languages: ["en"],
            inputLimit: 64 * 1024, outputLimit: 1_024,
            installedBytes: installed, estimatedPeakBytes: CoreAITinyPackage.chargedPeakBytes(
                measuredPeakBytes: receipt?.fields.measuredPeakBytes, installed: installed))
        let descriptor = ModelPackageDescriptor(packageID: try provisional.derivedPackageID(),
            checkpointRevision: provisional.checkpointRevision, assets: provisional.assets,
            tokenizerHash: provisional.tokenizerHash, architecture: provisional.architecture,
            precision: provisional.precision, backendABI: provisional.backendABI,
            adapterVersion: provisional.adapterVersion, supportedTaskKinds: provisional.supportedTaskKinds,
            languages: provisional.languages, inputLimit: provisional.inputLimit,
            outputLimit: provisional.outputLimit, installedBytes: provisional.installedBytes,
            estimatedPeakBytes: provisional.estimatedPeakBytes)
        try descriptor.validateIdentity()
        try requireFitsBudget(descriptor)
        return descriptor
    }
}
#endif
