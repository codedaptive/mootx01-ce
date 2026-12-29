//! The artifact validator `DerivationStore::prepare` calls on assembled artifacts.

use crate::derivations::*;

pub type DerivationArtifactValidator<'a> = dyn Fn(
    &DerivationResult,
    &std::collections::BTreeMap<String, Vec<u8>>,
    &DerivationSourceSnapshot,
) -> Result<bool, DerivationStoreError> + Send + Sync + 'a;
