//! Stored fact identity matching and the refresh audit reason.
use super::*;

// ── Identity refresh (LOCUSKIT_SPEC § FACT_EXTRACTION, Identity refresh) ──
//
// A re-extraction that produces a claim already stored for the source keeps
// the stored row: the new fact takes the stored id before its artifact is
// digested (`inherit_stored_fact_identities`), and publication refreshes the
// row in place (`DrawerStoreCore::refresh_stored_fact`) with one audit entry.

/// The stored state of a machine fact a refresh may write: an extracted fact
/// (non-empty extraction schema) that is currently believed (declared Cluster
/// A, raws 0-3). A withdrawn row (raw 18, a user decline or an earlier machine
/// replacement) and every other retired state, undeclared raws included, are
/// left as they are.
pub(super) fn is_refreshable_fact_row(row: &StorageRow) -> bool {
    !string_value_of(row.get("extractionSchemaVersion")).is_empty()
        && declared_state_raws::is_currently_believed(i64_value_of(row.get("adjectiveBitmap")) & 63)
}

/// True when the stored row and `fact` name the same grounded claim: the same
/// source identity (`id_key`), with byte-equal source digest, subject, predicate,
/// object and evidence quote.
pub(super) fn same_stored_claim(row: &StorageRow, fact: &KGFact) -> bool {
    id_key(&storage_id_text(row.get("sourceDrawerID")).unwrap_or_default()) == id_key(&fact.source_drawer_id)
        && string_value_of(row.get("subject")) == fact.subject
        && string_value_of(row.get("predicate")) == fact.predicate
        && string_value_of(row.get("object")) == fact.object
        && string_value_of(row.get("evidenceQuote")) == fact.evidence_quote
        && string_value_of(row.get("sourceDigest")) == fact.source_digest
}

/// The audit reason of a refresh, formatted as
/// `refreshed by grounded extraction generation: result
/// <old> -> <new>, confidence band <old> -> <new>, extractor <old> -> <new>`,
/// where the old result is `stored_result` (the marker, or the stale binding a
/// repair moves), a missing result reads `none`, the band is the raw 3-bit value of
/// bits 10-12 and an extractor is provider, model, version and extraction
/// schema joined by `|`. The Swift `refreshReason` writes the same text, so the audit
/// reason is identical in both ports.
pub(crate) fn refresh_reason(row: &StorageRow, fact: &KGFact, stored_op: i64, refreshed_op: i64,
    stored_result: &str, result_id: Option<&str>) -> String {
    let old_extractor = [string_value_of(row.get("extractorProviderID")), string_value_of(row.get("extractorModelID")),
        string_value_of(row.get("extractorModelVersion")), string_value_of(row.get("extractionSchemaVersion"))].join("|");
    let new_extractor = [fact.extractor_provider_id.as_str(), fact.extractor_model_id.as_str(),
        fact.extractor_model_version.as_str(), fact.extraction_schema_version.as_str()].join("|");
    format!("refreshed by grounded extraction generation: result {} -> {}, confidence band {} -> {}, extractor {} -> {}",
        if stored_result.is_empty() { "none" } else { stored_result }, result_id.unwrap_or("none"),
        bit_field::extract_field(stored_op, 10, 3), bit_field::extract_field(refreshed_op, 10, 3),
        old_extractor, new_extractor)
}

/// The assignment rule of `inherit_stored_fact_identities` over rows already
/// read; `bound_ids` are the
/// fact ids bound to the publication's work key. A stored row matches when it
/// is a machine fact (non-empty extraction schema) bound to that work key (the
/// same task, semantic recipe, catalog, target policy and source revision, so a
/// typed and an untyped result never take each other's rows), currently
/// believed (declared Cluster A, raws 0-3) or withdrawn (raw 18), with the same
/// source, source digest, subject, predicate, object and evidence quote. One to
/// one and deterministic: a fact whose own id is already stored for the source
/// keeps it; every other fact, in id order, takes the best unclaimed match
/// (active before withdrawn, then the same UTF-8 span, then the same template
/// mask, then the lower id). An active match lends the id and the history
/// fields (`KGFact::with_inherited_identity`), a withdrawn match only the id.
pub(crate) fn assign_stored_fact_identities(facts: &[KGFact], rows: &[StorageRow],
    bound_ids: &std::collections::HashSet<String>) -> Vec<KGFact> {
    let stored_ids: std::collections::HashSet<String> = rows.iter().map(|row| string_value_of(row.get("id"))).collect();
    let mut claimed: std::collections::HashSet<String> = facts.iter().map(|fact| fact.id.clone())
        .filter(|id| stored_ids.contains(id)).collect();
    let withdrawn = State::Withdrawn.raw_value();
    let matchable: Vec<(KGFact, bool)> = rows.iter().filter_map(|row| {
        let state = i64_value_of(row.get("adjectiveBitmap")) & 63;
        let bound = bound_ids.contains(&string_value_of(row.get("id")));
        (!string_value_of(row.get("extractionSchemaVersion")).is_empty() && bound
            && (declared_state_raws::is_currently_believed(state) || state == withdrawn))
            .then(|| (kg_fact_from_row(row), state != withdrawn))
    }).collect();
    let mut inherited = facts.to_vec();
    let mut order: Vec<usize> = (0..facts.len()).filter(|&index| !claimed.contains(&facts[index].id)).collect();
    order.sort_by(|&a, &b| facts[a].id.cmp(&facts[b].id));
    for index in order {
        let candidate = &facts[index];
        let rank = |stored: &(KGFact, bool)| (
            if stored.1 { 0 } else { 1 },
            if stored.0.evidence_start_utf8_byte == candidate.evidence_start_utf8_byte
                && stored.0.evidence_end_utf8_byte == candidate.evidence_end_utf8_byte { 0 } else { 1 },
            if stored.0.template_bitmap == candidate.template_bitmap { 0 } else { 1 },
            stored.0.id.clone());
        let best = matchable.iter().filter(|(stored, _)| !claimed.contains(&stored.id)
            && id_key(&stored.source_drawer_id) == id_key(&candidate.source_drawer_id) && stored.source_digest == candidate.source_digest
            && stored.subject == candidate.subject && stored.predicate == candidate.predicate
            && stored.object == candidate.object && stored.evidence_quote == candidate.evidence_quote)
            .min_by_key(|stored| rank(stored));
        let Some((stored, active)) = best else { continue };
        claimed.insert(stored.id.clone());
        inherited[index] = if *active { candidate.with_inherited_identity(stored) } else { candidate.with_id(&stored.id) };
    }
    inherited
}
