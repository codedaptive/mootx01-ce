// InboundDeviceLocalBitsTests+VaultImportRule.swift
// InboundDeviceLocalBitsTests: the vault-import rule at the seam marks a matching inbound drawer with bit 30.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension InboundDeviceLocalBitsTests {
    /// The vault-import rule at the seam (LOCUSKIT_SPEC § operationalBitmap
    /// bit 30, The vault-import rule): an inbound drawer that
    /// matches it (channel importedFile, actor not the JSON or palace
    /// importer) and lacks bit 30 is stored with bit 30, with a sent bitmap or
    /// with the stored one when none is sent; the actor falls back to the
    /// stored row's.
    @Test("a drawer matching the vault-import rule arrives marked")
    func aDrawerMatchingTheVaultImportRuleArrivesMarked() async throws {
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await base.open(schema: SchemaDeclaration(kitID: "inbound-rule-test", version: 1, tables: [
            TableDeclaration(name: "drawers", columns: [
                ColumnDeclaration(name: "id", type: .text, nullable: false),
                ColumnDeclaration(name: "content", type: .text, nullable: false),
                ColumnDeclaration(name: "addedBy", type: .text, nullable: true),
                ColumnDeclaration(name: "operationalBitmap", type: .bitmap, nullable: false)],
                primaryKey: ["id"])]))
        let seam = SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock)
        let imported = Int64(CaptureChannel.importedFile.rawValue)
        let vault = DrawerFeatureFlags.isVaultClass.rawValue
        let links = DrawerFeatureFlags.hasLinks.rawValue
        func send(_ id: String, _ actor: String?, _ bits: Int64?) async throws {
            var values: [String: TypedValue] = ["id": .text(id), "content": .text("a note")]
            if let actor { values["addedBy"] = .text(actor) }
            if let bits { values["operationalBitmap"] = .bitmap(bits) }
            _ = try await seam.rowStore.upsertSync(table: "drawers", values: values, conflictColumns: ["id"])
        }
        func bits(_ id: String) async throws -> Int64? {
            let row = try await base.rowStore.query(table: "drawers", where: .eq(Column(table: "drawers", name: "id"), .text(id)),
                                                    orderBy: [], limit: 1, offset: nil).first
            switch row?["operationalBitmap"] {
            case .bitmap(let value)?, .int(let value)?: return value
            default: return nil
            }
        }
        // A new row from an older peer: marked, every other bit kept.
        try await send("vault", "vault-author", imported | links)
        #expect(try await bits("vault") == imported | links | vault)
        // The JSON and palace importers' rows, and a typed row, stay unmarked.
        for actor in VaultImportRule.otherImporters {
            try await send(actor, actor, imported)
            #expect(try await bits(actor) == imported, "\(actor)")
        }
        try await send("typed", "vault-author", Int64(CaptureChannel.typed.rawValue))
        #expect(try await bits("typed").map { $0 & vault } == 0)
        // A held unmarked row the rule matches gains bit 30 on an upsert that
        // sends no bitmap and no actor (the stored actor is read).
        _ = try await base.rowStore.insert(table: "drawers", values: [
            "id": .text("held"), "content": .text("a note"), "addedBy": .text("vault-author"),
            "operationalBitmap": .bitmap(imported)])
        try await send("held", nil, nil)
        #expect(try await bits("held") == imported | vault, "the stored bitmap gains the mark")
        // A held JSON-import row: a sent bitmap with no actor reads the stored actor.
        try await send("json-held", VaultImportRule.jsonImporterActor, imported)
        try await send("json-held", nil, imported | links)
        #expect(try await bits("json-held") == imported | links, "the stored JSON actor keeps it unmarked")
        // A stored unmarked row the rule matches stays in it whatever a peer
        // sends: (a) the actor relabelled to an importer, (b) the channel moved
        // to typed with no actor. Both arrive with bit 30.
        let cases: [(String, String?, Int64)] = [("relabelled", VaultImportRule.jsonImporterActor, imported),
                                                 ("rechannelled", nil, Int64(CaptureChannel.typed.rawValue))]
        for (id, actor, sent) in cases {
            _ = try await base.rowStore.insert(table: "drawers", values: [
                "id": .text(id), "content": .text("a note"), "addedBy": .text("vault-author"),
                "operationalBitmap": .bitmap(imported)])
            try await send(id, actor, sent)
            #expect(try await bits(id).map { $0 & vault } == vault, "\(id): a write never moves a row out of the rule")
        }
    }
}
