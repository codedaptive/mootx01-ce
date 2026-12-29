// ResidentModelLayoutTests+Fixtures.swift
//
// The key, array, engram and decode helpers of ResidentModelLayoutTests
// (ResidentModelLayoutTests.swift).

import Testing
import EngramLib
import Foundation
@testable import SynapseKit

extension ResidentModelLayoutTests {
    // MARK: - Helpers

    func keyOf(_ item: String, _ model: String) -> VectorRecordKey {
        VectorRecordKey(itemID: item, vectorIndex: 0, modelID: model, modelVersion: "1")
    }

    /// A key list in slot order: (item, model) pairs.
    func keysOf(_ slots: [(String, String)]) -> [VectorRecordKey] {
        slots.map { keyOf($0.0, $0.1) }
    }

    /// A binary array holding `keys` in slot order; slot i's 32 bytes are all `i`.
    func arrayOf(_ keys: [VectorRecordKey]) -> ResidentVectorArray {
        let count = keys.count
        var storage = Data()
        for i in 0..<count { storage.append(contentsOf: [UInt8](repeating: UInt8(truncatingIfNeeded: i), count: 32)) }
        return ResidentVectorArray(
            kind: .binary, stride: 32, count: UInt32(count),
            storage: storage,
            keys: keys,
            modelPartitions: ResidentVectorArray.buildPartitions(keys: keys),
            tombstones: [UInt64](repeating: 0, count: (count + 63) / 64))
    }

    func engramBytes(_ n: UInt64) -> [UInt8] {
        var out: [UInt8] = []
        for block in [n, 0, 0, 0] as [UInt64] {
            withUnsafeBytes(of: block.littleEndian) { out.append(contentsOf: $0) }
        }
        return out
    }

    /// True when `body` throws `SynapseKitError.decodingFailure`.
    func failsToDecode(_ body: () throws -> Void) -> Bool {
        do {
            try body()
            return false
        } catch SynapseKitError.decodingFailure {
            return true
        } catch {
            return false
        }
    }
}
