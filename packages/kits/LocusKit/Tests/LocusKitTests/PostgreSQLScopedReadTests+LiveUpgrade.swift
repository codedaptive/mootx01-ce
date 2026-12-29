// PostgreSQLScopedReadTests+LiveUpgrade.swift
// The live upgrade case of PostgreSQLScopedReadTests: its fixture, its run
// gate, the checks and their row readers. Past 150 lines: one behaviour whose
// private fixture and readers serve only this case, kept in one file.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitPostgreSQL
import SubstrateTypes
@testable import LocusKit

extension PostgreSQLScopedReadTests {

    // MARK: The upgrade marks a source-less whole floor (live upgrade case)

    /// One fixture fact: its state, the source it names (empty, or a drawer ID
    /// no drawer holds) and the access its stored whole floor holds.
    private struct UpgradeFact: Sendable {
        let id: String
        let state: RowState
        let sourceID: String
        let floor: Int64
    }

    /// Operational bits a mark must keep: review bit 15 (provisional) and the
    /// extraction axis at bits 11-12.
    private static let reviewBits: Int64 = KGFact.provisionalMask | (6 << 10)

    /// `adjective` with the access fields replaced: sensitivity bits 6-11,
    /// exportability bits 12-17, trust bits 18-23. Fields not named are kept.
    private func withAccess(_ adjective: Int64, sensitivity: Int64? = nil,
                            exportability: Int64? = nil, trust: Int64? = nil) -> Int64 {
        var out = adjective
        if let sensitivity { out = (out & ~(63 << 6)) | (sensitivity << 6) }
        if let exportability { out = (out & ~(63 << 12)) | (exportability << 12) }
        if let trust { out = (out & ~(63 << 18)) | (trust << 18) }
        return out
    }

    /// The operational bits of a whole floor holding `access`: bit 17 set (the
    /// recorded flag), bit 36 clear (not yet marked), and `access`'s adjective
    /// fields in bits 18-35 (shifted by `KGFact.accessFloorShift`). Bits outside
    /// the floor come from `other`. Filing strips bits 17-36
    /// (`DrawerStore.kgFactValues`), so the case writes this shape after filing.
    private func wholeFloor(_ access: Int64, keeping other: Int64 = 0) -> Int64 {
        (other & ~KGFact.accessFloorMask) | KGFact.accessFloorRecordedMask
            | ((access & FactSourceRegrade.accessMask) << KGFact.accessFloorShift)
    }

    /// The six facts the case files: each state the repair covers (active,
    /// pending, contested) with an empty source and with an absent one. Four
    /// hold the common whole floor (sensitivity 16, exportability 0, trust 0).
    /// One holds a private-only floor (exportability private, sensitivity and
    /// trust at their laxest), which a derivation from the fact's own access
    /// would widen. One holds undeclared raws (sensitivity 5, exportability 1,
    /// trust 63), which the repair must neither read nor clamp.
    private func upgradeFacts() -> [UpgradeFact] {
        let common = withAccess(0, sensitivity: 16, exportability: 0, trust: 0)
        let privateOnly = withAccess(FactSourceRegrade.laxestAccess, exportability: 0)
        let undeclared = withAccess(0, sensitivity: 5, exportability: 1, trust: 63)
        let absent = UUID().uuidString
        return [
            UpgradeFact(id: UUID().uuidString, state: .active, sourceID: "", floor: common),
            UpgradeFact(id: UUID().uuidString, state: .active, sourceID: absent, floor: common),
            UpgradeFact(id: UUID().uuidString, state: .pending, sourceID: "", floor: privateOnly),
            UpgradeFact(id: UUID().uuidString, state: .pending, sourceID: absent, floor: common),
            UpgradeFact(id: UUID().uuidString, state: .contested, sourceID: "", floor: undeclared),
            UpgradeFact(id: UUID().uuidString, state: .contested, sourceID: absent, floor: common),
        ]
    }

    /// Whether the live upgrade can run, must fail, or must record a skip.
    private enum RequiredSwitchDecision: Equatable, Sendable {
        case run(String)
        case fail
        case skip
    }

    /// A non-empty URL takes precedence; only the exact required-switch text "1" enables failure.
    private func requiredSwitchDecision(url: String?, required: String?) -> RequiredSwitchDecision {
        if let url, !url.isEmpty { return .run(url) }
        return required == "1" ? .fail : .skip
    }

    /// Checks URL precedence and exact required-switch matching without opening PostgreSQL.
    @Test func requiredSwitchDecisionVectors() {
        let url = "test-database"
        let offFlags: [String?] = [nil, "", "0", "true", "01", " 1", "1 ", "yes", "TRUE", "11"]
        var vectors: [(url: String?, required: String?, expected: RequiredSwitchDecision)] = []
        for flag in offFlags + ["1"] {
            vectors.append((url, flag, .run(url)))
        }
        for missingURL: String? in [nil, ""] {
            vectors.append((missingURL, "1", .fail))
            for flag in offFlags {
                vectors.append((missingURL, flag, .skip))
            }
        }
        for vector in vectors {
            #expect(requiredSwitchDecision(url: vector.url, required: vector.required) == vector.expected)
        }
    }

