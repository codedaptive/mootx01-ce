//! `fact_rejection_code`: the bounded rejection reason vocabulary.


// Finite diagnostic vocabulary; arbitrary provider/source strings collapse to other.
pub(super) fn fact_rejection_code(reason: &str) -> &'static str {
    // Family IDs/stages are diagnostic context, never unbounded persisted
    // keys. Accept both legacy group_failure:shape:code and staged receipts.
    if let Some(failure)=reason.strip_prefix("group_failure:") {
        return match failure.rsplit(':').next() {
            Some("unavailable")=>"groupFailureUnavailable",
            Some("invalidRequest")=>"groupFailureInvalidRequest",
            Some("inferenceFailed")=>"groupFailureInferenceFailed",
            Some("malformedResponse")=>"groupFailureMalformedResponse",
            Some("needsSubdivision")=>"groupFailureNeedsSubdivision",
            Some("timedOut")=>"groupFailureTimedOut",
            _=>"other",
        };
    }
    const CODES: &[&str] = &["missing_required_verbatim_field", "unvalidated_source_clause",
        "duplicate_model_candidate", "typed_field_not_verbatim_in_evidence", "unresolved_assertion_directness",
        "emptyValue", "unsupportedPredicate", "invalidCalendarValue", "responseIdentityMismatch",
        "sourceDigestMismatch", "tooManyCandidates", "emptyField", "fieldTooLong", "invalidConfidence",
        "evidenceNotFound", "evidenceOutsideSelectedSpans", "ambiguousEvidence", "unsupportedValues", "duplicate"];
    let normalized=reason.to_lowercase().replace('_', "");
    let normalized=normalized.strip_prefix("canonical").unwrap_or(&normalized);
    CODES.iter().copied().find(|code|code.to_lowercase().replace('_', "")==normalized).unwrap_or("other")
}
