import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateTypes

extension InboundRowStore {
    /// Decide which of `drawerIDs` (a peer's erases, LOCUSKIT_SPEC § R-7) must
    /// be recorded, before anything is written: an id the ledger holds in any
    /// spelling (`ledgerHolds`) needs no entry, and on a storage with no
    /// `erasure_ledger` table (`ledgerPresent` false, the base's answer to
    /// `tableExists` asked before the transaction, rule 6e) the ledger is not
    /// read, nothing is recorded, and the write or delete stands, as R-7
    /// admits it there. When any id must be recorded, the estate's manifest
    /// `estate_uuid` is read once through `rows` (`ledgerEstate`); none
    /// readable throws `eraseLedgerNoEstateRefusal`.
    ///
    /// Read first, insert later (`record`): `ErasureLedgerOps.recordErasure`
    /// inserts and throws on a duplicate key, a failed statement aborts a
    /// PostgreSQL transaction, and every refusal (this one, `ledgerID`, R-7,
    /// S-3) comes before the first write, so a caller's block that caught a
    /// refusal per record would still commit nothing.
    static func pendingErasures(_ drawerIDs: [String], rows: any RowStore,
                                        ledgerPresent: Bool) async throws -> [PendingErasure] {
        guard ledgerPresent else { return [] }
        var unrecorded: [String] = []
        for id in drawerIDs where try await !ledgerHolds(ledgerKey(id), rows: rows, ledgerPresent: true) {
            unrecorded.append(id)
        }
        guard !unrecorded.isEmpty else { return [] }
        let estate = try await ledgerEstate(rows: rows)
        return unrecorded.map { PendingErasure(drawerID: $0, estateText: estate) }
    }

    /// The raw manifest `estate_uuid` a ledger entry's HLC is keyed on, read
    /// through `rows` (`FactSourceRegrade.estateIdentity`, the key a re-grade
    /// applied here uses). Its only policy failure, a missing or malformed
    /// value, becomes the R-7 refusal `eraseLedgerNoEstateRefusal`, so the
    /// caller always sees the same error; storage errors propagate.
    private static func ledgerEstate(rows: any RowStore) async throws -> String {
        do {
            return try await FactSourceRegrade.estateIdentity(rows: rows).raw
        } catch is LocusKitError {
            inboundSyncLog.info("inbound erase refused: the estate has no readable estate_uuid to ledger it (R-7)")
            throw StorageError.constraintViolation(detail: InboundSyncStorage.eraseLedgerNoEstateRefusal)
        }
    }

    func record(_ pending: [PendingErasure], rows: any RowStore, at instant: Date) async throws {
        for erasure in pending {
            try await ErasureLedgerOps.recordErasure(rowStore: rows, drawerId: erasure.drawerID,
                erasedHlc: EstateClock.estateStamp(estateText: erasure.estateText, now: instant))
            inboundSyncLog.info("inbound erase applied: the drawer is recorded in the erasure ledger (R-7)")
        }
    }
}
