// DeclaredStateLivenessFactCoverageTests.swift
//
// Declared-state liveness sweep for spotlight-parse-defects-2, group G12: fact query
// coverage. `factQueryCoverage` counts a source as eligible when the source is a
// fact-extraction source and its state is in the query's `sourceStates`. The
// contract is A16 = {0,1,2,3,16}: cluster A counts as `.current`, superseded (16)
// counts as `.superseded`, and every other raw is skipped. Both ports use the public
// `isFactExtractionSource` predicate before classifying the coverage source.
//
// One estate holds 64 captured drawers, one per raw, written with `rowStore.update`
// (the seed G1 and G3 use). Each raw is queried with `.sourceIDs([id])`, so
// `eligibleSources` is 1 or 0 per raw and the sweep reads the same path production
// uses. `sourceStates` is widened to `[.current, .superseded]`: the default `[.current]`
// would hide the superseded raw before the state check runs.

import FactExtractionKit
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing

@testable import GeniusLocusKit

@Suite("G12 fact query coverage state liveness", .serialized)
struct DeclaredStateSweepFactCoverageTests {
    private let now = Date(timeIntervalSince1970: 1_800_000_000)

    /// Opens a GLK estate with the fact catalog prepared, the same way the P11
    /// consumer tests do.
    private func open() async throws -> (GeniusLocusKit, EstateHandle, InMemoryStorage) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "g12-fact-coverage-sweep")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        return (kit, handle, storage)
    }

    /// One captured source per raw 0..<64, each carrying the raw under test.
    /// Returns the drawer id for each raw.
    private func seed(_ kit: GeniusLocusKit, _ handle: EstateHandle,
                      _ storage: InMemoryStorage) async throws -> [Int: String] {
        var ids: [Int: String] = [:]
        for raw in 0..<64 {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: "Jacke works at Acme \(raw).", channel: .typed, room: "g12-fact-coverage",
                latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "g12-fixture",
                embeddingModelID: "g12-fixture-v1", sensitivity: .normal,
                lineageID: UUID(), eventTime: now), now: now.addingTimeInterval(TimeInterval(raw)))
            _ = try await storage.rowStore.update(
                table: "drawers",
                values: ["adjectiveBitmap": .bitmap(Int64(raw))],
                where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
            ids[raw] = drawer.id
        }
        return ids
    }

    /// The coverage query for one source. Both source states are admitted so that a
    /// superseded source is counted when the gate lets it through.
    private func query(for sourceID: String) -> FactQuery {
        FactQuery(catalogID: FactShapeCatalog.catalogID, predicateIDs: ["works_at"],
                  scope: .sourceIDs([sourceID]), sourceStates: [.current, .superseded], limit: 10)
    }

    /// Precondition: a live source is eligible. A failure here is a fixture problem,
    /// not a liveness result.
    @Test("G12 precondition: a live source is eligible")
    func liveSourceIsEligible() async throws {
        let (kit, handle, storage) = try await open()
        let ids = try await seed(kit, handle, storage)
        let coverage = try await kit.factQueryCoverage(query(for: try #require(ids[0])), in: handle)
        #expect(coverage.eligibleSources == 1, "raw 0 is a live fact source and must be eligible")
        try await kit.close(handle)
    }

    /// Fact query coverage counts exactly A16 across 0..<64.
    @Test("G12: fact query coverage counts exactly A16 across 0..<64")
    func coverageEligibleSetIsExactlyA16() async throws {
        let (kit, handle, storage) = try await open()
        let ids = try await seed(kit, handle, storage)
        var observed = Set<Int>()
        for raw in 0..<64 {
            let coverage = try await kit.factQueryCoverage(query(for: try #require(ids[raw])), in: handle)
            if coverage.eligibleSources == 1 { observed.insert(raw) }
        }
        #expect(observed == DeclaredStateSweepContract.factExtractionSource,
                "\(DeclaredStateSweepContract.diff(observed, DeclaredStateSweepContract.factExtractionSource))")
        try await kit.close(handle)
    }
}
