// DrawerIDLookupSharedFixtures.swift
// Over 150 lines: the one support file holding the helpers the DrawerIDLookupSharedTests parts use.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

let lookupEpoch = Date(timeIntervalSince1970: 1_700_000_000)
/// The stable vector: the lowercase spelling Rust writes, its uppercase twin
/// (Swift), caller-supplied mixed-case text, and a second UUID.
let vectorLower = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d"
let vectorUpper = "0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D"
let vectorMixed = "0a1B2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d"
let secondLower = "1b2c3d4e-5f6a-4b7c-8d9e-0f1a2b3c4d5e"
let secondUpper = "1B2C3D4E-5F6A-4B7C-8D9E-0F1A2B3C4D5E"
let backends = ["InMemory", "SQLite"]

/// A store over a fresh backend, with a room node that every fixture drawer is filed under.
struct LookupHarness {
    let store: DrawerStore
    let base: any Storage
    let room: String
}

/// The drawer-write paths the spelling must reach on the stored row.
enum LookupDrawerWrite: CaseIterable {
    case spanIndexed, factsExtracted, sscFacts, anomalous, subject, dataset

    /// Runs the write against `id` and returns the store's changed-row count.
    func run(_ store: DrawerStore, _ id: String) async throws -> Int {
        switch self {
        case .spanIndexed:
            return try await store.setSpanIndexed(drawerId: id, now: lookupEpoch)
        case .factsExtracted:
            return try await store.setFactsExtracted(drawerId: id, now: lookupEpoch)
        case .sscFacts:
            return try await store.setSSCFacts("facts", for: id, now: lookupEpoch)
        case .anomalous:
            return try await store.setAnomalousFlag(drawerId: id, anomalous: true, now: lookupEpoch)
        case .subject:
            return try await store.setSubjectRepresentation(
                drawerId: id, subject: "subject", pipelineVersion: "v1", at: lookupEpoch)
        case .dataset:
            return try await store.updateDatasetContent(drawerId: id, content: "edited", now: lookupEpoch)
        }
    }
}

/// A fresh backend for `backend`: InMemory or a SQLite file in the test scratch directory.
func lookupBase(_ backend: String) -> any Storage {
    if backend == "InMemory" {
        return InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    }
    return TestStorage.sqlite(TestStorage.tempURL())
}

/// A DrawerStore over a fresh backend, with a wing and room under a root node.
func lookupHarness(_ backend: String) async throws -> LookupHarness {
    let base = lookupBase(backend)
    let store = try await DrawerStore(storage: base, now: lookupEpoch)
    let nodes = NodeStore(storage: base)
    let root = try await nodes.createRoot(displayName: "Estate", now: lookupEpoch)
    let wing = try await nodes.createNode(displayName: "Wing", parentId: root.id, now: lookupEpoch)
    let room = try await nodes.createNode(displayName: "Room", parentId: wing.id, now: lookupEpoch)
    return LookupHarness(store: store, base: base, room: room.id.uuidString)
}

/// The estate-backed variant, with the `Estate` itself for the estate-level entry points.
/// `Estate.create` writes the estate identity that the regrade pass reads.
func lookupEstateFixture(_ backend: String) async throws -> (estate: Estate, harness: LookupHarness) {
    let base = lookupBase(backend)
    let estate = try await Estate.create(
        storage: base, owner: OwnerCredentials(ownerIdentifier: "owner"), now: lookupEpoch)
    let nodes = NodeStore(storage: base)
    let root = try #require(try await nodes.rootNode())
    let wing = try await nodes.createNode(displayName: "Wing", parentId: root.id, now: lookupEpoch)
    let room = try await nodes.createNode(displayName: "Room", parentId: wing.id, now: lookupEpoch)
    let store = await estate.store
    return (estate, LookupHarness(store: store, base: base, room: room.id.uuidString))
}

/// A drawer under the harness room with id exactly `id`, filed at the epoch on its own lineage.
func lookupDrawer(
    _ h: LookupHarness, id: String, content: String = "note",
    tier: AdjectiveSensitivity = .normal, operational: Int64 = 0, tombstonedAt: Date? = nil,
    udcCode: String = "", wikidataQID: String? = nil
) -> Drawer {
    Drawer(id: id, content: content, parentNodeId: h.room, addedBy: "test",
           filedAt: lookupEpoch, embeddingModelID: "test-model", tombstonedAt: tombstonedAt,
           adjectiveBitmap: Int64(tier.rawValue) << 6, operationalBitmap: operational,
           udcCode: udcCode, wikidataQID: wikidataQID)
}

/// Files `lookupDrawer`'s drawer, stored under exactly `id`. Capture writes the
/// id text as given, so a lowercase `id` is the Rust-written spelling.
func plantLookupDrawer(
    _ h: LookupHarness, id: String, content: String = "note",
    tier: AdjectiveSensitivity = .normal, operational: Int64 = 0, tombstonedAt: Date? = nil,
    udcCode: String = "", wikidataQID: String? = nil
) async throws {
    try await h.store.addDrawer(
        lookupDrawer(h, id: id, content: content, tier: tier, operational: operational,
                     tombstonedAt: tombstonedAt, udcCode: udcCode, wikidataQID: wikidataQID),
        now: lookupEpoch)
}

/// Stored row values from `table` matching `spellings` in `column`, ordered
/// ascending by the backend's column order; ties have unspecified relative order.
func lookupRows(
    _ base: any Storage, _ table: String, _ column: String, _ spellings: [String]
) async throws -> [[String: TypedValue]] {
    try await base.rowStore.query(
        table: table,
        where: .in(Column(table: table, name: column), spellings.map { TypedValue.text($0) }),
        orderBy: [OrderClause(column: Column(table: table, name: column), direction: .ascending)],
        limit: nil, offset: nil
    ).map(\.values)
}

/// The integer value of a bitmap or int column; zero when absent.
func lookupBits(_ value: TypedValue?) -> Int64 {
    switch value {
    case .bitmap(let bits)?, .int(let bits)?:
        return bits
    default:
        return 0
    }
}

/// Rewrites one column of the row whose `idColumn` is exactly `id`: how a
/// fixture plants the spelling a writer other than Swift's would have stored.
func setLookupColumn(
    _ base: any Storage, _ table: String, idColumn: String, id: String, _ column: String, _ value: TypedValue
) async throws {
    _ = try await base.rowStore.update(
        table: table, values: [column: value],
        where: .eq(Column(table: table, name: idColumn), .text(id)))
}

/// An active tunnel with the given endpoints, filed `seconds` after the epoch.
func lookupTunnel(
    _ id: String, source: String?, target: String?, kind: TunnelKind = .references,
    at seconds: TimeInterval = 10, orderKey: Double? = nil, label: String = "edge"
) -> Tunnel {
    Tunnel(id: id, sourceWing: "src", sourceRoom: "room-a", sourceDrawerId: source,
           targetWing: "tgt", targetRoom: "room-b", targetDrawerId: target, label: label, kind: kind,
           addedBy: "tunnel-author", filedAt: lookupEpoch.addingTimeInterval(seconds), orderKey: orderKey)
}

/// Rewrites the drawer whose id is `id` to a native UUID value, the InMemory shape of a UUID bind.
func setNativeDrawerID(_ base: any Storage, id: String) async throws {
    try await setLookupColumn(base, "drawers", idColumn: "id", id: id, "id", .uuid(nativeUUID(id)))
}

/// The native UUID value of `text`.
func nativeUUID(_ text: String) throws -> UUID {
    try #require(UUID(uuidString: text))
}
