use genius_locus_kit::derivations::WorkKey;
use locus_kit::id_binding::text_id_spellings;
use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

/// Whether a pointer under `current_revision` names a stored result for
/// `work`'s source revision, the source id in any of its spellings: the duty
/// files a re-derive under the drawer's stored id, which may differ from the
/// retired key's. A dangling pointer (its result row gone by sync) does not
/// count, so the source is still marked.
pub(crate) fn has_current_result(rows: &dyn RowStore, work: &WorkKey, current_revision: &str) -> Result<bool, String> {
    for spelling in text_id_spellings(&work.source_revision.source_id) {
        let mut current_work = work.clone();
        current_work.target_policy_revision = current_revision.to_string();
        current_work.source_revision.source_id = spelling;
        let pointer = rows.query("derivation_acceptance", Some(&StoragePredicate::Eq(
            Column::new("derivation_acceptance", "work_key_digest"), TypedValue::Text(current_work.digest().map_err(|e| e.to_string())?))),
            &[], Some(1), None).map_err(|e| e.to_string())?.into_iter().next();
        let Some(TypedValue::Text(result_id)) = pointer.as_ref().and_then(|pointer| pointer.get("result_id")) else { continue };
        if rows.count("derivation_results", Some(&StoragePredicate::Eq(
            Column::new("derivation_results", "id"), TypedValue::Text(result_id.clone())))).map_err(|e| e.to_string())? > 0 {
            return Ok(true);
        }
    }
    Ok(false)
}
