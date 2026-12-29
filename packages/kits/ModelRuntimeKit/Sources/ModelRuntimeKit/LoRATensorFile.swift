import Foundation

public struct LoRATensorFile: Sendable, Equatable {
    public static let fileName = "adapter.safetensors"
    static let maximumHeaderBytes = 16 << 20

    public let tensors: [String: LoRATensor]

    public init(data: Data, adapter: String) throws(LoRARefusal) {
        guard data.count >= 8 else { throw .malformedTensorFile(adapter: adapter, reason: "shorter than 8 bytes") }
        let declared = data.withUnsafeBytes { UInt64(littleEndian: $0.loadUnaligned(as: UInt64.self)) }
        guard let headerBytes = Int(exactly: declared), headerBytes <= Self.maximumHeaderBytes,
              headerBytes <= data.count - 8 else {
            throw .malformedTensorFile(adapter: adapter, reason: "header length \(declared) is out of bounds")
        }
        let header = Data(data.dropFirst(8).prefix(headerBytes))
        if let key = JSONDuplicateKey.first(in: header) {
            throw .malformedTensorFile(adapter: adapter, reason: "key \(key) appears twice")
        }
        guard let root = (try? JSONSerialization.jsonObject(with: header)) as? [String: Any] else {
            throw .malformedTensorFile(adapter: adapter, reason: "header is not a JSON object")
        }
        var tensors: [String: LoRATensor] = [:]
        for name in root.keys.sorted() where name != "__metadata__" {
            tensors[name] = try Self.tensor(name, entry: root[name], data: data, start: 8 + headerBytes, adapter: adapter)
        }
        self.tensors = tensors
    }

    private static func tensor(_ name: String, entry: Any?, data: Data, start: Int,
                               adapter: String) throws(LoRARefusal) -> LoRATensor {
        guard let entry = entry as? [String: Any], let dtype = entry["dtype"] as? String,
              let shape = LoRATensorSpec.nonNegativeIntegers(entry["shape"]),
              let offsets = LoRATensorSpec.nonNegativeIntegers(entry["data_offsets"]), offsets.count == 2 else {
            throw .malformedTensorFile(adapter: adapter, reason: "header entry \(name) is malformed")
        }
        guard offsets[0] <= offsets[1], offsets[1] <= data.count - start else {
            throw .malformedTensorFile(adapter: adapter, reason: "data_offsets of \(name) are out of bounds")
        }
        guard dtype == "F16" else { throw .unsupportedDType(adapter: adapter, tensor: name, dtype: dtype) }
        guard offsets[1] - offsets[0] == byteCount(shape) else {
            throw .tensorSizeMismatch(adapter: adapter, tensor: name)
        }
        let bits = data.withUnsafeBytes { raw in
            stride(from: start + offsets[0], to: start + offsets[1], by: 2).map {
                UInt16(littleEndian: raw.loadUnaligned(fromByteOffset: $0, as: UInt16.self))
            }
        }
        return LoRATensor(name: name, shape: shape, bits: bits)
    }

    private static func byteCount(_ shape: [Int]) -> Int? {
        guard let count = LoRAElementCount.of(shape), count <= Int.max / 2 else { return nil }
        return count * 2
    }
}
