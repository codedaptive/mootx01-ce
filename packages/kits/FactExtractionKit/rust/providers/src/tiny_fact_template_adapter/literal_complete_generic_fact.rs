use fact_extraction_kit::{
    CanonicalFactInput, CanonicalFactModality, CanonicalFactNormalizer, CanonicalFactPolarity, FactAssertionKind,
    FactCandidate, ShapedFactRequest,
};

use super::native_source_lines::native_source_lines;
use super::native_text::{native_name, native_safe_body, native_words, scope_marker};

/// Tiny sometimes copies the complete predicate phrase into `fact`. Bind that
/// phrase as written rather than synthesizing a second copula. Adjacency is
/// mandatory: merely mentioning two values in the same sentence is not proof.
pub(super) fn literal_complete_generic_fact(subject: &str, value: &str, request: &ShapedFactRequest)
    -> Result<(FactCandidate, fact_extraction_kit::CanonicalFactValue), String> {
    let reject = || "unvalidated_source_clause".to_owned();
    if !native_name(subject) || ["I", "My", "Me", "User", "Assistant"].contains(&subject)
        || scope_marker(subject) || scope_marker(value)
        || native_words(value).iter().any(|word| ["not", "may"].contains(&word.as_str()))
        || request.source_context.as_deref().is_some_and(|context| !context.trim().is_empty())
        || !["is ", "has ", "was ", "had ", "works ", "worked ", "studies ", "studied ",
            "holds ", "held ", "lives ", "lived ", "owns ", "owned "].iter().any(|verb| value.starts_with(verb)) {
        return Err(reject());
    }
    let (quote, attribution) = crate::specialized_fact_templates::bind_exact_values(request, subject, value)
        .map_err(|_| reject())?;
    if request.attribution.as_deref().map(str::trim)
        .is_some_and(|requested| !requested.is_empty() && requested != attribution) {
        return Err(reject());
    }
    if !quote.contains(subject) || quote.match_indices(subject).count() != 1 || quote.ends_with('?')
        || !native_source_lines(&request.request.source_text).iter().any(|line|
            !line.scoped && native_safe_body(line.body)
                && request.request.source_text[line.start..line.end].contains(&quote)) {
        return Err(reject());
    }
    let quote_lines = native_source_lines(&quote);
    let [line] = quote_lines.as_slice() else { return Err(reject()); };
    let clause = line.body.trim().trim_end_matches(['.', '!']).trim_end();
    if scope_marker(clause) { return Err(reject()); }
    let (prefix, rest) = clause.split_once(subject).ok_or_else(reject)?;
    let prefix = prefix.trim().trim_end_matches(',').trim_end();
    if !prefix.is_empty() && !prefix.strip_prefix("My ").is_some_and(|relation|
        ["niece", "nephew", "cousin", "dad", "father", "mother", "mom", "sister", "brother",
         "boss", "coworker", "colleague", "friend", "son", "daughter", "husband", "wife", "partner"].contains(&relation)) {
        return Err(reject());
    }
    if !rest.chars().next().is_some_and(|ch| ch.is_whitespace() || ch == ',') { return Err(reject()); }
    let rest = rest.trim_start();
    let rest = if let Some(after_comma) = rest.strip_prefix(',') {
        if !after_comma.chars().next().is_some_and(char::is_whitespace) { return Err(reject()); }
        after_comma.trim_start()
    } else { rest };
    // Preserve the complete verb-bearing value; do not drop qualifications,
    // negation, trailing clauses, or substitute a different actor.
    if rest != value || native_words(clause).iter().any(|word| word == "not") {
        return Err(reject());
    }
    crate::specialized_fact_templates::check_evidence_scope(&quote, subject, value, "asserted")?;
    let (evidence, proof) = crate::specialized_fact_templates::bind_native_evidence(
        request, &quote, subject, value, &attribution)?;
    let candidate = FactCandidate { subject: subject.into(), predicate: "other_fact".into(), object: value.into(),
        evidence_quote: evidence, confidence: 0.5, assertion_kind: FactAssertionKind::Asserted,
        search_aliases: Vec::new(), source_attribution_proof: proof };
    let canonical = CanonicalFactNormalizer::normalize(CanonicalFactInput { candidate: &candidate,
        polarity: CanonicalFactPolarity::Positive, modality: CanonicalFactModality::Factual,
        attribution: (!attribution.is_empty()).then_some(attribution) })
        .map_err(|reason| format!("canonical_{reason:?}"))?;
    Ok((candidate, canonical))
}
