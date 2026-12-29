// RowState.swift
//

// The three pure-data row lifecycle types (RowVerb, RowStateError: own files):
//   - RowState — the ten cookbook §2.3 / §9.1 scale-gapped states
//   - RowVerb  — the type-layer closed set of twelve verbs (SPEC I-22),
//                not the cookbook §9.2 alphabet or §10 nine verbs;
//                no mapping between these sets is defined here
//   - RowStateError — typed error variant returned by automaton validation
//
// The transition table and the validate/check-forbidden logic are owned by
// SubstrateLib's RowStateAutomaton.swift: compute, not data, so they live
// there.

import Foundation

/// The ten row states per cookbook §9.1 / §2.3 with explicit
/// scale-gapped raw values per the §2.8 verification table. The
/// cluster boundaries at 0 / 16 / 32 are chosen so cluster
/// membership is a single shift-and-mask:
/// `cluster(s) = (s >> 4) & 0x3`.
///
///   Cluster A (active / becoming):       active=0, pending=1,
///                                        contested=2, accepted=3
///   Cluster B (superseded / historical): superseded=16, decayed=17,
///                                        withdrawn=18, expired=19
///   Cluster C (terminal):                rejected=32, tombstoned=33
public enum RowState: UInt8, Sendable, Codable, CaseIterable {
    /// Visible and current (most rows start here).
    case active      = 0
    /// Freshly captured proposal awaiting confirmation.
    case pending     = 1
    /// Multiple replicas disagree.
    case contested   = 2
    /// Captured AND explicitly accepted (audit-grade).
    case accepted    = 3
    /// Replaced by a successor row.
    case superseded  = 16
    /// Matrix decay reduced confidence below threshold.
    case decayed     = 17
    /// Explicit retraction by user/agent.
    case withdrawn   = 18
    /// TTL elapsed.
    case expired     = 19
    /// Captured but explicitly rejected on review.
    case rejected    = 32
    /// Hard-deleted (rare; legal compliance only).
    case tombstoned  = 33
}
