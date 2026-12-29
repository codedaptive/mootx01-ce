// ResidentAdmissionCapTests+Fixtures.swift
//
// The test vectors, ledgers, store factories and ledger corpus of ResidentAdmissionCapTests
// (ResidentAdmissionCapTests.swift).

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

// MARK: - Test vectors (shared across behaviours a, b, c)
//
// Three orthogonal float32 dim-2 vectors. Probe [1, 0] hits "near" exactly
// (cosine dist 0) and "far" orthogonally (cosine dist 10 000). This is the
// smallest fixture that produces unambiguous rank ordering.

let modelID      = "cap-test-model"

let modelVersion = "1"

let testVectors: [(String, [Float])] = [
    ("near", [1, 0]),   // exact match for probe [1, 0] → cosine dist 0
    ("far",  [0, 1]),   // orthogonal to probe         → cosine dist 10 000
]

let probe: [Float] = [1, 0]

extension ResidentAdmissionCapTests {
    // MARK: - Store factory

    /// A private ledger whose cap is `budget`. Physical memory `0` means a
    /// `.systemFraction` budget resolves to no cap; the tests use `.bytes` and
    /// `.unbounded`, which do not read it.
    func makeLedger(_ budget: ResidentIndexBudget) -> ResidentMemoryLedger {
        ResidentMemoryLedger(budget: budget, physicalMemoryBytes: 0)
    }

    /// Scratch SQLite-backed VectorStore charging `ledger`, with a
    /// caller-supplied hnswThreshold. Uses a UUID-named file in the test's
    /// scratch directory per call for isolation.
    func makeStore(
        ledger: ResidentMemoryLedger,
        hnswThreshold: UInt32 = 50_000
    ) async throws -> VectorStore {
        let url = scratchURL("admission-cap", "sqlite3")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)
        ))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return VectorStore(storage: storage, hnswThreshold: hnswThreshold,
                           residentMemoryLedger: ledger)
    }

    /// Scratch store charging a private ledger whose cap is `budget`.
    func makeStore(
        budget: ResidentIndexBudget,
        hnswThreshold: UInt32 = 50_000
    ) async throws -> VectorStore {
        try await makeStore(ledger: makeLedger(budget), hnswThreshold: hnswThreshold)
    }

    // MARK: - Behaviours (e)–(h): one ledger shared by several stores
    //
    // Three dim-2 float32 rows per store (stride 8, below the HNSW threshold):
    // each index projects 3 × (8 + 2 000) = 6 024 bytes, so a cap of 6 024 fits
    // exactly one index.

    /// Projection of one store's index over `ledgerCorpus`.
    static let oneIndexBytes = 3 * (2 * 4 + 2_000)

    static let ledgerCorpus: [(String, [Float])] = [
        ("p", [1, 0]),
        ("q", [0, 1]),
        ("r", [1, 1]),
    ]

    /// Scratch store over a `FullFetchFaultStorage`, charging `ledger`.
    func makeFaultStore(
        ledger: ResidentMemoryLedger
    ) async throws -> (VectorStore, FullFetchFaultStorage) {
        let url = scratchURL("admission-cap-fault", "sqlite3")
        let backing = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)
        ))
        let storage = FullFetchFaultStorage(backing: backing)
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, hnswThreshold: 50_000,
                                residentMemoryLedger: ledger)
        return (store, storage)
    }
}
