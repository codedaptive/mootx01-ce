use super::all_in;
use crate::error::CorpusKitResult;
use persistence_kit::RowStore;
use std::collections::BTreeMap;
use substrate_types::hlc::HLC;

pub(crate) fn folded_in(rows: &dyn RowStore) -> CorpusKitResult<BTreeMap<String, HLC>> {
    let mut folded = BTreeMap::new();
    for (source, stamp) in all_in(rows)? {
        folded.entry(source).and_modify(|held: &mut HLC| *held = (*held).max(stamp)).or_insert(stamp);
    }
    Ok(folded)
}
