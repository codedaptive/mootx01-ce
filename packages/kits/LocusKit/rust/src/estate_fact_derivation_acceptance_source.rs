//! The estate's install and probe of its store's acceptance source.

use std::sync::Arc;

use crate::fact_derivation_acceptance_source::FactDerivationAcceptanceSource;

impl crate::estate::Estate {
    /// Installs or clears the store's acceptance source and reports whether one
    /// is installed. Each read operation uses one snapshot of the source.
    pub fn install_fact_derivation_acceptance_source(&self, source: Option<Arc<dyn FactDerivationAcceptanceSource>>) -> bool {
        self.store.install_fact_derivation_acceptance_source(source)
    }

    /// Reports whether the store has an acceptance source installed.
    pub fn has_fact_derivation_acceptance_source(&self) -> bool {
        self.store.fact_derivation_acceptance_source().is_some()
    }
}
