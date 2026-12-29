import Foundation
import PersistenceKit
import SubstrateTypes

/// The one rule for the operational bits an inbound sync row may not carry
/// from the peer, because they describe work done on THIS device (LOCUSKIT_SPEC
/// § INBOUND_DEVICE_LOCAL_BITS). `InboundSyncStorage` applies it on every
/// sync-tagged write (`insertSync`, `upsertSync`), with or without a
/// sensitivity ceiling above it: by design, the daemon's CloudKit service, the
/// app's sync controller and the federation session compose their engines with
/// `SensitivityFilteredStorage` over `InboundSyncStorage`, optionally under
/// `DerivationSyncStorage`. No test scans the sources for every `engine.enable`
/// call; `InboundSyncSiteTests` exercises its source tracer on supplied
/// examples only. The rewritten value goes through the sync-tagged write, so it
/// is never echoed back to the peer.
///
/// **drawers** (mask `drawerMask`). Bit 27 says span rows exist in
/// this device's `vectors` table, which does not sync; bits 28 and 29 say
/// what this device settled under its own active recipe and its own
/// acceptance. A peer's set bit would otherwise take the drawer out of this
/// device's span-encode or extraction debt with no local work behind it.
/// - The local row holds the same `content` and content kind (bits 6-11):
///   its own masked bits stay, whatever the peer sent.
/// - A new row, or one whose content or content kind changed: the masked bits
///   arrive clear, so the work is owed here.
/// - A row that changes `content` without sending `operationalBitmap` has the
///   stored masked bits cleared, since the content they described is gone.
///   Without `content` an upsert leaves the stored content in place, so that
///   counts as the same content.
/// - A row with no `id` passes through unchanged (the storage refuses it).
///
/// **drawers, vault-class bit 30** (`DrawerFeatureFlags.isVaultClass`) is not
/// device-local: it says where the content came from (vault import), which is
/// true on every device, so a peer's set bit arrives with the row. It is
/// sticky the other way: when the stored row carries it and the peer's
/// bitmap does not, it stays set. A peer that predates the mark (or any row
/// that lost it) cannot strip the privacy mark that keeps the drawer's text
/// away from the cloud Jev judge. Nothing in the product clears bit 30.
///
/// **drawers, the vault-import rule** (`VaultImportRule`, LOCUSKIT_SPEC §
/// operationalBitmap bit 30, The vault-import rule): an inbound drawer whose bitmap as it will be stored matches the rule (capture
/// channel `importedFile`, actor not the JSON or palace importer) and lacks
/// bit 30 is stored with bit 30 set, so a vault drawer synced from a peer that
/// predates the mark arrives marked. The actor is the sent `addedBy`, else the
/// stored row's (an absent one matches, as the rule reads it). A stored row
/// the rule matches (its own bits and actor) is marked whatever the peer sends,
/// so a write that changes the actor or the channel cannot take an unmarked
/// vault drawer out of the rule. It applies to
/// a sent bitmap and, when none is sent, to the stored bitmap the row keeps. A
/// new row with no bitmap takes the column default, whose channel is not
/// `importedFile`. The seam only adds bit 30, never clears it.
///
/// **drawers, ever-accepted bit 31** (`DrawerFeatureFlags.everAccepted`,
/// LOCUSKIT_SPEC § S-3 protects the row) is carried the same way and is sticky: a held bit stays when
/// the peer's bitmap lacks it, and a drawer whose incoming or stored state is
/// accepted is stored with it, so a row accepted on, or moved out of accepted
/// by, a peer that predates the bit still arrives protected from expunge. A
/// new row with no bitmap sent gains it when its incoming state is accepted.
/// The seam only adds bit 31, never clears it.
///
/// **kg_facts** (bit 14 `KGFact.factVectorsIndexedFlag`, the fact's span
/// vectors in this device's `vectors` table). An ACTIVE row (its state raw,
/// `adjectiveBitmap & 0x3F`, is a declared RowState Cluster A raw) arrives with
/// the bit clear, so the span-encode duty pays its vectors here. Every other
/// state raw, including an undeclared one that reads as `.rejected`, is a
/// RETIRED row and arrives with the bit set: this device may have indexed the
/// fact while it was active, and setting the bit hands it to the retired-fact
/// sweep, whose delete is a no-op when no rows exist. A row carrying no
/// `adjectiveBitmap` is read as active.
///
/// **Refusal.** On both tables an `operationalBitmap` of any type other than
/// int or bitmap is refused with `StorageError.typeMismatch`, because storage
/// coercion (SQLite INTEGER affinity) would otherwise store a text or real
/// number as the peer's bits. The error names the type sent, never the value.
/// Every engine counts a refused record as a conflict, logs its table and key,
/// and moves past it, so that row (its content included) is dropped, not
/// retried; only a broken or hostile peer sends such a value.
///
/// Every other column, and every other table, passes through unchanged.
enum InboundDeviceLocalBits {
    static let drawerMask: Int64 = DrawerFeatureFlags.spanIndexed.rawValue
        | DrawerFeatureFlags.factsExtracted.rawValue | DrawerFeatureFlags.factsRejected.rawValue
        | DrawerFeatureFlags.subjectNotSubject.rawValue

    /// The inbound row with its device-local bits set from what this device
    /// knows and, on a drawer, the vault-class bit 30 kept when held and added
    /// when the vault-import rule matches (a carried privacy bit, not a
    /// device-local one). `rows` is the UNFILTERED row store the write lands
    /// in, so the stored row is read whatever its sensitivity tier.
    static func apply(table: String, _ values: [String: TypedValue],
                      rows: any RowStore) async throws -> [String: TypedValue] {
        switch table {
        case "drawers": return try await drawer(values, rows: rows)
        case "kg_facts": return try fact(values)
        default: return values
        }
    }
}
