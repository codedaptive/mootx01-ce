// WingLexiconMutationObserver: makes one collect-then-fold session per source transaction.

use std::collections::BTreeMap;

use corpus_kit_providers::wing_lexicon_store::WingLexiconStore;

use super::WingLexiconMutationSession;

/// Makes one collect-then-fold session per source transaction.
pub(crate) struct WingLexiconMutationObserver { pub(crate) store: std::sync::Arc<WingLexiconStore> }
impl locus_kit::source_mutation::SourceMutationObserver for WingLexiconMutationObserver {
    fn session(&self) -> std::sync::Arc<dyn locus_kit::source_mutation::SourceMutationSession> {
        std::sync::Arc::new(WingLexiconMutationSession { store: self.store.clone(), changes: std::sync::Mutex::new(BTreeMap::new()) })
    }
}
