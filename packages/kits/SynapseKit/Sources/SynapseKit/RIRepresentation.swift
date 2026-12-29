import Foundation
import SubstrateKernel

/// Explicit, opt-in RI storage profiles. A different dimension is a separately
/// trained space; an existing payload is never reinterpreted as another profile.
public enum RIRepresentation: String, CaseIterable, Codable, Sendable {
    case fp32_2048 = "fp32/2048"
    case int8_2048 = "int8/2048"
    case int8_512 = "int8/512"

    public var dimensions: Int { self == .int8_512 ? 512 : 2048 }
    public var modelID: String {
        switch self {
        case .fp32_2048: return "random-indexing-v1"
        case .int8_2048: return "random-indexing-int8-2048-v1"
        case .int8_512: return "random-indexing-int8-512-v1"
        }
    }
    public var modelVersion: String { "1.1.0" }
    public var kind: VectorKind { self == .fp32_2048 ? .float32 : .int8 }

    /// Resolves only reserved model identities; unrelated embedding providers
    /// retain their existing numeric payload policy.
    public static func resolve(modelID: String) -> RIRepresentation? {
        allCases.first { $0.modelID == modelID }
    }

    /// Encode a vector in this profile after validating its shape and numbers.
    public func encode(_ vector: [Float]) throws -> VectorPayload {
        try validateVector(vector)
        if kind == .float32 { return VectorPayload(floats: vector) }
        // Validate the scale before entering the integer conversion kernel.
        // A positive subnormal maximum can otherwise underflow to scale zero.
        let maximum = vector.reduce(Float(0)) { max($0, abs($1)) }
        guard maximum == 0 || maximum / 127 > 0 else {
            throw SynapseKitError.invalidPayload("RI int8 scale underflow")
        }
        let quantized = Int8Vec.quantize(vector)
        let payload = VectorPayload(kind: .int8, dim: UInt32(dimensions),
                                    bytes: quantized.q.map { UInt8(bitPattern: $0) },
                                    scale: quantized.scale)
        try validate(payload)
        return payload
    }

    /// Reject mismatched kinds, dimensions, byte lengths, and invalid scales.
    public func validate(_ payload: VectorPayload) throws {
        guard payload.kind == kind, payload.dim == UInt32(dimensions),
              payload.bytes.count == dimensions * (kind == .float32 ? 4 : 1) else {
            throw SynapseKitError.invalidPayload("Payload does not match RI profile \(rawValue)")
        }
        if kind == .float32 {
            guard payload.scale == nil else {
                throw SynapseKitError.invalidPayload("FP32 RI payload must not carry a scale")
            }
            try validateVector(payload.asFloats())
        } else {
            guard let scale = payload.scale, scale.isFinite, scale > 0 else {
                throw SynapseKitError.invalidPayload("Int8 RI payload requires a finite positive scale")
            }
            // The symmetric kernel uses [-127,127]; -128 is not a
            // member of that persisted codebook. Reject overflow on decode too.
            guard payload.bytes.allSatisfy({ byte in
                let coefficient = Int8(bitPattern: byte)
                return coefficient != .min && (Float(coefficient) * scale).isFinite
            }) else {
                throw SynapseKitError.invalidPayload("Int8 RI coefficients are outside the numeric contract")
            }
        }
    }

    /// Decode only payloads that explicitly match this representation.
    public func decode(_ payload: VectorPayload) throws -> [Float] {
        try validate(payload)
        if kind == .float32 { return try payload.asFloats() }
        return Int8Vec.dequantize(payload.bytes.map { Int8(bitPattern: $0) }, scale: payload.scale!)
    }

    /// Query and producer vectors must be finite and exactly this space's size.
    func validateVector(_ vector: [Float]) throws {
        guard vector.count == dimensions, vector.allSatisfy(\.isFinite) else {
            throw SynapseKitError.invalidPayload("Vector does not match RI profile \(rawValue)")
        }
    }

    /// Dense writers opt into quantization only for the two reserved int8 IDs.
    /// All other provider IDs keep the FP32 write path.
    public static func storagePayload(floats: [Float], modelID: String) throws -> VectorPayload {
        guard let representation = resolve(modelID: modelID), representation != .fp32_2048 else {
            return VectorPayload(floats: floats)
        }
        return try representation.encode(floats)
    }
}
