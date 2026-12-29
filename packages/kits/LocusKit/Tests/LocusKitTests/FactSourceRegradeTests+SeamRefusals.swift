import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    @Test("a kg_facts row whose id or sourceDrawerID is not text is refused at the seam, naming the column, and nothing is written")
    func aNonTextFactIdentityIsRefused() async throws {
        let f = try await fixture()
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.restricted), now: filedAt)
        let base = try await record(f.storage, "kg_facts", Self.active)
        for column in ["id", "sourceDrawerID"] {
            var sent = base
            sent["id"] = .text("00000000-0000-4000-8000-00000000f0aa")
            sent[column] = .int(424_242)
            let before = try await f.storage.rowStore.count(table: "kg_facts", where: nil)
            do {
                _ = try await InboundSyncStorage(wrapping: f.storage, now: TestInstant.clock).rowStore.insertSync(table: "kg_facts", values: sent)
                Issue.record("\(column): a non-text value was admitted")
            } catch let error as StorageError {
                guard case .typeMismatch(let named, _, _) = error else { Issue.record("\(column): \(error)"); continue }
                #expect(named == column)
                #expect(!"\(error)".contains("424242"), "the value is never named")
            }
            #expect(try await f.storage.rowStore.count(table: "kg_facts", where: nil) == before, "\(column): nothing written")
        }
    }

    @Test("a governed column sent under another letter case is refused at the seam, on kg_facts and drawers, and nothing is written")
    func aCaseVariantColumnIsRefused() async throws {
        let f = try await fixture()
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.restricted), now: filedAt)
        let fact = try await record(f.storage, "kg_facts", Self.active)
        let drawer = try await record(f.storage, "drawers", f.source.id)
        let seam = InboundSyncStorage(wrapping: f.storage, now: TestInstant.clock)
        // Each variant carries a value that would change what is stored, so an
        // admitted row would show: a new fact id, a lowered sensitivity, other
        // content or operational bits.
        let lowered = TypedValue.bitmap(bits(StorageRow(values: drawer), "adjectiveBitmap") & ~(63 << 6))
        for (table, exact, variant, value) in [
            ("kg_facts", "sourceDrawerID", "SourceDrawerID", fact["sourceDrawerID"]!),
            ("kg_facts", "id", "ID", TypedValue.text("00000000-0000-4000-8000-00000000f0ac")),
            ("drawers", "adjectiveBitmap", "AdjectiveBitmap", lowered),
            ("drawers", "operationalBitmap", "OperationalBitmap", TypedValue.bitmap(1 << 40)),
            ("drawers", "content", "Content", TypedValue.text("other content"))] {
            var sent = table == "kg_facts" ? fact : drawer
            if table == "kg_facts", exact != "id" { sent["id"] = .text("00000000-0000-4000-8000-00000000f0ab") }
            sent[exact] = nil
            sent[variant] = value
            let factRows = try await f.storage.rowStore.count(table: "kg_facts", where: nil)
            let drawerRow = try await row(f.storage, "drawers", f.source.id).values
            do {
                _ = try await seam.rowStore.upsertSync(table: table, values: sent, conflictColumns: ["id"])
                Issue.record("\(variant): admitted")
            } catch let error as StorageError {
                guard case .constraintViolation = error else { Issue.record("\(variant): \(error)"); continue }
                #expect("\(error)".contains(exact), "\(variant): names the column")
            }
            #expect(try await f.storage.rowStore.count(table: "kg_facts", where: nil) == factRows, "\(variant): nothing written")
            #expect(try await row(f.storage, "drawers", f.source.id).values == drawerRow, "\(variant): drawer unchanged")
        }
    }

    @Test("an adjectiveBitmap that is not an int or bitmap is refused on drawers and kg_facts, naming no value")
    func anUnreadableAdjectiveIsRefused() async throws {
        let f = try await fixture()
        let seam = SensitivityFilteredStorage(wrapping: f.storage, now: TestInstant.clock)
        for (table, id) in [("drawers", f.source.id), ("kg_facts", Self.active)] {
            var values = try await record(f.storage, table, id)
            values["adjectiveBitmap"] = .text("3072-peer-value")
            let sent = values
            do {
                _ = try await seam.rowStore.upsertSync(table: table, values: sent, conflictColumns: ["id"])
                Issue.record("\(table): an unreadable adjectiveBitmap was written")
            } catch {
                #expect(!"\(error)".contains("3072-peer-value"), "\(table): the error names no value")
            }
        }
    }

    @Test("a drawer or fact sent with a sensitivity raw that is not one of the four tiers is refused at the seam, naming no value, and nothing is written")
    func aNonTierSensitivityIsRefused() async throws {
        // Raws 8 and 17 sit between normal (0), elevated (16) and restricted
        // (32); 50 is above secret (48).
        for raw: Int64 in [8, 17, 50] {
            for path in ["insertSync", "upsertSync", "transaction"] {
                let f = try await fixture()
                let seam = InboundSyncStorage(wrapping: f.storage, now: TestInstant.clock)
                // A held drawer and a held fact (the write would update them),
                // and a new drawer and a new fact (the write would insert them).
                let newDrawer = "00000000-0000-4000-8000-00000000d0aa"
                let newFact = "00000000-0000-4000-8000-00000000f0aa"
                var cases: [(table: String, id: String, values: [String: TypedValue])] = []
                for (table, id) in [("drawers", f.source.id), ("kg_facts", Self.active)] {
                    cases.append((table, id, try await record(f.storage, table, id)))
                }
                var drawer = try await record(f.storage, "drawers", f.other.id)
                drawer["id"] = .text(newDrawer)
                cases.append(("drawers", newDrawer, drawer))
                var fact = try await record(f.storage, "kg_facts", Self.active)
                fact["id"] = .text(newFact)
                cases.append(("kg_facts", newFact, fact))
                for (table, id, values) in cases {
                    if path == "insertSync" && (id == f.source.id || id == Self.active) { continue }
                    var sent = values
                    let adjective = (bits(StorageRow(values: values), "adjectiveBitmap") & ~(63 << 6)) | (raw << 6)
                    sent["adjectiveBitmap"] = .bitmap(adjective)
                    let held = try await f.storage.rowStore.query(table: table,
                        where: .eq(Column(table: table, name: "id"), .text(id)), orderBy: [], limit: 1, offset: nil).first
                    let auditBefore = try await events(f.estate, id).count
                    let factEventsBefore = try await regradeEvents(f.estate, Self.active).count
                    let row = sent
                    do {
                        switch path {
                        case "insertSync": _ = try await seam.rowStore.insertSync(table: table, values: row)
                        case "upsertSync": _ = try await seam.rowStore.upsertSync(table: table, values: row, conflictColumns: ["id"])
                        default:
                            try await seam.transaction(isolation: .serializable) { txn in
                                _ = try await txn.rowStore.upsertSync(table: table, values: row, conflictColumns: ["id"])
                            }
                        }
                        Issue.record("\(raw) \(path) \(table) \(id): an intermediate sensitivity was written")
                    } catch let error as StorageError {
                        guard case .constraintViolation(let detail) = error else {
                            Issue.record("\(raw) \(path) \(table): refused as \(error), not a constraint violation")
                            continue
                        }
                        #expect(detail.contains("adjectiveBitmap") && detail.contains("sensitivity"), "the error names the field")
                        #expect(!detail.contains("\(raw)") && !detail.contains("\(adjective)"), "the error names no value")
                    }
                    let after = try await f.storage.rowStore.query(table: table,
                        where: .eq(Column(table: table, name: "id"), .text(id)), orderBy: [], limit: 1, offset: nil).first
                    #expect(after?.values == held?.values, "\(raw) \(path) \(table) \(id): nothing written")
                    #expect(try await events(f.estate, id).count == auditBefore, "\(raw) \(path) \(table) \(id): no event")
                    #expect(try await regradeEvents(f.estate, Self.active).count == factEventsBefore, "\(raw) \(path): no re-grade")
                }
            }
        }
    }
}
