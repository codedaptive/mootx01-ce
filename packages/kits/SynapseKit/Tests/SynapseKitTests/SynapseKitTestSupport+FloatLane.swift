// SynapseKitTestSupport+FloatLane.swift
//
// Shared resident recovery: float lane and peak helpers.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

// MARK: - Float lane and peak helpers

let floatModelID = "floats"
let shadowNewItem = "shadow-new"
/// Three serving float rows, one per axis.
let servingFloatRows = [
    FloatRow(item: "f-0", vector: [1, 0, 0, 0]),
    FloatRow(item: "f-1", vector: [0, 1, 0, 0]),
    FloatRow(item: "f-2", vector: [0, 0, 1, 0]),
]
/// A shadow replacement of f-1 and a shadow-only row, staged in one transaction.
let shadowFloatRows = [
    FloatRow(item: "f-1", vector: [0.5, 0.5, 0, 0]),
    FloatRow(item: shadowNewItem, vector: [0, 0, 0, 1]),
]

struct FloatRow: Sendable {
    let item: String
    let vector: [Float]
}

func floatInputs(_ rows: [FloatRow]) -> [VectorPayloadInput] {
    rows.map { row in
        VectorPayloadInput(
            itemID: row.item, vectorIndex: 0, payload: VectorPayload(floats: row.vector),
            modelID: floatModelID, modelVersion: "1.0.0", filedAt: recoveryNow)
    }
}

/// The serving float lane of `floatModelID`, as the store reports it.
struct FloatLane: Equatable {
    let floatResident: Bool
    let graphResident: Bool
    let liveCount: UInt32?
    let builds: Int
}

func floatLane(_ store: VectorStore) async -> FloatLane {
    let floatResident = await store.floatIndexResident(for: floatModelID)
    let graphResident = await store.hnswIndexResident(for: floatModelID)
    let liveCount = await store.liveFloatCounts[floatModelID]
    let builds = await store.hnswBuildCount[floatModelID] ?? 0
    return FloatLane(floatResident: floatResident, graphResident: graphResident, liveCount: liveCount, builds: builds)
}

/// The key a committed row's notification carries: its `id`.
func committedKey(of row: [String: TypedValue]) -> UUID? {
    guard case .uuid(let key)? = row["id"] else { return nil }
    return key
}

/// Stored payload bytes of one binary seed's engram.
func payloadBytes(seed: Int) -> Int64 {
    Int64(VectorPayload(engram: engram(seed: seed)).bytes.count)
}
