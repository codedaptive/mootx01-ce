// prepared_derivation_acceptance.rs: a validated acceptance awaiting publication.

use std::collections::BTreeMap;

use super::DerivationResult;

/// Only validation can construct a prepared acceptance; publication supplies its transaction.
#[derive(Clone, Debug)]
pub struct PreparedDerivationAcceptance {
    pub(crate) result: DerivationResult,
    pub(crate) artifacts: BTreeMap<String, Vec<u8>>,
    pub(crate) quality_rank: i64,
    /// The preparing policy's `active_provider_recipe_id`.
    pub(crate) active_provider_recipe_id: Option<String>,
}

impl PreparedDerivationAcceptance {
    pub fn result(&self) -> &DerivationResult { &self.result }
    pub fn artifacts(&self) -> &BTreeMap<String, Vec<u8>> { &self.artifacts }
    pub fn quality_rank(&self) -> i64 { self.quality_rank }
    pub fn active_provider_recipe_id(&self) -> Option<&str> { self.active_provider_recipe_id.as_deref() }
}
