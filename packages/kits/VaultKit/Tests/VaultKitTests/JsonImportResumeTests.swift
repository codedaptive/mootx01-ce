import Foundation
import Testing
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

// Resumable JSON import: re-sending a seed whose earlier import stopped part
// way writes only what is missing; a record whose lineage is present with
// different content is refused before any write.
@Suite("JsonImportBridge resume")
struct JsonImportResumeTests {

    private func openEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "jsonimportbridge-resume-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(
            storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        let handle = try await kit.open(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        return (kit, handle)
    }

    /// One seed record's JSON. `content` and `room` vary per test; the event
    /// time is derived from the index so records are distinct.
    private func record(_ index: Int, content: String? = nil, room: String = "rm",
                        kind: String = "prose", subject: String? = nil) -> String {
        let subjectField = subject.map { ", \"subject\": \"\($0)\"" } ?? ""
        return """
            {"id": "r\(index)", "content": "\(content ?? "content of record \(index)")", \
            "event_time": "2026-02-\(String(format: "%02d", index + 1))T10:00:00Z", \
            "wing": "ResumeWing", "room": "\(room)", "kind": "\(kind)"\(subjectField)}
            """
    }

    /// A seed of records `0..<count` with a fact on every record and a
    /// tunnel from each record to the next. `changing` swaps in a different
    /// record JSON for one index (a seed that changed between the two calls).
    private func seedJSON(
        count: Int, name: String = "resume-seed", changing: [Int: String] = [:]
    ) -> String {
        let records = (0..<count).map { changing[$0] ?? record($0) }.joined(separator: ",")
        let facts = (0..<count).map {
            "{\"subject\": \"s\($0)\", \"predicate\": \"is\", \"object\": \"o\($0)\", \"record_id\": \"r\($0)\"}"
        }.joined(separator: ",")
        let tunnels = (0..<max(count - 1, 0)).map {
            "{\"from\": \"r\($0)\", \"to\": \"r\($0 + 1)\", \"kind\": \"references\"}"
        }.joined(separator: ",")
        return """
            {"format_version": 1, "name": "\(name)", "records": [\(records)], \
            "facts": [\(facts)], "tunnels": [\(tunnels)]}
            """
    }

    private func tempSeedFile(_ json: String) throws -> URL {
        let url = FileManager.default.temporaryDirectory
            .appendingPathComponent("jsonimport-resume-\(UUID().uuidString).json")
        try Data(json.utf8).write(to: url)
        return url
    }

    private func importSeed(
        _ json: String, kit: GeniusLocusKit, handle: EstateHandle
    ) async throws -> JsonImportReport {
        let url = try tempSeedFile(json)
        defer { try? FileManager.default.removeItem(at: url) }
        return try await JsonImportBridge(kit: kit).importSeed(
            at: url, into: handle, now: Date(timeIntervalSince1970: 1_790_000_000))
    }

    private func counts(
        _ kit: GeniusLocusKit, _ handle: EstateHandle
    ) async throws -> (drawers: Int, facts: Int, tunnels: Int) {
        let drawers = try await kit.countDrawerRows(in: handle)
        let facts = try await kit.recallKGFacts(handle).count
        // Only the tunnels this lane files: the wing read also returns edges
        // other lanes own.
        let tunnels = try await kit.recallTunnels(
            handle, wing: "ResumeWing", includingRestricted: true
        ).filter { $0.addedBy == JsonImportBridge.addedBy }.count
        return (drawers, facts, tunnels)
    }

    @Test("half a seed, then the whole seed: every record present once, nothing refused")
    func resumesAPartialImport() async throws {
        let (kit, handle) = try await openEstate()
        let half = try await importSeed(seedJSON(count: 4), kit: kit, handle: handle)
        #expect(half.drawersWritten == 4)
        #expect(half.drawersAlreadyPresent == 0)

        let whole = try await importSeed(seedJSON(count: 10), kit: kit, handle: handle)
        #expect(whole.drawersWritten == 6)
        #expect(whole.drawersAlreadyPresent == 4)
        // Facts: records 0..<4 already carry their fact; 6 new facts.
        #expect(whole.factsAlreadyPresent == 4)
        #expect(whole.factsWritten == 6)
        // Tunnels: r0->r1, r1->r2, r2->r3 exist; r3->r4 has a present source
        // and a new target so it is created; r4->r5 .. r8->r9 are new.
        #expect(whole.tunnelsAlreadyPresent == 3)
        #expect(whole.tunnelsCreated == 6)
        // The id map covers written and present records alike.
        #expect(whole.drawerIDByRecordID.count == 10)
        #expect(whole.drawerIDByRecordID["r0"] == half.drawerIDByRecordID["r0"])

        let total = try await counts(kit, handle)
        #expect(total.drawers == 10)
        #expect(total.facts == 10)
        #expect(total.tunnels == 9)
    }

