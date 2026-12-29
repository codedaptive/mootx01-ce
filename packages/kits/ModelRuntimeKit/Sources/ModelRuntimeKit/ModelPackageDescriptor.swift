import Foundation

public struct ModelPackageDescriptor: Codable, Sendable, Equatable {
    public let packageID: String
    public let checkpointRevision: String
    public let assets: [ModelAsset]
    public let tokenizerHash: String
    public let architecture: String
    public let precision: String
    public let backendABI: String
    public let adapterVersion: String
    public let supportedTaskKinds: Set<String>
    public let languages: Set<String>
    public let inputLimit: Int
    public let outputLimit: Int
    public let installedBytes: Int64
    public let estimatedPeakBytes: Int64

    enum CodingKeys: String, CodingKey {
        case packageID, checkpointRevision, assets, tokenizerHash, architecture, precision, backendABI, adapterVersion
        case supportedTaskKinds, languages, inputLimit, outputLimit, installedBytes, estimatedPeakBytes
    }

    public init(packageID: String, checkpointRevision: String, assets: [ModelAsset], tokenizerHash: String,
                architecture: String, precision: String, backendABI: String, adapterVersion: String,
                supportedTaskKinds: Set<String>, languages: Set<String>, inputLimit: Int, outputLimit: Int,
                installedBytes: Int64, estimatedPeakBytes: Int64) {
        self.packageID = packageID; self.checkpointRevision = checkpointRevision; self.assets = assets
        self.tokenizerHash = tokenizerHash; self.architecture = architecture; self.precision = precision
        self.backendABI = backendABI; self.adapterVersion = adapterVersion
        self.supportedTaskKinds = supportedTaskKinds; self.languages = languages
        self.inputLimit = inputLimit; self.outputLimit = outputLimit
        self.installedBytes = installedBytes; self.estimatedPeakBytes = estimatedPeakBytes
    }
}
