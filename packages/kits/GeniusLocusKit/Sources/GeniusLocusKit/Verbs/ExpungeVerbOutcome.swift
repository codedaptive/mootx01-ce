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

/// Outcome of one composed expunge verb call (SPEC B-8b).
///
/// The storage layer skips records above the caller's unlock (LOCUSKIT_SPEC
/// § B-8c: counted, never named, never an error) and refuses some lineage
/// siblings within it (ever accepted (LocusKit S-3), an id that is not a UUID, or
/// refused by the gate (a corrupt row only)), preserving every one of them
/// byte-identical. This type carries both to the verb's caller: a tombstone
/// that skipped or refused a record is not a full success, and a layer that
/// summarises it as one is the defect. The expunge verb is deliberately not
/// `@discardableResult` so no caller can drop this value without writing it
/// out explicitly.
public struct ExpungeVerbOutcome: Sendable, Equatable {
    /// IDs of lineage members within the caller's unlock that the storage
    /// expunge refused to tombstone (ever accepted (LocusKit S-3), an id that is not a
    /// UUID, or refused by the gate (a corrupt row only)), in walk order.
    /// Those members keep their content AND their vectors, remain
    /// recallable, and were never ledgered.
    public let refusedSiblingIDs: [String]
    /// Records skipped because their tier, read up, is above the caller's
    /// unlock: the target (then 1, and `tombstonedCount` is 0) or lineage
    /// siblings. Skipped records are untouched and never named.
    public let skippedAboveUnlock: Int
    /// Records within the tier skipped because the caller is exportable-only
    /// (`ExpungeFrame.exportableOnly`) and their exportability is not public:
    /// the target (then 1, and `tombstonedCount` is 0) or lineage siblings.
    /// Untouched and never named; zero when the frame was not exportable-only.
    public let skippedNotExportable: Int
    /// Records tombstoned: the target and every scrubbed sibling (LocusKit
    /// `ExpungeOutcome.scrubbedIDs.count`). Zero when the target was skipped.
    public let tombstonedCount: Int

    public init(refusedSiblingIDs: [String], skippedAboveUnlock: Int,
                skippedNotExportable: Int, tombstonedCount: Int) {
        self.refusedSiblingIDs = refusedSiblingIDs
        self.skippedAboveUnlock = skippedAboveUnlock
        self.skippedNotExportable = skippedNotExportable
        self.tombstonedCount = tombstonedCount
    }
}
