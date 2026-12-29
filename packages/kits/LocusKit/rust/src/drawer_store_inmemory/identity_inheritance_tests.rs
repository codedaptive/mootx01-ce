// codechi:test zit
//! The assignment rule behind `inherit_stored_fact_identities` (LOCUSKIT_SPEC
//! § FACT_EXTRACTION, Identity refresh).
use super::*;

#[test]
fn a_matching_active_row_lends_its_id_and_history_fields() {
    let result = assign_stored_fact_identities(&[candidate("minted", 0, 10)], &[active("stored")], &bound(&["stored"]));
    assert_eq!(result[0].id, "stored");
    assert_eq!((result[0].filed_at, result[0].added_by.as_str()), (FILED, "first-pass"));
    assert_eq!((result[0].extractor_model_id.as_str(), result[0].extraction_schema_version.as_str()), ("second", "v2"));
}

#[test]
fn assignment_is_one_to_one_active_before_withdrawn_then_the_same_span() {
    let rows = [stored("withdrawn", 18, "v1", "digest", 0, 10),
        stored("active-other-span", 0, "v1", "digest", 20, 30), active("active")];
    let result = assign_stored_fact_identities(
        &[candidate("b-minted", 0, 10), candidate("a-minted", 0, 10), candidate("c-minted", 0, 10)], &rows,
        &bound(&["withdrawn", "active-other-span", "active"]));
    assert_eq!(result.iter().map(|fact| fact.id.as_str()).collect::<Vec<_>>(),
        vec!["active-other-span", "active", "withdrawn"]);
    assert_eq!(result[2].filed_at, CANDIDATE_NOW, "a withdrawn match lends only its id");
}

#[test]
fn a_fact_whose_own_id_is_stored_keeps_it_and_reserves_that_row() {
    let result = assign_stored_fact_identities(&[candidate("other", 0, 10), candidate("stored", 0, 10)], &[active("stored")],
        &bound(&["stored"]));
    assert_eq!(result.iter().map(|fact| fact.id.as_str()).collect::<Vec<_>>(), vec!["other", "stored"]);
}

#[test]
fn other_work_key_unbound_manual_other_state_and_other_digest_rows_are_not_matched() {
    // "unbound" has no binding at all, "other-work-key" one of another key:
    // neither is in `bound_ids`.
    let rows = [active("other-work-key"), active("unbound"), stored("manual", 0, "", "digest", 0, 10),
        stored("expired", 19, "v1", "digest", 0, 10), stored("old-digest", 0, "v1", "other", 0, 10)];
    let result = assign_stored_fact_identities(&[candidate("minted", 0, 10)], &rows,
        &bound(&["manual", "expired", "old-digest"]));
    assert_eq!(result[0].id, "minted");
}

#[test]
fn the_refresh_reason_matches_the_swift_text() {
    let row = active("stored");
    let mut fact = candidate("stored", 0, 10);
    fact.extractor_provider_id = "p".into(); fact.extractor_model_version = "1".into();
    let reason = refresh_reason(&row, &fact, 1 << 10, 6 << 10, "result-1", Some("result-2"));
    assert_eq!(reason, "refreshed by grounded extraction generation: result result-1 -> result-2, \
        confidence band 1 -> 6, extractor |first||v1 -> p|second|1|v2");
}
