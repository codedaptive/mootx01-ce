// EstateCoordinator::fold_wing_lexicon_mutation: marks the wings a drawer mutation touched dirty.

use std::collections::BTreeSet;

use crate::signal_read::{signal_underlying, SignalReadError};
use crate::{EstateCoordinator, EstateHandle};
use corpus_kit_providers::wing_lexicon_store::WingLexiconStore;

impl EstateCoordinator {
    pub fn fold_wing_lexicon_mutation(&self, handle: &EstateHandle,
        previous: Option<&locus_kit::drawer::Drawer>, current: Option<&locus_kit::drawer::Drawer>, now_millis: i64)
        -> Result<(), SignalReadError> {
        let Some(corpus) = self.corpus_for(handle) else { return Ok(()); };
        let estate = self.estate_for(handle).map_err(signal_underlying)?;
        if estate.has_source_mutation_observer() { return Ok(()); }
        let (storage, _, _) = corpus.scoped_lsa_resources();
        let store = WingLexiconStore::new(storage.clone());
        let wing = |row: Option<&locus_kit::drawer::Drawer>| -> Result<Option<String>, SignalReadError> {
            let Some(row) = row else { return Ok(None); };
            let Some(nodes) = estate.node_store() else { return Ok(None); };
            let mut id = uuid::Uuid::parse_str(&row.parent_node_id).ok();
            while let Some(node_id) = id {
                let Some(node) = nodes.get_node(node_id).map_err(signal_underlying)? else { break; };
                if node.depth == 1 { return Ok(Some(node.id.to_string())); }
                id = node.parent_id;
            }
            Ok(None)
        };
        let old_wing = wing(previous)?; let new_wing = wing(current)?;
        for wing_id in [old_wing.as_ref(), new_wing.as_ref()].into_iter().flatten().collect::<BTreeSet<_>>() {
            store.mark_dirty(wing_id, "nonAtomicBacking", now_millis / 1000)
                .map_err(|e| SignalReadError::Underlying(e.to_string()))?;
        }
        Ok(())
    }
}
