import Foundation

public struct LoRAAdapterManifest: Sendable, Equatable {
    public static let fileName = "adapter-manifest.json"
    public static let form = "runtime-lora-v1"

    public let adapterID: String
    public let baseCheckpointSHA256: String
    public let rank: Int
    public let alpha: Double
    public let projections: [String]
    public let tensors: [LoRATensorSpec]
    public let templates: [String]

    public init(data: Data, package: String) throws(LoRARefusal) {
        let (root, id) = try Self.header(data, package: package)
        guard let sha = root["base_checkpoint_sha256"] as? String, InstalledModelPackage.isDigest(sha) else {
            throw .malformedManifest(adapter: id, reason: "base_checkpoint_sha256 is not 64 lowercase hex characters")
        }
        guard let rank = JSONIntegerLiteral.int64(root["rank"]).flatMap({ UInt32(exactly: $0) }), rank > 0 else {
            throw .malformedManifest(adapter: id, reason: "rank is not a positive integer")
        }
        guard let alpha = JSONIntegerLiteral.int64(root["alpha"]), alpha > 0 else {
            throw .malformedManifest(adapter: id, reason: "alpha is not a positive integer")
        }
        guard let projections = root["projections"] as? [String] else {
            throw .malformedManifest(adapter: id, reason: "projections is not an array of strings")
        }
        self.tensors = try Self.tensors(root["tensors"], adapter: id)
        guard let templates = root["templates"] as? [String] else {
            throw .malformedManifest(adapter: id, reason: "templates is not an array of strings")
        }
        self.adapterID = id; self.baseCheckpointSHA256 = sha
        self.rank = Int(rank); self.alpha = Double(alpha)
        self.projections = projections; self.templates = templates
    }

    private static func header(_ data: Data, package: String) throws(LoRARefusal) -> ([String: Any], String) {
        guard let root = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any] else {
            throw .malformedManifest(adapter: package, reason: "not a JSON object")
        }
        if let key = JSONDuplicateKey.first(in: data) {
            throw .malformedManifest(adapter: package, reason: "key \(key) appears twice")
        }
        guard let id = root["adapter_id"] as? String, !id.isEmpty else { throw .missingAdapterID(package: package) }
        guard let form = root["form"] as? String else {
            throw .malformedManifest(adapter: id, reason: "form is missing")
        }
        guard form == Self.form else {
            throw .malformedManifest(adapter: id, reason: "form \(form) is not \(Self.form)")
        }
        return (root, id)
    }

    private static func tensors(_ json: Any?, adapter: String) throws(LoRARefusal) -> [LoRATensorSpec] {
        guard let entries = json as? [Any] else {
            throw .malformedManifest(adapter: adapter, reason: "tensors is not an array")
        }
        var tensors: [LoRATensorSpec] = []
        var names = Set<String>()
        for (index, entry) in entries.enumerated() {
            guard let tensor = LoRATensorSpec(json: entry) else {
                throw .malformedManifest(adapter: adapter, reason: "tensors entry \(index) is malformed")
            }
            guard names.insert(tensor.name).inserted else {
                throw .malformedManifest(adapter: adapter, reason: "tensors lists \(tensor.name) twice")
            }
            tensors.append(tensor)
        }
        return tensors
    }
}
