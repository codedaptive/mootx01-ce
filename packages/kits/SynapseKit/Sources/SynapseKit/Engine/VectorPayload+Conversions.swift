import EngramLib
import Foundation

extension VectorPayload {
    // MARK: - Convenience: binary (Engram)

    /// Construct a binary payload from an Engram.
    ///
    /// The wire bytes of the Engram are stored directly — no copy of
    /// meaning, no transformation. This is the zero-loss round-trip
    /// that preserves every existing binary conformance vector.
    public init(engram: Engram) {
        // Engram wire form: 32 bytes, 4×UInt64 little-endian. This is
        // also the canonical §0.1 layout described in the retrieval
        // algorithms reference (bit i = word w[i/64], position i%64, LSB=0).
        self.kind = .binary
        self.dim = 256
        self.bytes = engram.wireBytes
        self.scale = nil
    }

    // MARK: - Convenience: float32

    /// Construct a float32 payload from a host-endian [Float] slice.
    ///
    /// Serializes to IEEE-754 little-endian on the wire so the `.vec`
    /// sidecar is byte-identical across Apple and Linux hosts. This is
    /// a deliberate serialization choice, not an endian assumption.
    public init(floats: [Float]) {
        self.kind = .float32
        self.dim = UInt32(floats.count)
        // Serialize each Float as 4 bytes, little-endian IEEE-754.
        var raw = [UInt8]()
        raw.reserveCapacity(floats.count * 4)
        for f in floats {
            let bits = f.bitPattern          // UInt32 IEEE-754 representation
            raw.append(UInt8(bits & 0xFF))
            raw.append(UInt8((bits >> 8) & 0xFF))
            raw.append(UInt8((bits >> 16) & 0xFF))
            raw.append(UInt8((bits >> 24) & 0xFF))
        }
        self.bytes = raw
        self.scale = nil
    }

    // MARK: - Accessors

    /// Re-constitute the Engram from a binary payload.
    ///
    /// Throws `SynapseKitError.invalidPayload` if the payload kind is not
    /// binary, or an `Engram` decode error if the byte count is not
    /// exactly 32. In production these conditions indicate a storage bug.
    public func asEngram() throws -> Engram {
        guard kind == .binary else {
            throw SynapseKitError.invalidPayload(
                "asEngram() called on kind=\(kind); expected .binary")
        }
        return try Engram(wireBytes: bytes)
    }

    /// Re-constitute the [Float] slice from a float32 payload.
    ///
    /// Deserializes from IEEE-754 little-endian bytes. Inverse of
    /// `init(floats:)`. Throws if the payload is not float32 or if
    /// the byte count is not a multiple of 4.
    public func asFloats() throws -> [Float] {
        guard kind == .float32 else {
            throw SynapseKitError.invalidPayload(
                "asFloats() called on kind=\(kind); expected .float32")
        }
        guard bytes.count % 4 == 0 else {
            throw SynapseKitError.invalidPayload(
                "float32 payload byte count \(bytes.count) is not a multiple of 4")
        }
        var floats = [Float]()
        floats.reserveCapacity(bytes.count / 4)
        var idx = 0
        while idx + 3 < bytes.count {
            let bits = UInt32(bytes[idx])
                | (UInt32(bytes[idx + 1]) << 8)
                | (UInt32(bytes[idx + 2]) << 16)
                | (UInt32(bytes[idx + 3]) << 24)
            floats.append(Float(bitPattern: bits))
            idx += 4
        }
        return floats
    }
}