    /// Runs with a non-empty POSTGRES_TEST_URL; without one, fails only when
    /// POSTGRES_TEST_REQUIRED is exactly "1", otherwise records an unproven-live-upgrade skip.
    @Test func liveUpgradeMarksSourceLessWholeFloorsOnce() async throws {
        let environment = ProcessInfo.processInfo.environment
        let url: String
        switch requiredSwitchDecision(url: environment["POSTGRES_TEST_URL"],
                                      required: environment["POSTGRES_TEST_REQUIRED"]) {
        case .run(let connectionString):
            url = connectionString
        case .fail:
            url = try #require(Optional<String>.none,
                               "POSTGRES_TEST_URL is unset or empty while POSTGRES_TEST_REQUIRED is exactly 1")
        case .skip:
            try Test.cancel("Live upgrade was not proven: POSTGRES_TEST_URL is unset or empty and POSTGRES_TEST_REQUIRED is not 1")
        }
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: url, poolSize: 2)))
        let facts = upgradeFacts()
        do {
            try await upgradeMarkBody(storage, facts)
            try await deleteUpgradeFacts(storage, facts)
        } catch {
            // Delete only this case's facts on failure too, so an unmarked
            // fixture cannot introduce upgrade work into the next live run.
            do {
                try await deleteUpgradeFacts(storage, facts)
            } catch {
                Issue.record("the case could not delete its fact rows from the shared estate")
            }
            await storage.close()
            throw error
        }
        await storage.close()
    }

    /// The case's checks, in order. Each is a `#require`, so the proof line at
    /// the end prints only after every check has passed.
    private func upgradeMarkBody(_ storage: PostgreSQLStorage, _ facts: [UpgradeFact]) async throws {
        let filedAt = Date(timeIntervalSince1970: 1_790_000_000)
        let estate = try await Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "owner"),
            now: filedAt)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let caseIDs = Set(facts.map(\.id))

        // The upgrade scans shared rows too. Already-correct covered facts are
        // allowed, but unexpected upgrade work must fail counts or snapshots.
        let otherRowsBefore = try await storage.rowStore.query(table: "kg_facts", where: nil,
            orderBy: [OrderClause(column: Column(table: "kg_facts", name: "id"), direction: .ascending)],
            limit: nil, offset: nil)
            .filter { !caseIDs.contains(FactSourceRegrade.string($0["id"])) }
            .map(\.values)

        // Each fact is filed through the estate, then its adjective, provenance
        // and operational bitmaps are written. Adjective bit 40, provenance bit 41
        // and operational bit 45 are unrelated flags: the mark must keep them.
        for fact in facts {
            let adjective = withAccess(Int64(fact.state.rawValue), sensitivity: 16, exportability: 0, trust: 2)
            try await estate.store.addKGFact(KGFact(id: fact.id, subject: "s", predicate: "p", object: fact.id,
                sourceDrawerID: fact.sourceID, adjectiveBitmap: adjective, filedAt: filedAt))
            _ = try await storage.rowStore.update(table: "kg_facts", values: [
                "adjectiveBitmap": .bitmap(adjective | (1 << 40)),
                "provenanceBitmap": .bitmap(1 << 41),
                "operationalBitmap": .bitmap(wholeFloor(fact.floor, keeping: Self.reviewBits | (1 << 45))),
            ], where: .eq(Column(table: "kg_facts", name: "id"), .text(fact.id)))
        }

        // The stored floor as the upgrade will find it: a whole floor with bit 36
        // clear, reading as planned.
        var before: [String: StorageRow] = [:]
        for fact in facts {
            let snapshot = try await row(storage, fact.id)
            let operational = bits(snapshot, "operationalBitmap")
            try #require((operational & KGFact.accessFloorRecordedMask) != 0
                && (operational & KGFact.accessFloorPerFieldMask) == 0,
                "\(fact.id): the fixture holds a whole floor with bit 36 clear")
            try #require(KGFact.accessFloor(operational: operational) == fact.floor,
                "\(fact.id): the stored floor reads as planned")
            before[fact.id] = snapshot
        }

        // The first run: exactly six marks, counted in `regraded` alone.
        let auditBefore = try await storage.auditLog.count()
        let first = try await LaxFactRegrade.backfill(storage: storage, now: now)
        try #require(first == LaxFactRegrade.Counts(regraded: 6),
            "the first run marks the six facts and counts nothing else")
        let otherRowsAfter = try await storage.rowStore.query(table: "kg_facts", where: nil,
            orderBy: [OrderClause(column: Column(table: "kg_facts", name: "id"), direction: .ascending)],
            limit: nil, offset: nil)
            .filter { !caseIDs.contains(FactSourceRegrade.string($0["id"])) }
            .map(\.values)
        try #require(otherRowsAfter == otherRowsBefore, "the first run leaves all nonfixture facts unchanged")
        let auditAfter = try await storage.auditLog.count()
        try #require(auditAfter == auditBefore + facts.count,
            "the run's only audit growth is one event per marked fact")

        let identity = try await FactSourceRegrade.estateIdentity(rows: storage.rowStore)
        let noSource = SubstrateTypes.LatticeAnchor.udcQid("", qid: "")
        var after: [String: StorageRow] = [:]
        for fact in facts {
            let prior = try #require(before[fact.id])
            let stored = try await row(storage, fact.id)
            after[fact.id] = stored
            let adjective = bits(prior, "adjectiveBitmap")
            let operational = bits(prior, "operationalBitmap")
            let provenance = bits(prior, "provenanceBitmap")
            let marked = operational | KGFact.accessFloorPerFieldMask
            var expected = prior.values
            expected["operationalBitmap"] = TypedValue.bitmap(marked)
            try #require(stored.values == expected,
                "\(fact.id): the mark changes only bit 36 of the operational bitmap")

            let trail = try await events(estate, fact.id)
            try #require(trail.count == 1, "\(fact.id): one audit event, the mark's")
            let event = trail[0]
            try #require(event.verb == FactSourceRegrade.verb, "\(fact.id): the regradeFromSource verb")
            try #require(event.actor == LaxFactRegrade.actor, "\(fact.id): the upgrade's actor")
            try #require(event.rowId == RowKeyDerivation.deterministicRowKey(from: fact.id),
                "\(fact.id): the fact's row")
            try #require(event.estateUuid == identity.uuid, "\(fact.id): the estate's uuid")
            try #require(event.beforeBitmaps?.adjective == adjective
                && event.beforeBitmaps?.operational == operational
                && event.beforeBitmaps?.provenance == provenance,
                "\(fact.id): the before triple is the row as stored")
            try #require(event.afterBitmaps.adjective == adjective
                && event.afterBitmaps.operational == marked
                && event.afterBitmaps.provenance == provenance,
                "\(fact.id): the after triple differs from the before triple in bit 36 only")
            try #require(event.beforeLatticeAnchor == noSource && event.afterLatticeAnchor == noSource,
                "\(fact.id): no source, so the empty anchor on both sides")
            try #require(event.reason
                == "stored whole access floor marked per field without a source (sourceDrawerID: \(fact.sourceID))",
                "\(fact.id): the reason, as written")
        }

        // The second run: nothing counted, nothing written, no audit growth.
        let second = try await LaxFactRegrade.backfill(storage: storage, now: now)
        try #require(second == LaxFactRegrade.Counts(), "a second run counts nothing")
        for fact in facts {
            let again = try await row(storage, fact.id)
            let snapshot = try #require(after[fact.id])
            try #require(again.values == snapshot.values,
                "\(fact.id): the second run leaves the row as the mark left it")
        }
        let otherRowsSecond = try await storage.rowStore.query(table: "kg_facts", where: nil,
            orderBy: [OrderClause(column: Column(table: "kg_facts", name: "id"), direction: .ascending)],
            limit: nil, offset: nil)
            .filter { !caseIDs.contains(FactSourceRegrade.string($0["id"])) }
            .map(\.values)
        try #require(otherRowsSecond == otherRowsBefore, "the second run leaves all nonfixture facts unchanged")
        let auditSecond = try await storage.auditLog.count()
        try #require(auditSecond == auditAfter, "a second run adds no audit event")

        print("liveUpgradeMarksSourceLessWholeFloorsOnce: \(facts.count) persisted rows marked, \(facts.count) regradeFromSource events, second run 0 writes")
    }

    /// The fact row with `id` in the estate's `kg_facts`, read in full.
    private func row(_ storage: PostgreSQLStorage, _ id: String) async throws -> StorageRow {
        try #require(try await storage.rowStore.query(table: "kg_facts",
            where: .eq(Column(table: "kg_facts", name: "id"), .text(id)), orderBy: [], limit: 1, offset: nil).first)
    }

    /// The Int64 a bitmap or integer column holds. Any other stored type is a
    /// test failure, since this case reads only bitmap columns.
    private func bits(_ row: StorageRow, _ column: String) -> Int64 {
        switch row[column] {
        case .bitmap(let v)?, .int(let v)?: return v
        default:
            Issue.record("\(column) is not a bitmap or integer column")
            return 0
        }
    }

    /// The audit events of the fact `id`, in HLC order.
    private func events(_ estate: Estate, _ id: String) async throws -> [AuditEvent] {
        try await estate.store.auditEventsForRow(RowKeyDerivation.deterministicRowKey(from: id))
    }

    /// Deletes the case's fact rows by ID. No other kg_facts row is deleted, and
    /// the audit log is left as it is.
    private func deleteUpgradeFacts(_ storage: PostgreSQLStorage, _ facts: [UpgradeFact]) async throws {
        _ = try await storage.rowStore.delete(table: "kg_facts",
            where: .in(Column(table: "kg_facts", name: "id"), facts.map { TypedValue.text($0.id) }))
    }
}
