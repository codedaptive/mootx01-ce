import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension BulkIngestTests {
    /// Deterministic binary engram for index i. Spreads bits across all four
    /// blocks so distances are non-trivial and the corpus is well separated.
    func engram(_ i: Int) -> Engram {
        let u = UInt64(bitPattern: Int64(i)) &* 0x9E37_79B9_7F4A_7C15
        return Engram(blocks: u,
                      u ^ 0xFFFF_0000_FFFF_0000,
                      (u << 1) | 1,
                      ~u)
    }

    func binaryInput(_ i: Int, model: String = "minilm", now: Date) -> VectorPayloadInput {
        VectorPayloadInput(
            itemID: "chunk-\(i)",
            vectorIndex: 0,
            payload: VectorPayload(engram: engram(i)),
            modelID: model,
            modelVersion: "1.0.0",
            filedAt: now
        )
    }

    func sidecarURL() -> URL {
        scratchURL("synapsekit-bulk", "vec")
    }

    func sqliteURL() -> URL {
        scratchURL("synapsekit-bulk", "sqlite3")
    }

    /// True only when `error` is `SynapseKitError.nonFiniteVector`.
    func isNonFiniteVectorError(_ error: any Error) -> Bool {
        if case .nonFiniteVector = error as? SynapseKitError { return true }
        return false
    }

    /// The "versioned" item at vectorIndex 0 under "test-model". Two calls with
    /// different modelVersion and blocks share one logical position.
    func versionedRevision(modelVersion: String, blocks: UInt64, now: Date) -> VectorPayloadInput {
        VectorPayloadInput(
            itemID: "versioned", vectorIndex: 0,
            payload: VectorPayload(engram: Engram(blocks: blocks, 0, 0, 0)),
            modelID: "test-model", modelVersion: modelVersion, filedAt: now)
    }

    /// `count` distinct filler items under "filler-model". They never match a
    /// "test-model" query, so they only change batch and delta sizes.
    func revisionFillers(count: Int, now: Date) -> [VectorPayloadInput] {
        (0..<count).map { i in
            VectorPayloadInput(
                itemID: "filler-\(i)", vectorIndex: 0,
                payload: VectorPayload(engram: Engram(blocks: UInt64(i) + 1, 0, 0, 0)),
                modelID: "filler-model", modelVersion: "1", filedAt: now)
        }
    }

    /// The live slots at ("versioned", 0, "test-model") in slot order. A slot is
    /// live when it is not tombstoned, whether or not its physical slot is still
    /// in the array.
    func liveVersionedKeys(_ snap: ResidentVectorArray) -> [VectorRecordKey] {
        (0..<Int(snap.count))
            .filter { !snap.isTombstoned($0) }
            .map { snap.keys[$0] }
            .filter { $0.itemID == "versioned" && $0.modelID == "test-model" }
    }
}
