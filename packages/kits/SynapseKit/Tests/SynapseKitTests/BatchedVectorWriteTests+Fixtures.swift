// BatchedVectorWriteTests+Fixtures.swift
//
// The engram, key and scratch sidecar helpers of BatchedVectorWriteTests
// (BatchedVectorWriteTests.swift).

import Testing
import EngramLib
import PersistenceKit
import Foundation
@testable import SynapseKit

extension BatchedVectorWriteTests {
    func engram(_ seed: UInt64) -> Engram {
        Engram(blocks: seed, seed &* 3, seed &* 5, seed &* 7)
    }

    func key(_ i: Int) -> VectorRecordKey {
        VectorRecordKey(itemID: "item-\(i)", vectorIndex: 0, modelID: "m", modelVersion: "1")
    }

    func scratchSidecar() -> URL {
        scratchURL("batched", "vec")
    }
}
