#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit

/// The finder members' fp16 graphs pad every output to a multiple of 32
/// values, because the Neural Engine allocates outputs in blocks of 32
/// (precision notes 1.3.0 section 1); the first `count` are the labels.
enum EngineOutput {
    static let alignment = 32

    static func paddedCount(_ count: Int) -> Int { (count + alignment - 1) / alignment * alignment }

    /// The first `count` values of an fp16 output of `paddedCount(count)`
    /// values, as Float.
    ///
    /// - Throws: `RuntimeFailure.inferenceFailed` when the output is not fp16
    ///   or not exactly `paddedCount(count)` values.
    static func leading(_ array: NDArray, count: Int) throws -> [Float] {
        guard array.scalarType == .float16, let values = array.view(as: Float16.self).contiguousElements,
              values.count == paddedCount(count) else { throw RuntimeFailure.inferenceFailed }
        // `values` is a borrowed span that cannot escape; copy the leading values by index.
        var leading: [Float] = []
        leading.reserveCapacity(count)
        for index in 0..<count { leading.append(Float(values[index])) }
        return leading
    }

    /// A 1/0 mask as the engine forms take it: Float16, 1 for each of the
    /// first `real` positions of `length`.
    static func mask(real: Int, length: Int) -> [Float16] {
        Array(repeating: Float16(1), count: real) + Array(repeating: Float16(0), count: length - real)
    }

    /// Token ids narrowed to Int16, the engine's id container for vocabularies
    /// up to 32,767 (Arctic's is 30,522).
    ///
    /// - Throws: `RuntimeFailure.inferenceFailed` for an id outside 0...32,767.
    static func int16IDs(_ ids: [Int32]) throws -> [Int16] {
        try ids.map { id in
            guard let narrow = Int16(exactly: id), narrow >= 0 else { throw RuntimeFailure.inferenceFailed }
            return narrow
        }
    }
}
#endif
