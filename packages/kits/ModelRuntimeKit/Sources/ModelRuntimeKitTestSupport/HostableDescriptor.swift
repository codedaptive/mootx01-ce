import ModelRuntimeKit

public enum HostableDescriptor {
    public static func make() throws -> ModelPackageDescriptor {
        func build(_ id: String) -> ModelPackageDescriptor {
            ModelPackageDescriptor(packageID: id, checkpointRevision: "r", assets: [], tokenizerHash: "",
                architecture: "a", precision: "p", backendABI: "b", adapterVersion: "v",
                supportedTaskKinds: ["classification"], languages: [], inputLimit: 1, outputLimit: 0,
                installedBytes: 0, estimatedPeakBytes: 1)
        }
        return build(try build("").derivedPackageID())
    }
}
