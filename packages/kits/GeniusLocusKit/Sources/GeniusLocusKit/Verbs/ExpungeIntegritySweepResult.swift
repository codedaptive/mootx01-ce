import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

/// Result from `GeniusLocusKit.runExpungeIntegritySweep(_:now:)`.
///
/// Aggregates per-row outcomes from the crash-window sweep without
/// aborting on per-row errors. A non-empty `perRowErrors` signals that
/// at least one row could not be sealed after the re-delete attempt;
/// those rows are not in `remediatedCount` or `orphanedCount`.
public struct ExpungeIntegritySweepResult: Sendable, Equatable {
    /// Rows where the cross-kit re-delete succeeded AND the sweep
    /// audit-seal succeeded. These rows are fully remediated.
    public var remediatedCount: Int = 0

    /// Rows where the cross-kit re-delete failed but the sweep
    /// audit-seal succeeded. The vector embedding may still be
    /// present; the audit trail records the orphaned state.
    public var orphanedCount: Int = 0

    /// Per-row error strings where the audit seal also failed.
    /// These rows could not be remediated or documented in the audit
    /// trail; manual intervention may be required.
    public var perRowErrors: [String] = []

    public init() {}
}
