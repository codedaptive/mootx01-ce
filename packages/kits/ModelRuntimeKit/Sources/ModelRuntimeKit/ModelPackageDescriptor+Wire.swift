extension ModelPackageDescriptor {
    struct Wire: Decodable {
        typealias CodingKeys = ModelPackageDescriptor.CodingKeys

        let packageID: String
        let checkpointRevision: String
        let assets: [ModelAsset]
        let tokenizerHash: String
        let architecture: String
        let precision: String
        let backendABI: String
        let adapterVersion: String
        let supportedTaskKinds: [String]
        let languages: [String]
        let inputLimit: Int
        let outputLimit: Int
        let installedBytes: Int64
        let estimatedPeakBytes: Int64

        init(from decoder: Decoder) throws {
            let container = try decoder.container(keyedBy: CodingKeys.self)
            packageID = try container.decode(String.self, forKey: .packageID)
            checkpointRevision = try container.decode(String.self, forKey: .checkpointRevision)
            assets = try container.decode([ModelAsset].self, forKey: .assets)
            tokenizerHash = try container.decode(String.self, forKey: .tokenizerHash)
            architecture = try container.decode(String.self, forKey: .architecture)
            precision = try container.decode(String.self, forKey: .precision)
            backendABI = try container.decode(String.self, forKey: .backendABI)
            adapterVersion = try container.decode(String.self, forKey: .adapterVersion)
            supportedTaskKinds = try container.decode([String].self, forKey: .supportedTaskKinds)
            languages = try container.decode([String].self, forKey: .languages)
            inputLimit = try Self.limit(from: container, forKey: .inputLimit)
            outputLimit = try Self.limit(from: container, forKey: .outputLimit)
            installedBytes = try DescriptorWholeNumber.decode(from: container, forKey: .installedBytes)
            estimatedPeakBytes = try DescriptorWholeNumber.decode(from: container, forKey: .estimatedPeakBytes)
        }

        private static func limit(
            from container: KeyedDecodingContainer<CodingKeys>, forKey key: CodingKeys
        ) throws -> Int {
            guard let value = Int(exactly: try DescriptorWholeNumber.decode(from: container, forKey: key)) else {
                throw DecodingError.dataCorruptedError(
                    forKey: key, in: container, debugDescription: "\(key.stringValue) is beyond Int")
            }
            return value
        }

        func requireNonNegativeLimits(_ decoder: Decoder) throws {
            let container = try decoder.container(keyedBy: CodingKeys.self)
            guard inputLimit >= 0 else {
                throw DecodingError.dataCorruptedError(
                    forKey: .inputLimit, in: container, debugDescription: "inputLimit is negative")
            }
            guard outputLimit >= 0 else {
                throw DecodingError.dataCorruptedError(
                    forKey: .outputLimit, in: container, debugDescription: "outputLimit is negative")
            }
        }

        var descriptor: ModelPackageDescriptor {
            ModelPackageDescriptor(
                packageID: packageID, checkpointRevision: checkpointRevision, assets: assets,
                tokenizerHash: tokenizerHash, architecture: architecture, precision: precision,
                backendABI: backendABI, adapterVersion: adapterVersion,
                supportedTaskKinds: Set(supportedTaskKinds), languages: Set(languages),
                inputLimit: inputLimit, outputLimit: outputLimit,
                installedBytes: installedBytes, estimatedPeakBytes: estimatedPeakBytes
            )
        }
    }
}
