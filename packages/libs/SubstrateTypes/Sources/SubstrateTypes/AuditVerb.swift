// AuditVerb.swift

import Foundation

/// Mutation kinds an `AuditEntry` records. Not the cookbook § 10 nine-verb
/// set; `RowVerb` is the row automaton's verb type.
public enum AuditVerb: String, Sendable, Codable {
    case capture
    case mutate
    case retract
    case sync
    case pair
    case unpair
    case derive
    case decay
    case promote
    case migrate            // schema migration (cookbook § 16)
    case dreamCompact       // dreaming-daemon § 15 compaction
}
