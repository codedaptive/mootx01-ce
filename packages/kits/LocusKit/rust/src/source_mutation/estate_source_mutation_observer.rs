use super::SourceMutationObserver;
use std::sync::Arc;

impl crate::estate::Estate {
    pub fn install_source_mutation_observer(&self, backing: &Arc<dyn persistence_kit::Storage>, observer: Arc<dyn SourceMutationObserver>) -> bool {
        let shared = self.store.storage().is_some_and(|source| Arc::ptr_eq(&source, backing));
        if !shared { self.store.set_source_mutation_observer(None); return false; }
        self.store.set_source_mutation_observer(Some(observer))
    }
    pub fn has_source_mutation_observer(&self) -> bool { self.store.has_source_mutation_observer() }
}
