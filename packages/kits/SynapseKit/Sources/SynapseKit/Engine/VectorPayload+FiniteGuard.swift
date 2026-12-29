import Foundation

extension VectorPayload {
    // MARK: - Finite-float write guard

    /// Refuse a payload that carries a NaN or infinite float (SYNAPSEKIT_SPEC
    /// B-13g). Every write path calls this before it touches a row.
    ///
    /// What is checked, by kind:
    /// - `.float32` and `.container`: every element. Each 4-byte little-endian
    ///   word is tested on its bit pattern: an IEEE-754 single is non-finite
    ///   exactly when its eight exponent bits (mask 0x7F80_0000) are all set,
    ///   which covers NaN and both infinities without decoding to `Float`.
    /// - `.int8`: the element bytes are integers and cannot be NaN; the
    ///   dequantisation `scale` is a float and is checked, because a
    ///   non-finite scale dequantises every element to a non-finite value.
    /// - `.binary`: nothing. Its 32 bytes are Hamming bits, not floats.
    ///
    /// A `scale` on any kind is checked when present.
    ///
    /// - Parameter context: names the write in the error (e.g. the item id).
    /// - Throws: `SynapseKitError.nonFiniteVector` naming the first offending
    ///   element or the scale.
    func requireFinite(_ context: @autoclosure () -> String) throws {
        if let scale, !scale.isFinite {
            throw SynapseKitError.nonFiniteVector("\(context()): scale is \(scale)")
        }
        guard kind == .float32 || kind == .container else { return }
        var idx = 0
        while idx + 3 < bytes.count {
            let bits = UInt32(bytes[idx])
                | (UInt32(bytes[idx + 1]) << 8)
                | (UInt32(bytes[idx + 2]) << 16)
                | (UInt32(bytes[idx + 3]) << 24)
            if bits & 0x7F80_0000 == 0x7F80_0000 {
                throw SynapseKitError.nonFiniteVector(
                    "\(context()): element \(idx / 4) is \(Float(bitPattern: bits))")
            }
            idx += 4
        }
    }

    /// Refuse a raw float vector handed to a write (container coefficients,
    /// an RI representation) when any element is NaN or infinite
    /// (SYNAPSEKIT_SPEC B-13g).
    ///
    /// - Throws: `SynapseKitError.nonFiniteVector` naming the first offending element.
    static func requireFinite(_ floats: [Float], _ context: @autoclosure () -> String) throws {
        if let index = floats.firstIndex(where: { !$0.isFinite }) {
            throw SynapseKitError.nonFiniteVector("\(context()): element \(index) is \(floats[index])")
        }
    }
}
