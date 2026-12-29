import CryptoKit
import Foundation

extension ModelPackageDescriptor {
    /// The package ID derived from the identity fields: the lowercase hex SHA-256 of
    /// their canonical JSON. Each asset contributes its name, sha256 and bytes, sorted
    /// by name. Asset paths and `packageID` itself are excluded, and task kinds and
    /// languages are sorted.
    ///
    /// - Throws: the error from JSON encoding or serialization if the canonical form
    ///   cannot be produced.
    public func derivedPackageID() throws -> String {
        struct Body: Encodable {
            struct AssetIdentity: Encodable {
                let name: String; let sha256: String; let bytes: Int64
            }
            let checkpointRevision: String; let assets: [AssetIdentity]; let tokenizerHash: String
            let architecture: String; let precision: String; let backendABI: String; let adapterVersion: String
            let supportedTaskKinds: [String]; let languages: [String]
            let inputLimit: Int; let outputLimit: Int; let installedBytes: Int64; let estimatedPeakBytes: Int64
        }
        let body = Body(checkpointRevision: checkpointRevision, assets: assets.sorted { $0.name.utf8.lexicographicallyPrecedes($1.name.utf8) }
            .map { Body.AssetIdentity(name: $0.name, sha256: $0.sha256, bytes: $0.bytes) },
            tokenizerHash: tokenizerHash, architecture: architecture, precision: precision,
            backendABI: backendABI, adapterVersion: adapterVersion,
            supportedTaskKinds: supportedTaskKinds.sorted { $0.utf8.lexicographicallyPrecedes($1.utf8) },
            languages: languages.sorted { $0.utf8.lexicographicallyPrecedes($1.utf8) },
            inputLimit: inputLimit, outputLimit: outputLimit, installedBytes: installedBytes,
            estimatedPeakBytes: estimatedPeakBytes)
        let encoded = try JSONEncoder().encode(body)
        let object = try JSONSerialization.jsonObject(with: encoded)
        let canonical = try JSONSerialization.data(withJSONObject: object, options: [.sortedKeys, .fragmentsAllowed])
        return SHA256.hash(data: canonical).map { String(format: "%02x", $0) }.joined()
    }
}
