use super::{stored_fact, ERASURES_TABLE};
use crate::error::CorpusKitResult;
use crate::store_unavailable::store_unavailable;
use persistence_kit::RowStore;
use substrate_types::hlc::HLC;

pub(super) fn all_in(rows: &dyn RowStore) -> CorpusKitResult<Vec<(String, HLC)>> {
    let mut facts = rows.query(ERASURES_TABLE, None, &[], None, None).map_err(|e| store_unavailable("erasure facts read", e))?
        .iter().map(|row| stored_fact(&row.values)).collect::<CorpusKitResult<Vec<_>>>()?;
    facts.sort();
    Ok(facts)
}
