// RowVerb.swift

import Foundation

/// Type-layer closed set of twelve mutations (SUBSTRATETYPES_SPEC I-22).
/// Neither the cookbook §9.2 input alphabet nor the §10 nine verbs; no
/// mapping between these sets is defined here.
public enum RowVerb: String, Sendable, Codable, CaseIterable {
    /// Initial creation.
    case capture
    /// First read after capture.
    case observe
    /// Edit an existing row.
    case mutate
    /// User/agent withdraws the row.
    case retract
    /// Pending → active or active → accepted.
    case promote
    /// Mark as rejected.
    case reject
    /// Replaced by a successor.
    case supersede
    /// Matrix decay below threshold.
    case decay
    /// TTL elapsed.
    case expire
    /// Replica disagreement detected.
    case contest
    /// Disagreement resolved.
    case resolveContest
    /// Legal-compliance hard delete.
    case tombstone
}
