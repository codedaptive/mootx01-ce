import ModelRuntimeKit

public func tinyDescriptor(_ assets: [ModelAsset], architecture: String = "nuextract-coreai-tiny",
                           backendABI: String = "coreai-nuextract-v3", precision: String = "q8",
                           taskKinds: Set<String> = ["structured-generation"]) -> ModelPackageDescriptor {
    ModelPackageDescriptor(packageID: "", checkpointRevision: "r1", assets: assets, tokenizerHash: "",
        architecture: architecture, precision: precision, backendABI: backendABI, adapterVersion: "test",
        supportedTaskKinds: taskKinds, languages: ["en"], inputLimit: 1_024, outputLimit: 64,
        installedBytes: 0, estimatedPeakBytes: 1)
}
