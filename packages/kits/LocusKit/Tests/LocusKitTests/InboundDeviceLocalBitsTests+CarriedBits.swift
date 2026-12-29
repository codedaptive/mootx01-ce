// InboundDeviceLocalBitsTests+CarriedBits.swift
// InboundDeviceLocalBitsTests: on the minimal table, the carried vault-class (30) and ever-accepted (31) bits.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension InboundDeviceLocalBitsTests {
    @Test(arguments: [0, 1, 2])
    func notSubjectBitIsDeviceLocal(caseIndex: Int) async throws {
        let flag = Int64(1) << 32
        let (base, seam) = try await minimal()
        if caseIndex != 0 {
            _ = try await base.rowStore.insert(table: "drawers", values: row("original", .bitmap(flag)))
        }
        let content = caseIndex == 2 ? "changed" : "original"
        let incoming = caseIndex == 0 ? flag : Int64(0)
        _ = try await seam.rowStore.upsertSync(table: "drawers", values: row(content, .bitmap(incoming)),
                                               conflictColumns: ["id"])
        #expect(try await stored(base) == (caseIndex == 1 ? flag : 0))
    }

    /// The vault-class bit 30 is carried, not device-local: a peer's set bit
    /// arrives, and a held bit is never cleared by a peer row that lacks it.
    @Test("the vault-class bit is carried, and a peer never clears a held mark")
    func vaultClassIsCarriedAndNeverClearedByAPeer() async throws {
        let vault = DrawerFeatureFlags.isVaultClass.rawValue
        let links = DrawerFeatureFlags.hasLinks.rawValue
        let (base, seam) = try await minimal()
        _ = try await seam.rowStore.upsertSync(table: "drawers", values: row("note", .bitmap(vault | links)), conflictColumns: ["id"])
        #expect(try await stored(base) == vault | links, "a peer's mark arrives with the row")
        for (content, bits) in [("note", links), ("edited by an older peer", 0), ("edited", Int64(2) << 6)] {
            _ = try await seam.rowStore.upsertSync(table: "drawers", values: row(content, .bitmap(bits)), conflictColumns: ["id"])
            #expect(try await stored(base).map { $0 & vault } == vault, "\(content): the held mark stays")
        }
        let (plainBase, plainSeam) = try await minimal()
        _ = try await plainSeam.rowStore.upsertSync(table: "drawers", values: row("plain", .bitmap(links)), conflictColumns: ["id"])
        #expect(try await stored(plainBase).map { $0 & vault } == 0, "an unmarked row stays unmarked")
    }

    /// The ever-accepted bit 31 is carried, not device-local (LOCUSKIT_SPEC §
    /// operationalBitmap bit 31):
    /// a peer never clears a held mark, and a drawer whose incoming or stored
    /// state is accepted is stored with it, so a peer that predates the bit
    /// still marks the row here.
    @Test("the ever-accepted bit is carried, never cleared by a peer, and set by an accepted state")
    func everAcceptedIsCarriedAndSetByAnAcceptedState() async throws {
        let ever = DrawerFeatureFlags.everAccepted.rawValue
        let links = DrawerFeatureFlags.hasLinks.rawValue
        let accepted = Int64(State.accepted.rawValue)
        let contested = Int64(State.contested.rawValue)
        func seam() async throws -> (InMemoryStorage, SensitivityFilteredStorage) {
            let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            try await base.open(schema: SchemaDeclaration(kitID: "inbound-ever-accepted-test", version: 1, tables: [
                TableDeclaration(name: "drawers", columns: [
                    ColumnDeclaration(name: "id", type: .text, nullable: false),
                    ColumnDeclaration(name: "content", type: .text, nullable: false),
                    ColumnDeclaration(name: "adjectiveBitmap", type: .bitmap, nullable: false),
                    ColumnDeclaration(name: "operationalBitmap", type: .bitmap, nullable: false)],
                    primaryKey: ["id"]),
                // A sent adjectiveBitmap runs the arrival re-grade, which reads
                // the drawer's facts, so the schema carries an (empty) kg_facts.
                TableDeclaration(name: "kg_facts", columns: [
                    ColumnDeclaration(name: "id", type: .text, nullable: false),
                    ColumnDeclaration(name: "sourceDrawerID", type: .text, nullable: false),
                    ColumnDeclaration(name: "adjectiveBitmap", type: .bitmap, nullable: false),
                    ColumnDeclaration(name: "operationalBitmap", type: .bitmap, nullable: false)],
                    primaryKey: ["id"])]))
            return (base, SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock))
        }
        func send(_ seam: SensitivityFilteredStorage, _ content: String, state: Int64, bits: Int64?) async throws {
            var values = row(content, bits.map { .bitmap($0) })
            values["adjectiveBitmap"] = .bitmap(state)
            _ = try await seam.rowStore.upsertSync(table: "drawers", values: values, conflictColumns: ["id"])
        }
        // A peer's mark arrives; later rows without it never clear it.
        let (base, s) = try await seam()
        try await send(s, "note", state: contested, bits: ever | links)
        #expect(try await stored(base) == ever | links)
        for (content, bits) in [("note", links), ("edited by an older peer", 0), ("edited", Int64(2) << 6)] {
            try await send(s, content, state: contested, bits: bits)
            #expect(try await stored(base).map { $0 & ever } == ever, "\(content): the held mark stays")
        }
        // An older peer sends an accepted row without the bit: it arrives marked.
        let (acceptedBase, acceptedSeam) = try await seam()
        try await send(acceptedSeam, "note", state: accepted, bits: links)
        #expect(try await stored(acceptedBase) == ever | links)
        // A stored accepted row that an older peer moves out of accepted keeps the mark it gains.
        let (movedBase, movedSeam) = try await seam()
        _ = try await movedBase.rowStore.insert(table: "drawers", values: [
            "id": .text("d1"), "content": .text("note"), "adjectiveBitmap": .bitmap(accepted), "operationalBitmap": .bitmap(0)])
        try await send(movedSeam, "note", state: contested, bits: 0)
        #expect(try await stored(movedBase) == ever)
        // A row that was never accepted stays unmarked.
        let (plainBase, plainSeam) = try await seam()
        try await send(plainSeam, "plain", state: contested, bits: links)
        #expect(try await stored(plainBase) == links)
    }
}
