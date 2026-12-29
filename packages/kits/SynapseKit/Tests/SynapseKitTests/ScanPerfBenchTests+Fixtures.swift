// ScanPerfBenchTests+Fixtures.swift
//
// Environment, timing and storage helpers of ScanPerfBenchTests (ScanPerfBenchTests.swift).

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension ScanPerfBenchTests {
    static let env = ProcessInfo.processInfo.environment

    static let filedAt = Date(timeIntervalSince1970: 1_700_000_000)

    static func envInt(_ name: String, _ fallback: Int) -> Int {
        env[name].flatMap { Int($0) } ?? fallback
    }

    static func modelIDs(_ models: Int) -> [String] {
        (0..<models).map { "bench-model-\($0)" }
    }

    /// Median and minimum of `samples`, in milliseconds.
    static func medianAndMin(_ samples: [Double]) -> (Double, Double) {
        let sorted = samples.sorted()
        return (sorted[sorted.count / 2], sorted[0])
    }

    static func sqliteStorage(
        _ name: String, hint: ResidencyHint
    ) async throws -> any Storage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: scratchURL(name, "sqlite3"), busyTimeout: 5.0),
            residencyHint: hint))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return storage
    }
}