    @Test("re-sending a completed seed writes nothing")
    func completedSeedIsANoOp() async throws {
        let (kit, handle) = try await openEstate()
        let first = try await importSeed(seedJSON(count: 5), kit: kit, handle: handle)
        let again = try await importSeed(seedJSON(count: 5), kit: kit, handle: handle)
        #expect(again.drawersWritten == 0)
        #expect(again.drawersAlreadyPresent == 5)
        #expect(again.factsWritten == 0 && again.factsAlreadyPresent == 5)
        #expect(again.tunnelsCreated == 0 && again.tunnelsAlreadyPresent == 4)
        #expect(again.drawerIDByRecordID == first.drawerIDByRecordID)
        let total = try await counts(kit, handle)
        #expect(total.drawers == 5)
        #expect(total.facts == 5)
        #expect(total.tunnels == 4)
    }

    @Test("a record changed between the two calls is refused before any write")
    func changedRecordIsRefusedBeforeAnyWrite() async throws {
        let changes: [(label: String, json: String, field: String)] = [
            ("content", record(2, content: "someone edited this seed"), "content"),
            ("room", record(2, room: "other-room"), "room"),
            ("kind", record(2, kind: "code"), "kind"),
        ]
        for change in changes {
            let (kit, handle) = try await openEstate()
            _ = try await importSeed(seedJSON(count: 4), kit: kit, handle: handle)
            let before = try await counts(kit, handle)
            do {
                _ = try await importSeed(
                    seedJSON(count: 10, changing: [2: change.json]), kit: kit, handle: handle)
                Issue.record("expected a refusal for the changed \(change.label)")
            } catch let VaultKitError.adapterError(message) {
                #expect(message.contains("record[2]") && message.contains("\"r2\""), "\(message)")
                #expect(message.contains("lineage collision"), "\(message)")
                #expect(message.contains("different \(change.field)"), "\(message)")
            }
            // ZERO writes: the estate is exactly what the first call left.
            let after = try await counts(kit, handle)
            #expect(after == before, "\(change.label): the refusal wrote something")
        }
    }

    @Test("a stored row that was withdrawn is refused, never skipped as present")
    func withdrawnRowIsRefused() async throws {
        let (kit, handle) = try await openEstate()
        let first = try await importSeed(seedJSON(count: 3), kit: kit, handle: handle)
        try await kit.withdraw(handle, WithdrawFrame(
            rowID: try #require(first.drawerIDByRecordID["r1"]), reason: "test-withdrawal"),
            now: Date(timeIntervalSince1970: 1_790_000_000))
        do {
            _ = try await importSeed(seedJSON(count: 6), kit: kit, handle: handle)
            Issue.record("expected a refusal for the withdrawn record")
        } catch let VaultKitError.adapterError(message) {
            #expect(message.contains("record[1]"), "\(message)")
        }
        #expect(try await kit.countDrawerRows(in: handle) == 3)
    }

    @Test("a record whose subject the earlier run never wrote gets it on resume")
    func resumeFillsAMissingSubject() async throws {
        let (kit, handle) = try await openEstate()
        _ = try await importSeed(seedJSON(count: 2), kit: kit, handle: handle)
        let withSubject = seedJSON(count: 2, changing: [1: record(1, subject: "seed subject for record one")])
        let report = try await importSeed(withSubject, kit: kit, handle: handle)
        #expect(report.drawersWritten == 0)
        #expect(report.subjectsProvided == 1)
        #expect(report.subjectsDebt == 1)
        let drawerID = try #require(report.drawerIDByRecordID["r1"])
        let drawer = try #require(try await kit.getDrawers(
            in: handle, ids: [drawerID], hydrationLevel: .full).first)
        #expect(drawer.subject == "seed subject for record one")

        // A different subject for the same record is a divergence.
        let other = seedJSON(count: 2, changing: [1: record(1, subject: "a different subject")])
        do {
            _ = try await importSeed(other, kit: kit, handle: handle)
            Issue.record("expected a refusal for the changed subject")
        } catch let VaultKitError.adapterError(message) {
            #expect(message.contains("different subject"), "\(message)")
        }
    }

    @Test("the receipt carries the already-present counts")
    func receiptCarriesPresentCounts() async throws {
        let (kit, handle) = try await openEstate()
        _ = try await importSeed(seedJSON(count: 2), kit: kit, handle: handle)
        _ = try await importSeed(seedJSON(count: 3), kit: kit, handle: handle)
        let receipts = try await kit.readDiaryEntries(
            in: handle, agentName: VaultBridge.receiptAgentName,
            now: Date(timeIntervalSince1970: 1_790_000_000))
        let last = try #require(receipts.map(\.entry).last { $0.contains("\"drawersAlreadyPresent\":2") })
        #expect(last.contains("\"drawersWritten\":1"))
        #expect(last.contains("\"factsAlreadyPresent\":2"))
        #expect(last.contains("\"tunnelsAlreadyPresent\":1"))
    }
}
