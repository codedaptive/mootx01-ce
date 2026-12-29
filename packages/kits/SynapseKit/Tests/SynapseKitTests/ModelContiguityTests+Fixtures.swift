// ModelContiguityTests+Fixtures.swift
//
// The engram, input, storage, slot and grouping helpers of ModelContiguityTests
// (ModelContiguityTests.swift).

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension ModelContiguityTests {
    /// Deterministic binary engram for vector number `i`.
    static func engram(_ i: Int) -> Engram {
        let u = UInt64(i) &* 0x9E37_79B9_7F4A_7C15
        return Engram(blocks: u, u ^ 0xFFFF_0000_FFFF_0000, (u << 1) | 1, ~u)
    }

    /// One vector per model for every item in `items`, in item order, so the
    /// models interleave exactly as the keys sort.
    static func interleavedInputs(_ items: Range<Int>) -> [VectorPayloadInput] {
        var batch: [VectorPayloadInput] = []
        for i in items {
            for (m, model) in models.enumerated() {
                batch.append(VectorPayloadInput(
                    itemID: String(format: "item-%05d", i),
                    vectorIndex: 0,
                    payload: VectorPayload(engram: engram(i * models.count + m)),
                    modelID: model,
                    modelVersion: "1",
                    filedAt: filedAt))
            }
        }
        return batch
    }

    func sqliteStorage() async throws -> any Storage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: scratchURL("contiguity", "sqlite3"), busyTimeout: 5.0)))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return storage
    }

    func memoryStorage() async throws -> any Storage {
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return storage
    }

    /// Slots of `model` in the resident array, live or not.
    func ownSlots(_ snap: ResidentVectorArray, _ model: String) -> Int {
        snap.keys.filter { $0.modelID == model }.count
    }

    /// True when every slot a scan scoped to `model` visits holds `model`.
    func scanVisitsOnly(_ snap: ResidentVectorArray, _ model: String) -> Bool {
        snap.modelRuns(for: model).allSatisfy { run in
            run.allSatisfy { snap.keys[$0].modelID == model }
        }
    }

    /// The slot layout a memory-only store holds after interleaved batches:
    /// one run per model, models in UTF-8 order, each model's records in the
    /// order they arrived. The Rust port lays the same records out the same
    /// way, so `modelScanSlotCount` and the slot order agree across ports.
    func expectGroupedByModel(_ snap: ResidentVectorArray, items: Int) {
        #expect(Int(snap.count) == items * Self.models.count)
        #expect((0..<Int(snap.count)).allSatisfy { !snap.isTombstoned($0) },
                "the array holds the live records only")
        #expect(snap.modelPartitions.count == Self.models.count,
                "\(snap.modelPartitions.count) runs for \(Self.models.count) models")
        #expect(!snap.isFragmented)
        for model in Self.models {
            #expect(snap.modelRuns(for: model).count == 1, "\(model) is one run")
            #expect(snap.modelScanSlotCount(for: model) == items)
            #expect(scanVisitsOnly(snap, model))
        }
        let expected = Self.models.sorted().flatMap { model in
            (0..<items).map { "\(model)/" + String(format: "item-%05d", $0) }
        }
        #expect(snap.keys.map { "\($0.modelID)/\($0.itemID)" } == expected)
    }
}
