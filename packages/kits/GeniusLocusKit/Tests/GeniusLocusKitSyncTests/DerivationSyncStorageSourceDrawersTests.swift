// DerivationSyncStorageSourceDrawersTests.swift
//
// `DerivationSyncStorage` finds an outbound row's source drawer under either
// UUID spelling (LOCUSKIT_SPEC § ID binding): a kg_facts row that names its
// source in one case is judged by the drawer stored in the other, every stored
// copy must permit the send, and text that is not a UUID matches as given.
// The same lookup decides whether a sync delete keeps a refused source's row.
// A source that passes the stored checks is still refused when the caller's
// source-access check denies it.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

@Suite("DerivationSyncStorage finds the source drawer under either UUID spelling")
struct DerivationSyncStorageSourceDrawersTests {
    /// One stored drawer: its id as stored and its adjective bitmap
    /// (state in bits 0-5, tier in bits 6-11).
    struct StoredDrawer: Sendable {
        let id: String
        let bitmap: Int64
    }

    /// One row of the spelling table: the drawers stored, the spelling the
    /// kg_facts row names, and the verdict the contract gives.
    struct SpellingCase: Sendable, CustomTestStringConvertible {
        let label: String
        let stored: [StoredDrawer]
        let named: String
        let permitted: Bool
        var testDescription: String { label }
    }

    static let upper = "5A1C3E2B-7D4F-4E60-9B8A-0C1D2E3F4A5B"
    static let lower = "5a1c3e2b-7d4f-4e60-9b8a-0c1d2e3f4a5b"
    /// Tier 0, state pending (raw 1): a nonterminal declared state.
    static let permittedBitmap: Int64 = 1
    /// Tier 0, state tombstoned (raw 33).
    static let tombstonedBitmap: Int64 = 33
    /// Tier 32, state pending: above every tier that may send.
    static let refusedTierBitmap: Int64 = (32 << 6) | 1

    static let spellingCases: [SpellingCase] = [
        .init(label: "stored lowercase, named uppercase",
              stored: [.init(id: lower, bitmap: permittedBitmap)], named: upper, permitted: true),
        .init(label: "stored uppercase, named lowercase",
              stored: [.init(id: upper, bitmap: permittedBitmap)], named: lower, permitted: true),
        .init(label: "both spellings stored, the lowercase copy tombstoned",
              stored: [.init(id: upper, bitmap: permittedBitmap), .init(id: lower, bitmap: tombstonedBitmap)],
              named: upper, permitted: false),
        .init(label: "non-UUID id stored as Source-A, named source-a",
              stored: [.init(id: "Source-A", bitmap: permittedBitmap)], named: "source-a", permitted: false),
    ]

    /// An in-memory base holding `drawers` and `kg_facts` with the stored
    /// drawers inserted, wrapped by `DerivationSyncStorage` with `sourceAccess`.
    private func wrapper(_ drawers: [StoredDrawer],
                         sourceAccess: @escaping DerivationSyncStorage.SourceAccess) async throws -> DerivationSyncStorage {
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await base.open(schema: SchemaDeclaration(kitID: "source-drawer-spellings", version: 1, tables: [
            .init(name: "drawers", columns: [.text("id"), .int("adjectiveBitmap")], primaryKey: ["id"]),
            .init(name: "kg_facts", columns: [.text("id"), .text("sourceDrawerID")], primaryKey: ["id"]),
        ]))
        for drawer in drawers {
            _ = try await base.rowStore.insert(table: "drawers",
                values: ["id": .text(drawer.id), "adjectiveBitmap": .int(drawer.bitmap)])
        }
        return DerivationSyncStorage(wrapping: base, sourceAccess: sourceAccess)
    }

    @Test("permitsOutbound finds the source under either spelling", arguments: spellingCases)
    func permitsOutboundFindsTheSourceUnderEitherSpelling(_ row: SpellingCase) async throws {
        let storage = try await wrapper(row.stored, sourceAccess: { _, _ in true })
        let fact: [String: TypedValue] = ["id": .text("6B2D4F3C-8E50-4F71-AC9B-1D2E3F4A5B6C"),
                                          "sourceDrawerID": .text(row.named)]
        #expect(try await storage.permitsOutbound(table: "kg_facts", values: fact) == row.permitted)
    }

    @Test("a sync delete keeps the row of a refused source named in the other spelling")
    func deleteSyncPreservesRowsOfARefusedSourceUnderEitherSpelling() async throws {
        let storage = try await wrapper([.init(id: Self.lower, bitmap: Self.refusedTierBitmap)],
                                    sourceAccess: { _, _ in true })
        let factID = "6B2D4F3C-8E50-4F71-AC9B-1D2E3F4A5B6C"
        _ = try await storage.rowStore.insert(table: "kg_facts",
            values: ["id": .text(factID), "sourceDrawerID": .text(Self.upper)])
        let match = StoragePredicate.eq(Column(table: "kg_facts", name: "id"), .text(factID))
        #expect(try await storage.rowStore.deleteSync(table: "kg_facts", where: match) == 0)
        #expect(try await storage.rowStore.count(table: "kg_facts", where: match) == 1)
    }

    @Test("permitsOutbound refuses a source the access check denies")
    func permitsOutboundRefusesASourceTheAccessCheckDenies() async throws {
        let storage = try await wrapper([.init(id: Self.lower, bitmap: Self.permittedBitmap)],
                                        sourceAccess: { _, _ in false })
        let fact: [String: TypedValue] = ["id": .text("6B2D4F3C-8E50-4F71-AC9B-1D2E3F4A5B6C"),
                                          "sourceDrawerID": .text(Self.lower)]
        #expect(try await storage.permitsOutbound(table: "kg_facts", values: fact) == false)
    }
}
