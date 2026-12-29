import ModelRuntimeKit

extension ModelPackageDescriptor {
    public func identified() throws -> ModelPackageDescriptor {
        ModelPackageDescriptor(packageID: try derivedPackageID(), checkpointRevision: checkpointRevision, assets: assets,
            tokenizerHash: tokenizerHash, architecture: architecture, precision: precision, backendABI: backendABI,
            adapterVersion: adapterVersion, supportedTaskKinds: supportedTaskKinds, languages: languages,
            inputLimit: inputLimit, outputLimit: outputLimit, installedBytes: installedBytes,
            estimatedPeakBytes: estimatedPeakBytes)
    }
}
