import Foundation

public struct LoRABaseManifest: Sendable, Equatable {
    public static let fileName = "base-manifest.json"

    public let checkpointSHA256: String
    public let adapterInputs: [LoRAInputSpec]

    public init(data: Data) throws(LoRARefusal) {
        if let key = JSONDuplicateKey.first(in: data) {
            throw .malformedBaseManifest(reason: "key \(key) appears twice")
        }
        guard let root = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any] else {
            throw .malformedBaseManifest(reason: "not a JSON object")
        }
        guard let sha = root["checkpoint_sha256"] as? String, InstalledModelPackage.isDigest(sha) else {
            throw .malformedBaseManifest(reason: "checkpoint_sha256 is not 64 lowercase hex characters")
        }
        guard let entries = root["adapter_inputs"] as? [Any], !entries.isEmpty else {
            throw .malformedBaseManifest(reason: "adapter_inputs is not a non-empty array")
        }
        var inputs: [LoRAInputSpec] = []
        var names = Set<String>()
        for (index, entry) in entries.enumerated() {
            guard let input = LoRAInputSpec(json: entry), let count = LoRAElementCount.of(input.shape),
                  count <= Int.max / 2 else {
                throw .malformedBaseManifest(reason: "adapter_inputs entry \(index) is malformed")
            }
            guard names.insert(input.name).inserted else {
                throw .malformedBaseManifest(reason: "adapter_inputs lists \(input.name) twice")
            }
            inputs.append(input)
        }
        self.checkpointSHA256 = sha
        self.adapterInputs = inputs
    }

    public var projections: [String] {
        var seen = Set<String>()
        return adapterInputs.map(\.projection).filter { seen.insert($0).inserted }
    }
}
