import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite(.scratchDirectory)
struct InboundSyncClockProviderTests {
    @Test(arguments: ["erase", "regrade", "filteredRegrade"])
    func fixedProviderInstantIsTheStamp(_ path: String) async throws {
        let now = Date(timeIntervalSince1970: 4_102_444_800)
        if path == "erase" {
            let helpers = InboundErasedDrawerGuardTests()
            let f = try await helpers.fixture(inMemory: true)
            try await f.store.addDrawer(helpers.drawer(), now: TestInstant.now)
            let row = try #require(try await helpers.storedRows(f).first)
            let seam = InboundSyncStorage(wrapping: f.raw, now: { now })
            _ = try await seam.rowStore.upsertSync(table: "drawers", values: helpers.eraseMarker(row),
                                                   conflictColumns: ["id"])
            let ledger = try #require(try await helpers.ledgerRows(f).first)
            guard case .hlc(let stamp)? = ledger["erased_hlc"] else {
                Issue.record("missing erased_hlc")
                return
            }
            #expect(stamp.physicalTime == 4_102_444_800_000)
            return
        }
        let helpers = FactSourceRegradeTests()
        let f = try await helpers.fixture()
        var row = try await helpers.record(f.storage, "drawers", f.source.id)
        row["adjectiveBitmap"] = .bitmap(helpers.with(helpers.bits(StorageRow(values: row), "adjectiveBitmap"),
                                                     sensitivity: Int64(AdjectiveSensitivity.elevated.rawValue)))
        var clock: ProviderCounter?
        if path == "filteredRegrade" {
            let seam = SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: { now })
            _ = try await seam.rowStore.upsertSync(table: "drawers", values: row, conflictColumns: ["id"])
        } else {
            let counter = ProviderCounter()
            clock = counter
            let seam = InboundSyncStorage(wrapping: f.storage, now: { counter.now() })
            _ = try await seam.rowStore.upsertSync(table: "drawers", values: row, conflictColumns: ["id"])
        }
        for id in FactSourceRegradeTests.regraded {
            let events = try await helpers.regradeEvents(f.estate, id)
            try #require(events.count == 1)
            #expect(events[0].hlc.physicalTime == 4_102_444_800_000)
        }
        if let clock {
            #expect(clock.count == 1)
        }
    }

    @Test(arguments: ["deleteDrawers", "forwardWrite", "forwardDelete"])
    func providerReadOncePerApply(_ path: String) async throws {
        let clock = ProviderCounter()
        if path == "deleteDrawers" {
            let helpers = InboundErasedDrawerGuardTests()
            let f = try await helpers.fixture(inMemory: true)
            let ids = ["A1A1A1A1-A1A1-4A1A-8A1A-A1A1A1A1A1A1", "B2B2B2B2-B2B2-4B2B-8B2B-B2B2B2B2B2B2"]
            for id in ids {
                try await f.store.addDrawer(helpers.drawer(id), now: TestInstant.now)
            }
            let predicate = StoragePredicate.in(Column(table: "drawers", name: "id"), ids.map { .text($0) })
            _ = try await f.raw.rowStore.update(table: "drawers",
                values: ["tombstonedAt": .timestamp(Date(timeIntervalSince1970: 1_700_000_400))], where: predicate)
            let seam = InboundSyncStorage(wrapping: f.raw, now: { clock.now() })
            #expect(try await seam.rowStore.deleteSync(table: "drawers", where: predicate) == 2)
            let ledger = try await f.raw.rowStore.query(table: "erasure_ledger", where: nil,
                                                        orderBy: [], limit: nil, offset: nil)
            #expect(ledger.count == 2)
            for entry in ledger {
                guard case .hlc(let stamp)? = entry["erased_hlc"] else {
                    Issue.record("missing erased_hlc")
                    continue
                }
                #expect(stamp.physicalTime == 4_102_444_800_000)
            }
            #expect(clock.count == 1)
            return
        }
        let helpers = FactSourceRegradeTests()
        let f = try await helpers.fixture()
        let seam = InboundSyncStorage(wrapping: f.storage, now: { clock.now() })
        if path == "forwardWrite" {
            var row = try await helpers.record(f.storage, "kg_facts", FactSourceRegradeTests.active)
            row["object"] = .text("peer-update")
            _ = try await seam.rowStore.upsertSync(table: "kg_facts", values: row, conflictColumns: ["id"])
            #expect(try await helpers.row(f.storage, "kg_facts", FactSourceRegradeTests.active)["object"] == .text("peer-update"))
            #expect(clock.count == 0)
        } else {
            let predicate = StoragePredicate.eq(Column(table: "kg_facts", name: "id"), .text(FactSourceRegradeTests.active))
            #expect(try await seam.rowStore.deleteSync(table: "kg_facts", where: predicate) == 1)
            #expect(clock.count == 0)
        }
    }
}
