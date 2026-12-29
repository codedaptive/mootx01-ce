// derivation_sync_storage/construct.rs — the DerivationSyncStorage constructor and the failure
// reporter override.

use super::{DerivationSyncStorage, FailureReporter, Inner, SourceAccess};
use persistence_kit::Storage;
use std::sync::Arc;

impl DerivationSyncStorage {
    /// Wraps storage with an access check and the default `eprintln` failure reporter.
    pub fn with_source_access(base: Arc<dyn Storage>, access: Arc<SourceAccess>) -> Self {
        Self { inner: Arc::new(Inner { base, access,
            reporter: Arc::new(|failure| eprintln!("GeniusLocusKit derivation sync failure: {failure:?}")) }) }
    }
    /// Replaces the default failure reporter for observers created from this wrapper.
    pub fn with_failure_reporter(self, reporter: Arc<FailureReporter>) -> Self {
        Self { inner: Arc::new(Inner { base: self.inner.base.clone(), access: self.inner.access.clone(), reporter }) }
    }
}
