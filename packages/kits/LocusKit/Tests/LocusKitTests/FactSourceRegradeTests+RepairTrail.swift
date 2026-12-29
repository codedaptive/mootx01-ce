import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    @Test("a stray planted audit event never clears a floor: the trail does not replay to the row, so the repair reads the source today, notes it, and the secret floor holds through a cascade")
    func laxFactRepairRefusesAPlantedEvent() async throws {
        let f = try await fixture()
        let filed = try await trailEnd(f).addingTimeInterval(2)
        let source = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        #expect((source >> 6) & 63 == 0, "a normal source")
        try await file(f, Self.secretID, adjective: with(source & ~63, sensitivity: 48), filedAt: filed)
        // A peer's replication delivers a capture claiming the source was
        // secret a second before the filing.
        let held = try await row(f.storage, "drawers", f.source.id)
        try await plantEvent(f, f.source.id, before: nil, after: with(source, sensitivity: 48),
                             operational: bits(held, "operationalBitmap"), provenance: bits(held, "provenance"),
                             at: filed.addingTimeInterval(-1))
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        #expect(try await LaxFactRegrade.backfill(storage: f.storage, now: now) == LaxFactRegrade.Counts(regraded: 1, fellBack: 1),
                "the trail does not replay to the row, so the floor is read against the source today")
        let fact = try await row(f.storage, "kg_facts", Self.secretID)
        #expect(KGFact.accessFloor(operational: bits(fact, "operationalBitmap")) == with(0, sensitivity: 48, exportability: 0, trust: 0),
                "the secret floor holds")
        #expect((try await regradeEvents(f.estate, Self.secretID).last?.reason ?? "").hasSuffix(FactSourceRegrade.floorReadTodayNote))
        try await deliverSource(f, adjective: with(source, trust: 4))
        #expect((bits(try await row(f.storage, "kg_facts", Self.secretID), "adjectiveBitmap") >> 6) & 63 == 48,
                "still secret after a cascade")
    }

    @Test("a read under a grant on the source never breaks its trail reading: the observability event is skipped, an owner's event under the same actor name is read")
    func laxFactRepairSkipsObservabilityEvents() async throws {
        let f = try await fixture()
        let filed = try await trailEnd(f).addingTimeInterval(1)
        let source = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        #expect(!FactSourceRegrade.isPublic(source), "a private source")
        let open = "00000000-0000-4000-8000-00000000f011"
        try await file(f, open, adjective: source & ~63, filedAt: filed)
        // GeniusLocusKit records a sensitivity read under a grant on the
        // drawer's own row key with placeholder bitmaps (before and after 0).
        let anchor = SubstrateTypes.LatticeAnchor(udcCode: 0)
        try await f.storage.auditLog.append(AuditEvent(estateUuid: UUID(),
            rowId: RowKeyDerivation.deterministicRowKey(from: f.source.id),
            hlc: HLC(physicalTime: EpochMillis.from(filed) + 500, logicalCount: 0, nodeID: 0),
            verb: "sensitivityReadUnderGrant", beforeBitmaps: (0, 0, 0), afterBitmaps: (0, 0, 0),
            beforeLatticeAnchor: nil, afterLatticeAnchor: anchor, actor: "sensitivity-audit"))
        // The relaxation, written by an owner whose name is one of the
        // observability actors: a real `mutate` event, which is read.
        let publicSource = with(source, exportability: 32)
        let held = try await row(f.storage, "drawers", f.source.id)
        _ = try await f.storage.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(publicSource)],
            where: .eq(Column(table: "drawers", name: "id"), .text(f.source.id)))
        try await f.storage.auditLog.append(AuditEvent(estateUuid: UUID(),
            rowId: RowKeyDerivation.deterministicRowKey(from: f.source.id),
            hlc: HLC(physicalTime: EpochMillis.from(filed) + 1_000, logicalCount: 0, nodeID: 7), verb: "mutate",
            beforeBitmaps: (source, bits(held, "operationalBitmap"), bits(held, "provenance")),
            afterBitmaps: (publicSource, bits(held, "operationalBitmap"), bits(held, "provenance")),
            beforeLatticeAnchor: anchor, afterLatticeAnchor: anchor, actor: "grant-audit"))
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        #expect(try await LaxFactRegrade.backfill(storage: f.storage, now: now) == LaxFactRegrade.Counts(regraded: Self.regraded.count + 1, fellBack: 0,
                    trailCleared: Self.regraded.count + 1, trailClearedFields: Self.regraded.count + 1),
                "the observability event is skipped, so the trail still gives the access at filing and clears each private fact's exportability")
        #expect(KGFact.accessFloor(operational: bits(try await row(f.storage, "kg_facts", open), "operationalBitmap"))
                == FactSourceRegrade.laxestAccess, "filed at its private source's access, the source made public since: no field floored")
    }

    @Test("a first event after the filing that is not a capture is never read: the repair reads the source today, notes it, and the secret floor holds")
    func laxFactRepairNeverReadsAnUncheckedTrailStart() async throws {
        let f = try await fixture()
        // A drawer with no capture event: its row has no audit event.
        let bare = "00000000-0000-4000-8000-00000000d0a1"
        var drawer = try await record(f.storage, "drawers", f.source.id)
        drawer["id"] = .text(bare)
        _ = try await f.storage.rowStore.insert(table: "drawers", values: drawer)
        let source = bits(try await row(f.storage, "drawers", bare), "adjectiveBitmap")
        #expect((source >> 6) & 63 == 0, "a normal source")
        let filed = try await trailEnd(f).addingTimeInterval(1)
        try await f.estate.store.addKGFact(KGFact(id: Self.secretID, subject: "s", predicate: "p", object: "o",
            sourceDrawerID: bare, adjectiveBitmap: with(source & ~63, sensitivity: 48), filedAt: filed))
        // One event after the filing claims the drawer was secret before it and
        // normal after, ending at the row: a planted claim, or a real
        // relaxation the trail cannot check the start of. Either way it is not
        // read.
        let held = try await row(f.storage, "drawers", bare)
        try await plantEvent(f, bare, before: with(source, sensitivity: 48), after: source,
                             operational: bits(held, "operationalBitmap"), provenance: bits(held, "provenance"),
                             at: filed.addingTimeInterval(1))
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        #expect(try await LaxFactRegrade.backfill(storage: f.storage, now: now) == LaxFactRegrade.Counts(regraded: 1, fellBack: 1))
        #expect(KGFact.accessFloor(operational: bits(try await row(f.storage, "kg_facts", Self.secretID), "operationalBitmap"))
                == with(0, sensitivity: 48, exportability: 0, trust: 0), "read against the source today: the secret floor holds")
        #expect((try await regradeEvents(f.estate, Self.secretID).last?.reason ?? "").hasSuffix(FactSourceRegrade.floorReadTodayNote))
        // The note is stored in audit reasons, as these exact bytes.
        #expect(FactSourceRegrade.floorReadTodayNote
                == "; floor read against the source today: the source's audit trail does not give its access at filing")
    }

    @Test("a consistent forged pair that clears a secret floor is noted, naming its fields, and counted once")
    func laxFactRepairNotesAForgedPairClear() async throws {
        let f = try await fixture()
        let filed = try await trailEnd(f).addingTimeInterval(2)
        let source = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        #expect((source >> 6) & 63 == 0, "a normal source")
        try await file(f, Self.secretID, adjective: with(source & ~63, sensitivity: 48), filedAt: filed)
        // A replicated pair that chains with the real trail and ends at the
        // row: the source secret from a second before the filing to half a
        // second after.
        let held = try await row(f.storage, "drawers", f.source.id)
        let secret = with(source, sensitivity: 48)
        try await plantEvent(f, f.source.id, before: source, after: secret,
                             operational: bits(held, "operationalBitmap"), provenance: bits(held, "provenance"),
                             at: filed.addingTimeInterval(-1))
        try await plantEvent(f, f.source.id, before: secret, after: source,
                             operational: bits(held, "operationalBitmap"), provenance: bits(held, "provenance"),
                             at: filed.addingTimeInterval(0.5))
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        #expect(try await LaxFactRegrade.backfill(storage: f.storage, now: now)
                == LaxFactRegrade.Counts(regraded: 1, trailCleared: 1, trailClearedFields: 2),
                "the forged reading clears the secret floor, and the repair counts it with the private exportability I-22 adds to it")
        let event = try #require(try await regradeEvents(f.estate, Self.secretID).last)
        // Read today the floor is secret, and so private (I-22); read at
        // filing it holds neither.
        #expect((event.reason ?? "").hasSuffix(FactSourceRegrade.trailClearedNotePrefix + "sensitivity, exportability"),
                "the note names both fields")
        // The event carries the value a later floor-every-field repair restores.
        #expect(((event.beforeBitmaps?.adjective ?? 0) >> 6) & 63 == 48, "the before-adjective holds the secret sensitivity")
        #expect(try await LaxFactRegrade.backfill(storage: f.storage, now: now) == LaxFactRegrade.Counts(), "a second run is a no-op")
    }
}
