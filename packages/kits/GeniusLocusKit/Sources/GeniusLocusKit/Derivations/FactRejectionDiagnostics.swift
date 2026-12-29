import Foundation

/// Finite diagnostic vocabulary: never persist arbitrary provider text as a reason key.
enum FactRejectionDiagnostics {
    static let codes = ["missing_required_verbatim_field", "unvalidated_source_clause",
        "duplicate_model_candidate", "typed_field_not_verbatim_in_evidence", "unresolved_assertion_directness",
        "emptyValue", "unsupportedPredicate", "invalidCalendarValue", "responseIdentityMismatch",
        "sourceDigestMismatch", "tooManyCandidates", "emptyField", "fieldTooLong", "invalidConfidence",
        "evidenceNotFound", "evidenceOutsideSelectedSpans", "ambiguousEvidence", "unsupportedValues", "duplicate"]
    static func code(_ reason: String) -> String {
        if reason.hasPrefix("group_failure:") {
            switch reason.split(separator: ":", omittingEmptySubsequences: false).last {
            case "unavailable": return "groupFailureUnavailable"
            case "invalidRequest": return "groupFailureInvalidRequest"
            case "inferenceFailed": return "groupFailureInferenceFailed"
            case "malformedResponse": return "groupFailureMalformedResponse"
            case "needsSubdivision": return "groupFailureNeedsSubdivision"
            case "timedOut": return "groupFailureTimedOut"
            default: return "other"
            }
        }
        var normalized = reason.lowercased().replacingOccurrences(of: "_", with: "")
        if normalized.hasPrefix("canonical") { normalized.removeFirst("canonical".count) }
        return codes.first { $0.lowercased().replacingOccurrences(of: "_", with: "") == normalized } ?? "other"
    }
}
