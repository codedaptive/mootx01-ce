// GateRefusalCarriedOutTests.swift: one suite of tests only (its fixture is GateRefusalFixture.swift); over 150 lines and under the 300-line limit for one behaviour's tests, so it stays whole.
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

@Suite("Gate refusal carried out", .scratchDirectory)
struct GateRefusalCarriedOutTests {
    @Test
    func fact_replacement_gate_refusal_is_invalid_content() async throws {
        let (store, _) = try await GateRefusalFixture.fixture()
        await #expect(throws: LocusKitError.invalidContent("fact replacement rejected by audit gate: illegal state transition: safety invariant violation: I-22: secret row cannot be exportable (sensitivity=secret + exportability=public)")) {
            try await store.publishExtractedFacts(
                sourceID: GateRefusalFixture.sourceID, expectedContent: GateRefusalFixture.content, recipeID: "r2",
                facts: [GateRefusalFixture.fact("fact-new", version: "r2")],
                now: GateRefusalFixture.now.addingTimeInterval(60))
        }
    }

    @Test
    func fact_replacement_with_derivation_gate_refusal_is_invalid_content() async throws {
        let (store, storage) = try await GateRefusalFixture.fixture()
        try await storage.open(schema: FactDerivationBindingStore.schemaDeclaration)
        let fact = KGFact(id: "fact-new", subject: "Jack", predicate: "birthday", object: "June 20th",
            sourceDrawerID: GateRefusalFixture.sourceID, evidenceQuote: "Jack's birthday is June 20th",
            sourceDigest: FactDerivationBindingStore.digest(GateRefusalFixture.content),
            extractorModelVersion: "r2", extractionSchemaVersion: GateRefusalFixture.schema,
            filedAt: GateRefusalFixture.now)
        let context = FactDerivationPublicationContext(resultID: "result", workKeyDigest: "work",
            sourceRevisionDigest: "revision", expectedContentKind: ContentKind.prose.rawValue)
        await #expect(throws: LocusKitError.invalidContent("fact replacement rejected by audit gate: illegal state transition: safety invariant violation: I-22: secret row cannot be exportable (sensitivity=secret + exportability=public)")) {
            try await store.publishExtractedFacts(
                sourceID: GateRefusalFixture.sourceID, expectedContent: GateRefusalFixture.content, recipeID: "r2",
                facts: [fact], now: GateRefusalFixture.now.addingTimeInterval(60), derivation: context,
                acceptDerivation: { _, _ in .publish })
        }
    }

    @Test
    func fact_refresh_gate_refusal_is_invalid_content() async throws {
        let (store, storage) = try await GateRefusalFixture.fixture()
        let stored = try #require(try await store.getKGFact(id: "fact-old"))
        // Accepted with verbatim trust fails S-1; clearing sensitivity and exportability prevents I-22 and S-4 firing first.
        let accepted = (stored.adjectiveBitmap & ~(63 | (63 << 6) | (63 << 12) | (63 << 18))) | 3
        _ = try await storage.rowStore.update(
            table: "kg_facts", values: ["adjectiveBitmap": .bitmap(accepted)],
            where: .eq(Column(table: "kg_facts", name: "id"), .text("fact-old")))
        #expect(DrawerStore.factRefreshGateRefusal == "fact refresh rejected by audit gate")
        do {
            try await store.publishExtractedFacts(
                sourceID: GateRefusalFixture.sourceID, expectedContent: GateRefusalFixture.content, recipeID: "r2",
                facts: [GateRefusalFixture.fact("fact-old", version: "r2")],
                now: GateRefusalFixture.now.addingTimeInterval(60))
            Issue.record("expected the fact refresh to be refused")
        } catch LocusKitError.invalidContent(let detail) {
            #expect(detail == "fact refresh rejected by audit gate: illegal state transition: safety invariant violation: S-1: accepted row must have trust canonical, derived or proposed")
            #expect(detail.hasPrefix(DrawerStore.factRefreshGateRefusal + ": "))
        }
        #expect(try await store.getKGFact(id: "fact-old")?.extractorModelVersion == "r1")
    }

    @Test
    func regrade_gate_refusal_is_invalid_content() async throws {
        let (store, storage) = try await GateRefusalFixture.fixture()
        let source = try #require(try await store.getDrawer(id: GateRefusalFixture.sourceID))
        let before = (source.adjectiveBitmap & ~(63 << 12)) | (32 << 12)
        _ = try await storage.rowStore.update(
            table: "drawers", values: ["adjectiveBitmap": .bitmap(before)],
            where: .eq(Column(table: "drawers", name: "id"), .text(GateRefusalFixture.sourceID)))
        let stored = try #require(try await store.getKGFact(id: "fact-old"))
        let accepted = (stored.adjectiveBitmap & ~(63 | (63 << 6) | (63 << 12) | (63 << 18)))
            | 3 | (48 << 6) | (32 << 12) | (3 << 18)
        _ = try await storage.rowStore.update(
            table: "kg_facts", values: ["adjectiveBitmap": .bitmap(accepted)],
            where: .eq(Column(table: "kg_facts", name: "id"), .text("fact-old")))

        do {
            try await store.mutateAdjective(drawerId: GateRefusalFixture.sourceID,
                newAdjective: (before & ~(63 << 18)) | (5 << 18),
                changedBy: "tester", now: GateRefusalFixture.now.addingTimeInterval(60))
            Issue.record("expected the fact re-grade to be refused")
        } catch LocusKitError.invalidContent(let detail) {
            #expect(detail.hasPrefix("fact re-grade rejected for fact-old:"))
        }
        let after = try #require(try await store.getDrawer(id: GateRefusalFixture.sourceID))
        #expect(after.adjectiveBitmap == before)
    }

    @Test(arguments: [
        ("adjective", "adjective mutation rejected by gate: "),
        ("operational", "operational mutation rejected by gate: "),
        ("provenance", "provenance mutation rejected by gate: "),
    ])
    func parity_field_write_gate_refusal(column: String, prefix: String) async throws {
        let (store, storage) = try await GateRefusalFixture.fixture()
        let id = GateRefusalFixture.sourceID
        let source = try #require(try await store.getDrawer(id: id))
        let forbidden = (source.adjectiveBitmap & ~((63 << 6) | (63 << 12))) | (48 << 6) | (32 << 12)
        if column == "adjective" {
            _ = try await storage.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(forbidden)],
                where: .eq(Column(table: "drawers", name: "id"), .text(id)))
        } else {
            try await store.mutateState(drawerId: id, to: .withdrawn, via: .retract,
                changedBy: "tester", now: GateRefusalFixture.now.addingTimeInterval(30))
        }
        do {
            switch column {
            case "adjective":
                try await store.mutateAdjective(drawerId: id, newAdjective: forbidden,
                    changedBy: "tester", now: GateRefusalFixture.now.addingTimeInterval(60))
            case "operational":
                try await store.mutateOperational(drawerId: id, newOperational: 0,
                    changedBy: "tester", now: GateRefusalFixture.now.addingTimeInterval(60))
            default:
                try await store.mutateProvenance(drawerId: id, newProvenance: 0,
                    changedBy: "tester", now: GateRefusalFixture.now.addingTimeInterval(60))
            }
            Issue.record("expected \(column) mutation refusal")
        } catch LocusKitError.invalidContent(let text) {
            #expect(text.hasPrefix(prefix))
        }
    }

    @Test
    func parity_guarded_reanchor_validation_refusal() async throws {
        let (store, _) = try await GateRefusalFixture.fixture()
        let id = GateRefusalFixture.sourceID
        let uuid = try #require(UUID(uuidString: id))
        let before = try await store.auditEventsForRow(uuid).count
        await #expect(throws: LocusKitError.invalidContent("reanchor source or accepted result changed")) {
            try await store.reanchorGated(drawerId: id, toLattice: .udc("002"), changedBy: "tester",
                reason: "test", now: GateRefusalFixture.now.addingTimeInterval(60), validation: { _, _ in false })
        }
        #expect(try await store.getDrawer(id: id)?.udcCode == "001")
        #expect(try await store.auditEventsForRow(uuid).count == before)
    }

    @Test
    func parity_guarded_reanchor_missing_drawer() async throws {
        let (store, _) = try await GateRefusalFixture.fixture()
        let id = "22222222-2222-4222-8222-222222222222"
        await #expect(throws: LocusKitError.drawerNotFound(id: id)) {
            try await store.reanchorGated(drawerId: id, toLattice: .udc("002"), changedBy: "tester",
                reason: "test", now: GateRefusalFixture.now.addingTimeInterval(60), validation: { _, _ in true })
        }
    }

    @Test
    func guarded_reanchor_gate_refusal_is_invalid_content() async throws {
        let (store, storage) = try await GateRefusalFixture.fixture()
        let source = try #require(try await store.getDrawer(id: GateRefusalFixture.sourceID))
        let forbidden = (source.adjectiveBitmap & ~((63 << 6) | (63 << 12))) | (48 << 6) | (32 << 12)
        _ = try await storage.rowStore.update(
            table: "drawers", values: ["adjectiveBitmap": .bitmap(forbidden)],
            where: .eq(Column(table: "drawers", name: "id"), .text(GateRefusalFixture.sourceID)))

        do {
            try await store.reanchorGated(drawerId: GateRefusalFixture.sourceID, toLattice: .udc("002"),
                changedBy: "tester", reason: "test", now: GateRefusalFixture.now.addingTimeInterval(60),
                validation: { _, _ in true })
            Issue.record("expected the reanchor to be refused")
        } catch LocusKitError.invalidContent(let detail) {
            #expect(detail.hasPrefix("reanchor rejected by gate: "))
        }
        let after = try #require(try await store.getDrawer(id: GateRefusalFixture.sourceID))
        #expect(after.udcCode == "001")
    }
}
