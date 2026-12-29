// HCDDiscriminatingTests+Fixtures.swift
//
// Storage and vector fixtures of HCDDiscriminatingTests (HCDDiscriminatingTests.swift).

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HCDDiscriminatingTests {
    func openStorage(at url: URL) async throws -> any Storage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return storage
    }

    func makeRNG(seed: UInt64 = 0xABCD_1234_EF56_7890) -> SplitMix64HC {
        SplitMix64HC(state: seed)
    }

    func randomVector(dim: Int, rng: inout SplitMix64HC) -> [Float] {
        var v = (0..<dim).map { _ in rng.nextFloat() }
        let norm = v.reduce(Float(0)) { $0 + $1 * $1 }.squareRoot()
        guard norm > 0 else { return v }
        for i in v.indices { v[i] /= norm }
        return v
    }
}
