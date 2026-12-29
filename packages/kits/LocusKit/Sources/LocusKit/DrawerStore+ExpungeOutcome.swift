// DrawerStore+ExpungeOutcome.swift
//
// `DrawerStore.ExpungeOutcome`: what an expunge did.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Result of a lineage-wide gated expunge (`expungeGated`).
    ///
    /// The lineage is read inside the expunge's own transaction (LOCUSKIT_SPEC
    /// § 5 B-8b), so every field describes the lineage as the transaction saw
    /// it: a sibling filed before it is walked.
    ///
    /// The sensitivity rule (LOCUSKIT_SPEC § B-8c): a record
    /// above the caller's unlock (`sensitivityCeiling`, its tier read up by
    /// `AdjectiveSensitivity.upward(raw:)`) is skipped, left byte-identical and
    /// counted in `skippedAboveUnlock`. It is never named and never an error.
    /// A target above the unlock ends the operation: nothing is written, its
    /// lineage is not walked, `scrubbedIDs` is empty and `skippedAboveUnlock`
    /// is 1.
    ///
    /// The exportable-only posture (`exportableOnly`, the ARIA caller's
    /// exportable-only setting) is part of the same unlock: under it a record
    /// whose exportability is not public (bits 12-17 not exactly 32) is
    /// skipped, left byte-identical and counted in `skippedNotExportable`,
    /// never named. A non-public target ends the operation the same way
    /// (`skippedNotExportable` 1, nothing written).
    ///
    /// `refusedSiblingIDs` lists lineage members within the unlock that were
    /// not tombstoned, in walk order. A sibling is refused for one of three
    /// reasons: it was ever accepted (LOCUSKIT_SPEC § S-3 protects the row:
    /// accepted now, operational bit 31, or an accepted state in its audit
    /// trail); or its id is not a UUID, so it has no audit row key
    /// (LOCUSKIT_SPEC § 5 B-8b: the target is still tombstoned); or the gate refused the
    /// tombstone for another reason (a forbidden combination on a corrupt
    /// row). A refused sibling was left byte-identical (content, state, audit
    /// trail, and erasure-ledger absence), so a non-empty list, like a
    /// non-zero `skippedAboveUnlock` or `skippedNotExportable`, means the
    /// tombstone was partial and the caller must not assume the whole lineage
    /// was tombstoned.
    ///
    /// `scrubbedIDs` is the target, then every sibling the expunge scrubbed
    /// (gated and tombstoned, or already tombstoned and re-zeroed), in walk
    /// order. It is the set a caller fans its cross-kit deletes out over; a
    /// caller never re-reads the lineage after the expunge to find it.
    public struct ExpungeOutcome: Sendable {
        /// The target drawer's gate-produced audit event when
        /// `sealAudit` was false (returned for deferred sealing);
        /// nil when the event was sealed atomically inside the
        /// transaction, or when the target was skipped above the
        /// caller's unlock (no event was produced).
        public let auditEvent: AuditEvent?
        /// IDs of lineage siblings within the unlock that were not
        /// tombstoned (S-3, id- or gate-refused), in walk order.
        public let refusedSiblingIDs: [String]
        /// The target, then every sibling scrubbed, in walk order. Empty
        /// when the target was skipped (above the caller's unlock, or not
        /// public under the exportable-only posture).
        public let scrubbedIDs: [String]
        /// Records skipped because their tier, read up, is above the
        /// caller's unlock: the target (then 1 and nothing else happened)
        /// or lineage siblings. Zero means nothing was skipped.
        public let skippedAboveUnlock: Int
        /// Records within the tier unlock skipped because the caller is
        /// exportable-only and their exportability is not public: the
        /// target (then 1 and nothing else happened) or lineage siblings.
        /// Always zero when `exportableOnly` was false.
        public let skippedNotExportable: Int
    }
}
