import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

/// The inbound device-local bit rule at LocusKit's sync seam
/// (`InboundSyncStorage` → `InboundDeviceLocalBits`, reached directly or under
/// `SensitivityFilteredStorage`; LOCUSKIT_SPEC § INBOUND_DEVICE_LOCAL_BITS).
/// Drawer bits 27, 28 and 29
/// describe work done on this device, so a peer's value never sets them here; a
/// value the guard cannot read is refused rather than coerced by storage.
@Suite("Inbound device-local bits at the LocusKit sync seam", .scratchDirectory)
struct InboundDeviceLocalBitsTests {
    static let mask = InboundDeviceLocalBits.drawerMask
    let now = Date(timeIntervalSince1970: 1_790_000_000)

    // MARK: Minimal table (the guard's own behaviour)

    func minimal() async throws -> (base: InMemoryStorage, seam: SensitivityFilteredStorage) {
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await base.open(schema: SchemaDeclaration(kitID: "inbound-bits-test", version: 1, tables: [
            TableDeclaration(name: "drawers", columns: [
                ColumnDeclaration(name: "id", type: .text, nullable: false),
                ColumnDeclaration(name: "content", type: .text, nullable: false),
                ColumnDeclaration(name: "operationalBitmap", type: .bitmap, nullable: false)],
                primaryKey: ["id"]),
            TableDeclaration(name: "kg_facts", columns: [
                ColumnDeclaration(name: "id", type: .text, nullable: false),
                ColumnDeclaration(name: "operationalBitmap", type: .bitmap, nullable: false)],
                primaryKey: ["id"])]))
        return (base, SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock))
    }

    func row(_ content: String?, _ bits: TypedValue?) -> [String: TypedValue] {
        var values: [String: TypedValue] = ["id": .text("d1")]
        if let content { values["content"] = .text(content) }
        if let bits { values["operationalBitmap"] = bits }
        return values
    }

    func stored(_ base: InMemoryStorage, _ table: String = "drawers") async throws -> Int64? {
        guard let row = try await base.rowStore.query(table: table, where: nil, orderBy: [], limit: 1, offset: nil).first
        else { return nil }
        switch row["operationalBitmap"] {
        case .bitmap(let bits)?, .int(let bits)?: return bits
        default: Issue.record("stored \(String(describing: row["operationalBitmap"]))"); return nil
        }
    }
}
