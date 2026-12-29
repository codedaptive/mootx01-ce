//! `DiscardFault`: the discard test seam's type.

use std::sync::Arc;
use crate::derivations::DerivationStoreError;

/// Test seam: runs before every discard and fails it with an error. None in
/// the product.
pub(crate) type DiscardFault = Arc<dyn Fn(&str) -> Result<(), DerivationStoreError> + Send + Sync>;
