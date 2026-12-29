import Testing
import Foundation
@testable import VaultKit

@Suite("PalaceBridge signature collisions")
struct PalaceBridgeSignatureCollisionTests {
    @Test func collidingKGTriplesAreBothImported() async throws {
        let sql = """
            INSERT INTO triples (id, subject, predicate, object, source_drawer_id) VALUES
            ('collision-a', 'a\u{1F}b', 'c', 'd', 'drawer_alpha_0001'),
            ('collision-b', 'a', 'b\u{1F}c', 'd', 'drawer_alpha_0001');
            """
        let root = try PalaceImportTestSupport.collisionPalace(triples: sql)
        let control = try PalaceImportTestSupport.collisionPalace()
        defer {
            try? FileManager.default.removeItem(at: root)
            try? FileManager.default.removeItem(at: control)
        }
        let (kit, handle) = try await PalaceBridgeTests().openEstate()
        let (controlKit, controlHandle) = try await PalaceBridgeTests().openEstate()
        let bridge = PalaceBridge(kit: kit)
        let controlBridge = PalaceBridge(kit: controlKit)
        let now = PalaceImportTestSupport.fixedNow
        let first = try await bridge.importPalace(at: root, into: handle, now: now)
        let controlFirst = try await controlBridge.importPalace(at: control, into: controlHandle, now: now)
        let facts = try await kit.recallKGFacts(handle)
        #expect(facts.filter { $0.subject == "a\u{1F}b" && $0.predicate == "c" && $0.object == "d" }.count == 1)
        #expect(facts.filter { $0.subject == "a" && $0.predicate == "b\u{1F}c" && $0.object == "d" }.count == 1)
        // Control has the same fixture without either triple; only the pair can add skips.
        #expect(first.itemsSkipped == controlFirst.itemsSkipped)
        let second = try await bridge.importPalace(at: root, into: handle, now: now)
        let controlSecond = try await controlBridge.importPalace(at: control, into: controlHandle, now: now)
        #expect(second.itemsSkipped == controlSecond.itemsSkipped + 2)
        let after = try await kit.recallKGFacts(handle)
        #expect(after.count == facts.count)
    }

    @Test func canonicallyEquivalentTriplesAreBothImported() async throws {
        let sql = """
            INSERT INTO triples (id, subject, predicate, object, source_drawer_id) VALUES
            ('unicode-a', '\u{212B}', 'unicode-predicate', 'unicode-object', 'drawer_alpha_0001'),
            ('unicode-b', 'A\u{30A}', 'unicode-predicate', 'unicode-object', 'drawer_alpha_0001');
            """
        let root = try PalaceImportTestSupport.collisionPalace(triples: sql)
        defer { try? FileManager.default.removeItem(at: root) }
        let (kit, handle) = try await PalaceBridgeTests().openEstate()
        let bridge = PalaceBridge(kit: kit)
        _ = try await bridge.importPalace(at: root, into: handle, now: PalaceImportTestSupport.fixedNow)
        let facts = try await kit.recallKGFacts(handle)
        let pair = facts.filter { $0.predicate == "unicode-predicate" && $0.object == "unicode-object" }
        #expect(pair.count == 2)
        #expect(pair.filter { Array($0.subject.utf8) == [0xE2, 0x84, 0xAB] }.count == 1)
        #expect(pair.filter { Array($0.subject.utf8) == [0x41, 0xCC, 0x8A] }.count == 1)
        _ = try await bridge.importPalace(at: root, into: handle, now: PalaceImportTestSupport.fixedNow)
        let after = try await kit.recallKGFacts(handle)
        #expect(after.count == facts.count)
    }

    @Test(arguments: [("same", 1), ("different", 2)])
    func anchorlessTriplesWithEqualPartsAreOneClaim(secondObject: String, expected: Int) async throws {
        let sql = """
            INSERT INTO triples (id, subject, predicate, object, source_drawer_id) VALUES
            ('anchorless-a', 'anchorless-subject', 'p', 'same', ''),
            ('anchorless-b', 'anchorless-subject', 'p', '\(secondObject)', '');
            """
        let root = try PalaceImportTestSupport.collisionPalace(triples: sql)
        defer { try? FileManager.default.removeItem(at: root) }
        let (kit, handle) = try await PalaceBridgeTests().openEstate()
        let report = try await PalaceBridge(kit: kit).importPalace(
            at: root, into: handle, now: PalaceImportTestSupport.fixedNow)
        #expect(report.itemsSkipped == 2 - expected)
        let facts = try await kit.recallKGFacts(handle)
        #expect(facts.filter { $0.subject == "anchorless-subject" && $0.predicate == "p" }.count == expected)
    }

    @Test func collidingTunnelsAreBothCreatedOnPalaceImport() async throws {
        let root = try PalaceImportTestSupport.collisionPalace(tunnels: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let (kit, handle) = try await PalaceBridgeTests().openEstate()
        let bridge = PalaceBridge(kit: kit)
        let first = try await bridge.importPalace(at: root, into: handle, now: PalaceImportTestSupport.fixedNow)
        #expect(first.tunnelsCreated == 2)
        let second = try await bridge.importPalace(at: root, into: handle, now: PalaceImportTestSupport.fixedNow)
        #expect(second.tunnelsCreated == 0)
    }
}
