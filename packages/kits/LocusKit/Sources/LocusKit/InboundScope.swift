import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateTypes

/// Where an `InboundRowStore`'s calls run, and so where R-7 learns whether
/// the base holds `erasure_ledger` (rule 6e): always before the transaction
/// the ledger is read in, never inside it.
enum InboundScope: Sendable {
    /// A direct (non-transaction) call. A sync write that carries a re-grade
    /// or a check to make (every drawers row, for R-7 and, with an erase
    /// marker, S-3; a drawer tombstone, for S-3 and its R-7 ledger entries)
    /// opens its own transaction on `owner`, so the check, the write and the
    /// re-grade commit or roll back together whatever the engine's conflict
    /// policy. A drawers write or delete asks `owner.tableExists` for the
    /// ledger first, before that transaction opens.
    case direct(owner: any Storage)
    /// Inside a caller's block, which is already one transaction.
    /// `ledgerPresence` is the base's answer to `tableExists` for
    /// `erasure_ledger`, or the error it threw, asked by
    /// `InboundSyncStorage.transaction` before the block's transaction
    /// opened; a drawers write or delete in the block reads it, and a
    /// failure refuses that write with the probe's error.
    case transaction(ledgerPresence: Result<Bool, any Error>)
}
