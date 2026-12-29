use super::check_evidence_scope::check_evidence_scope;
use super::check_scope_flags::check_scope_flags;

/// A generic fact can be a complete copied proposition, including its own
/// negation. Scope outside that proposition still constrains its assertion.
/// Typed relations retain the existing value-level contradiction checks.
/// Its only callers are the tests in `evidence_scope_regressions`, so it is compiled for them alone.
#[cfg(test)]
pub(crate) fn check_predicate_evidence_scope(evidence: &str, subject: &str, value: &str, status: &str, predicate: &str)
    -> Result<(), String> {
    if predicate != "other_fact" || !matches!(status, "asserted" | "quoted") {
        return check_evidence_scope(evidence, subject, value, status);
    }
    let claim = value.trim_end().trim_end_matches(['.', '!', '?', '。', '！', '？']);
    if claim.is_empty() { return check_evidence_scope(evidence, subject, value, status); }
    // Locate the original sentence before splitting contrastive negatives.
    // That split is useful for typed values but destroys a copied whole claim.
    let mut matching = Vec::new();
    for sentence in evidence.split(['.', '!', '?', '。', '！', '？', '\n']) {
        let sentence = sentence.trim();
        let Some(prefix) = sentence.strip_suffix(claim) else { continue; };
        let prefix = prefix.trim();
        // The whole source sentence must be copied. A literal header is the
        // sole allowed prefix; this helper does not check binding or speaker proof.
        // Other prefixes (reported, imagined, negated) are not matched here and go to `check_evidence_scope`.
        let header = prefix.strip_suffix(':').is_some_and(|label|
            !label.trim().is_empty() && label.trim().chars().all(|ch| ch.is_alphabetic() || ch == '_' || ch == '-'));
        if prefix.is_empty() || header { matching.push(sentence); }
    }
    let [sentence] = matching.as_slice() else {
        return check_evidence_scope(evidence, subject, value, status);
    };
    let residual = sentence.replace(claim, "").replace(subject, "").to_lowercase()
        .replace("n’t", " not").replace("n't", " not");
    check_scope_flags(sentence, &residual, status, Some(claim))
}
