use std::collections::BTreeMap;

use super::{template_canonical, template_normalized, template_projection, valid_template_variant, FactTemplateLibrary};
use crate::{CanonicalFactValue, FactAssertionKind, FactCandidate};

/// A storage guard, independent of model selection. It never infers or
/// repairs fields. The payload must come from `library` (same digest), carry
/// each of its template's `fixed` words exactly, and have every other
/// non-empty field in the source (a fixed word need not appear in the text);
/// the candidate must carry exactly its projection. Swift:
/// `FactTemplateProjection.validate(candidate:value:source:library:)`.
pub fn validate_template_candidate(
    candidate: &FactCandidate,
    value: &CanonicalFactValue,
    source: &str,
    library: &FactTemplateLibrary,
) -> bool {
    let Some(p) = &value.template_payload else {
        return false;
    };
    let (s, predicate, o) = template_projection(p, library);
    let normalized = template_normalized(source);
    let empty = BTreeMap::new();
    let fixed = library.templates.get(&p.template).map_or(&empty, |d| &d.fixed);
    valid_template_variant(p)
        && fixed.iter().all(|(field, word)| p.fields.get(field) == Some(word))
        && p.bit.map_or(true, |bit| (0..=FactTemplateLibrary::MAXIMUM_BIT).contains(&bit))
        && !p.library_digest.is_empty()
        && p.library_digest == library.digest
        && !p.parent.is_empty()
        && !p.source_row_id.is_empty()
        && !s.is_empty()
        && !o.is_empty()
        && candidate.subject == s
        && candidate.predicate == predicate
        && candidate.object == o
        && candidate.assertion_kind == FactAssertionKind::Asserted
        && !candidate.evidence_quote.is_empty()
        && normalized.contains(&template_normalized(&candidate.evidence_quote))
        && p.fields
            .iter()
            .all(|(k, v)| fixed.contains_key(k) || v.is_empty() || normalized.contains(&template_normalized(v)))
        && template_canonical(p.clone(), library).as_ref() == Some(value)
}
