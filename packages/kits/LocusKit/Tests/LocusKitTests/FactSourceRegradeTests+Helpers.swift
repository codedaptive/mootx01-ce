import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    func row(_ storage: any Storage, _ table: String, _ id: String) async throws -> StorageRow {
        try #require(try await storage.rowStore.query(table: table,
            where: .eq(Column(table: table, name: "id"), .text(id)), orderBy: [], limit: 1, offset: nil).first)
    }

    func bits(_ row: StorageRow, _ column: String) -> Int64 {
        switch row[column] { case .bitmap(let v)?, .int(let v)?: return v; default: return 0 }
    }

    func events(_ estate: Estate, _ id: String) async throws -> [AuditEvent] {
        try await estate.store.auditEventsForRow(RowKeyDerivation.deterministicRowKey(from: id))
    }

    func regradeEvents(_ estate: Estate, _ id: String) async throws -> [AuditEvent] {
        try await events(estate, id).filter { $0.verb == FactSourceRegrade.verb }
    }

    /// Files an accepted (raw 3) fact of the fixture's source carrying the
    /// source's stored adjective bitmap, as filing copies it.
    func addAccepted(_ f: Fixture, _ id: String) async throws -> Int64 {
        let source = try await row(f.storage, "drawers", f.source.id)
        let adjective = (bits(source, "adjectiveBitmap") & ~63) | Int64(RowState.accepted.rawValue)
        try await f.estate.store.addKGFact(KGFact(id: id, subject: "s", predicate: "p", object: "o",
            sourceDrawerID: f.source.id, adjectiveBitmap: adjective, filedAt: filedAt))
        return adjective
    }

    func demotionEvents(_ estate: Estate, _ id: String) async throws -> [AuditEvent] {
        try await events(estate, id).filter { $0.verb == FactSourceRegrade.demotionVerb }
    }

    /// The anchor a fact's events record: its source's udc and QID.
    func sourceAnchor(_ source: StorageRow) -> SubstrateTypes.LatticeAnchor {
        .udcQid(FactSourceRegrade.string(source["udcCode"]), qid: FactSourceRegrade.string(source["wikidataQID"]))
    }

    /// The stored row of `id` in `storage`, as a sync record (no generated columns).
    func record(_ storage: any Storage, _ table: String, _ id: String) async throws -> [String: TypedValue] {
        var values = try await row(storage, table, id).values
        for key in values.keys where key.hasPrefix("g_") { values[key] = nil }
        return values
    }

    /// `adjective` with each named access field replaced: sensitivity bits
    /// 6-11, exportability 12-17, trust 18-23 (cookbook §2.3).
    func with(_ adjective: Int64, sensitivity: Int64? = nil, exportability: Int64? = nil,
              trust: Int64? = nil) -> Int64 {
        var out = adjective
        if let sensitivity { out = (out & ~(63 << 6)) | (sensitivity << 6) }
        if let exportability { out = (out & ~(63 << 12)) | (exportability << 12) }
        if let trust { out = (out & ~(63 << 18)) | (trust << 18) }
        return out
    }

    /// Files an active fact of the fixture's source carrying `adjective`, filed
    /// at `filedAt` (the fixture's filing time by default).
    func file(_ f: Fixture, _ id: String, adjective: Int64, operational: Int64 = 0,
              filedAt: Date? = nil) async throws {
        try await f.estate.store.addKGFact(KGFact(id: id, subject: "s", predicate: "p", object: id,
            sourceDrawerID: f.source.id, adjectiveBitmap: adjective, operationalBitmap: operational,
            filedAt: filedAt ?? self.filedAt))
    }

    /// The instant of the fixture source's last audit event. The store stamps
    /// its events at the estate clock, seeded after the fixture's filing time, so a fact
    /// filed after this is filed after the whole trail.
    func trailEnd(_ f: Fixture) async throws -> Date {
        let last = try #require(try await events(f.estate, f.source.id).map(\.hlc.physicalTime).max())
        return Date(timeIntervalSince1970: Double(last) / 1000)
    }

    /// Writes a drawer's adjective and one access-changing audit event at `at`,
    /// with no cascade to its facts (the state an uncascaded write leaves).
    func stageSourceChange(_ f: Fixture, _ drawerID: String, to adjective: Int64, at: Date) async throws {
        let held = try await row(f.storage, "drawers", drawerID)
        let (prior, operational, provenance) = (bits(held, "adjectiveBitmap"), bits(held, "operationalBitmap"),
                                                bits(held, "provenance"))
        _ = try await f.storage.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(adjective)],
            where: .eq(Column(table: "drawers", name: "id"), .text(drawerID)))
        try await plantEvent(f, drawerID, before: prior, after: adjective, operational: operational,
                             provenance: provenance, at: at)
    }

    /// Appends one drawer audit event as a peer's replication would deliver
    /// it: stored as sent, nothing checked.
    func plantEvent(_ f: Fixture, _ drawerID: String, before: Int64?, after: Int64, operational: Int64,
                    provenance: Int64, at: Date) async throws {
        let anchor = SubstrateTypes.LatticeAnchor(udcCode: 0)
        try await f.storage.auditLog.append(AuditEvent(estateUuid: UUID(),
            rowId: RowKeyDerivation.deterministicRowKey(from: drawerID),
            hlc: HLC(physicalTime: EpochMillis.from(at), logicalCount: 0, nodeID: 7),
            verb: before == nil ? "capture" : "mutate",
            beforeBitmaps: before.map { ($0, operational, provenance) }, afterBitmaps: (after, operational, provenance),
            beforeLatticeAnchor: before == nil ? nil : anchor, afterLatticeAnchor: anchor, actor: "test"))
    }

    /// Delivers the fixture source's stored drawer row with `adjective` through
    /// the inbound seam, as a peer's re-grade of the source arrives.
    func deliverSource(_ f: Fixture, adjective: Int64) async throws {
        var drawer = try await record(f.storage, "drawers", f.source.id)
        drawer["adjectiveBitmap"] = .bitmap(adjective)
        _ = try await SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock).rowStore.upsertSync(table: "drawers",
            values: drawer, conflictColumns: ["id"])
    }

    /// Re-grades the fixture's source to `adjective`, on this device through
    /// the correction verbs, or from a peer through the inbound seam.
    func regradeSource(_ f: Fixture, _ path: String, to adjective: Int64) async throws {
        let held = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        guard path == "local" else { return try await deliverSource(f, adjective: adjective) }
        if (held >> 6) & 63 != (adjective >> 6) & 63 {
            try await f.estate.mutate(rowID: f.source.id,
                kind: .correctSensitivity(try #require(AdjectiveSensitivity(rawValue: Int((adjective >> 6) & 63)))),
                now: filedAt)
        }
        if (held >> 12) & 63 != (adjective >> 12) & 63 {
            try await f.estate.mutate(rowID: f.source.id,
                kind: .correctExportability(try #require(AdjectiveExportability(rawValue: Int((adjective >> 12) & 63)))),
                now: filedAt)
        }
        if (held >> 18) & 63 != (adjective >> 18) & 63 {
            try await f.estate.mutate(rowID: f.source.id,
                kind: .correctTrust(try #require(Trust(rawValue: Int((adjective >> 18) & 63)))),
                now: filedAt)
        }
    }
}
