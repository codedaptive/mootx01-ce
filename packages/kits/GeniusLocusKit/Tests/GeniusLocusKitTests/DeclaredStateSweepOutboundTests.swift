// DeclaredStateSweepOutboundTests.swift
//
// G13 declared-state sweep of the derivation sync outbound gate. The contract sets
// are in DeclaredStateSweepContract (DeclaredStateLivenessSweepTests.swift).

import Foundation
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing

// MARK: - G13: derivation sync outbound gate

/// G13 drives `DerivationSyncStorage.permitsOutbound`, the public outbound gate,
/// over a plain in-memory estate. The source row is re-read for every call, and
/// its `adjectiveBitmap` carries the raw under test at tier 0.
@Suite("G13 derivation sync outbound state")
struct DeclaredStateSweepOutboundTests {
    private func storage() async throws -> InMemoryStorage {
        let s = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        try await s.open(schema: .init(kitID: "G13StateSweep", version: 1, tables: [
            .init(name: "drawers", columns: [.text("id"), .text("content"), .int("adjectiveBitmap")], primaryKey: ["id"]),
            .init(name: "kg_facts", columns: [.text("id"), .text("sourceDrawerID")], primaryKey: ["id"]),
        ]))
        return s
    }

    @Test("G13: drawer outbound permits exactly the declared states")
    func drawerOutboundPermitsDeclaredSet() async throws {
        let s = try await storage()
        let gate = DerivationSyncStorage(wrapping: s, sourceAccess: { _, _ in true })
        var observed = Set<Int>()
        for raw in 0..<64 {
            let id = "drawer-\(raw)"
            _ = try await s.rowStore.insert(table: "drawers", values: [
                "id": .text(id), "content": .text("sweep body"), "adjectiveBitmap": .int(Int64(raw)),
            ])
            if try await gate.permitsOutbound(table: "drawers", values: ["id": .text(id)]) {
                observed.insert(raw)
            }
        }
        #expect(observed == DeclaredStateSweepContract.declared,
                "\(DeclaredStateSweepContract.diff(observed, DeclaredStateSweepContract.declared))")
    }

    @Test("G13: kg_facts outbound, sourced from a drawer, permits exactly the declared states")
    func g13OutboundFactPermitFollowsSourceDeclaredStatesD() async throws {
        let s = try await storage()
        let gate = DerivationSyncStorage(wrapping: s, sourceAccess: { _, _ in true })
        var observed = Set<Int>()
        for raw in 0..<64 {
            let source = "source-\(raw)", fact = "fact-\(raw)"
            _ = try await s.rowStore.insert(table: "drawers", values: [
                "id": .text(source), "content": .text("sweep body"), "adjectiveBitmap": .int(Int64(raw)),
            ])
            _ = try await s.rowStore.insert(table: "kg_facts", values: [
                "id": .text(fact), "sourceDrawerID": .text(source),
            ])
            if try await gate.permitsOutbound(table: "kg_facts",
                                              values: ["id": .text(fact), "sourceDrawerID": .text(source)]) {
                observed.insert(raw)
            }
        }
        #expect(observed == DeclaredStateSweepContract.declared,
                "\(DeclaredStateSweepContract.diff(observed, DeclaredStateSweepContract.declared))")
    }
}
