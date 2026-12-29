import CryptoKit
import Foundation

public enum LoRAFixtureWriter {
    public static let checkpoint = String(repeating: "ab", count: 32)

    public struct Spec: Sendable {
        public var layers = 1
        public var projections = ["q_proj"]
        public var inputDimension = 3
        public var outputDimension = 2
        public var rank = 1
        public var alpha = 2
        public init() {}
    }

    public struct Tensor: Sendable {
        public let name: String
        public let layer: Int
        public let projection: String
        public let role: String
        public let shape: [Int]
    }

    public static func tensors(_ spec: Spec) -> [Tensor] {
        (0..<spec.layers).flatMap { layer in
            spec.projections.flatMap { projection in
                [Tensor(name: "layers.\(layer).\(projection).a", layer: layer, projection: projection, role: "A",
                        shape: [spec.rank, spec.inputDimension]),
                 Tensor(name: "layers.\(layer).\(projection).b", layer: layer, projection: projection, role: "B",
                        shape: [spec.outputDimension, spec.rank])]
            }
        }
    }

    public static func baseManifest(_ spec: Spec = Spec(), dtype: String = "float16", overrides: [String: String] = [:]) throws -> Data {
        let inputs = tensors(spec).map { tensor -> [String: Any] in
            ["name": tensor.name, "layer": tensor.layer, "projection": tensor.projection, "role": tensor.role,
             "shape": tensor.shape, "dtype": dtype]
        }
        return try json(["checkpoint_sha256": checkpoint, "adapter_inputs": inputs], overrides: overrides)
    }

    public static func adapterManifest(id: String, _ spec: Spec = Spec(), reversed: Bool = false,
                                       overrides: [String: String] = [:]) throws -> Data {
        let entries = tensors(spec).map { tensor -> [String: Any] in
            ["name": tensor.name, "shape": tensor.shape, "dtype": "float16"]
        }
        return try json([
            "form": "runtime-lora-v1", "adapter_id": id, "base_checkpoint_sha256": checkpoint, "rank": spec.rank, "alpha": spec.alpha,
            "projections": spec.projections, "templates": ["contact"],
            "tensors": reversed ? entries.reversed() : entries,
        ], overrides: overrides)
    }

    public static func tensorFile(_ spec: Spec = Spec(), elements: [String: [UInt16]] = [:],
                                  reversed: Bool = false) throws -> Data {
        let one: UInt16 = 0x3C00
        var header: [String: Any] = ["__metadata__": ["format": "pt"]]
        var body: [UInt8] = []
        for tensor in reversed ? tensors(spec).reversed() : tensors(spec) {
            let begin = body.count
            for bits in elements[tensor.name] ?? Array(repeating: one, count: tensor.shape.reduce(1, *)) {
                body.append(UInt8(bits & 0xFF))
                body.append(UInt8(bits >> 8))
            }
            let entry: [String: Any] = ["dtype": "F16", "shape": tensor.shape, "data_offsets": [begin, body.count]]
            header[tensor.name] = entry
        }
        return safetensors(header: try json(header), body: body)
    }

    public static func safetensors(header: Data, body: [UInt8]) -> Data {
        let length = UInt64(header.count)
        var data = Data((0..<8).map { UInt8(truncatingIfNeeded: length >> ($0 * 8)) })
        data.append(header)
        data.append(contentsOf: body)
        return data
    }

    public static func writeBase(_ spec: Spec = Spec(), overrides: [String: String] = [:], to directory: URL) throws {
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        try baseManifest(spec, overrides: overrides).write(to: directory.appendingPathComponent("base-manifest.json"))
    }

    public static func writeAdapter(id: String, _ spec: Spec = Spec(), elements: [String: [UInt16]] = [:],
                                    reversed: Bool = false, overrides: [String: String] = [:],
                                    tensorFile override: Data? = nil, to directory: URL) throws {
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        try adapterManifest(id: id, spec, reversed: reversed, overrides: overrides)
            .write(to: directory.appendingPathComponent("adapter-manifest.json"))
        try (override ?? tensorFile(spec, elements: elements, reversed: reversed))
            .write(to: directory.appendingPathComponent("adapter.safetensors"))
        try writeInstallRecord(files: ["adapter-manifest.json", "adapter.safetensors"], to: directory)
    }

    public static func writeInstallRecord(files: [String], to directory: URL) throws {
        let entries = try files.map { path -> [String: Any] in
            let data = try Data(contentsOf: directory.appendingPathComponent(path))
            let digest = SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
            return ["path": path, "sha256": digest, "bytes": data.count]
        }
        try json([
            "schema_version": 1, "id": "lora-fixture", "kind": "extractor", "runtime": "coreai",
            "archive_sha256": checkpoint, "weights_id": "lora-fixture@\(checkpoint)", "files": entries,
        ]).write(to: directory.appendingPathComponent("model-package.json"))
    }

    public static func temporaryDirectory() throws -> URL {
        let url = FileManager.default.temporaryDirectory.appendingPathComponent("lora-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        return url
    }

    private static func json(_ object: [String: Any], overrides: [String: String] = [:]) throws -> Data {
        var object = object
        for (key, value) in overrides {
            object[key] = try JSONSerialization.jsonObject(with: Data(value.utf8), options: .fragmentsAllowed)
        }
        return try JSONSerialization.data(withJSONObject: object, options: .sortedKeys)
    }
}
