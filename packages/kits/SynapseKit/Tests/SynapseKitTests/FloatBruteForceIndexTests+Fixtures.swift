// FloatBruteForceIndexTests+Fixtures.swift
//
// Key, payload and resident-array fixtures of FloatBruteForceIndexTests
// (FloatBruteForceIndexTests.swift).

import Foundation
import Testing
@testable import SynapseKit
import PersistenceKit

extension FloatBruteForceIndexTests {
    // MARK: - Helpers

    /// Build a VectorRecordKey for testing. Single-vector item (vectorIndex=0).
    func key(_ itemID: String, model: String = "test-model", version: String = "1") -> VectorRecordKey {
        VectorRecordKey(itemID: itemID, modelID: model, modelVersion: version)
    }

    /// Build a float32 VectorPayload from a [Float] literal.
    func payload(_ floats: [Float]) -> VectorPayload {
        VectorPayload(floats: floats)
    }

    /// Build a ResidentVectorArray from (VectorRecordKey, [Float]) pairs.
    /// Keys and vectors must all have the same dimension.
    func buildArray(vectors: [(VectorRecordKey, [Float])]) -> ResidentVectorArray {
        precondition(!vectors.isEmpty)
        let dim = vectors[0].1.count
        let stride = UInt32(dim * 4)
        var storage = [UInt8]()
        var keys = [VectorRecordKey]()
        for (k, floats) in vectors {
            var p = VectorPayload(floats: floats)
            storage.append(contentsOf: p.bytes)
            keys.append(k)
            _ = p   // silence unused warning
        }
        let partitions = buildTestPartitions(keys: keys)
        return ResidentVectorArray(
            kind: .float32,
            stride: stride,
            count: UInt32(vectors.count),
            storage: Data(storage),
            keys: keys,
            modelPartitions: partitions,
            tombstones: []
        )
    }

    private func buildTestPartitions(keys: [VectorRecordKey]) -> [ModelPartitionEntry] {
        guard !keys.isEmpty else { return [] }
        var result: [ModelPartitionEntry] = []
        var runStart = 0
        var runModel = keys[0].modelID
        for i in 1..<keys.count {
            if keys[i].modelID != runModel {
                result.append(ModelPartitionEntry(modelID: runModel, range: runStart..<i))
                runStart = i
                runModel = keys[i].modelID
            }
        }
        result.append(ModelPartitionEntry(modelID: runModel, range: runStart..<keys.count))
        return result
    }
}
