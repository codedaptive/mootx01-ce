//! The trash seam used when a caller supplies none.

use crate::{TrashItem, retain_original};

/// The trash seam used when a caller does not supply one. There is no reliable
/// cross-platform Trash on the Rust targets, so this retains. `SwapOutcome` and
/// `SwapFiles` record which happened for the original and for each sibling, so a
/// caller never has to infer it from the target.
pub fn default_trash() -> TrashItem {
    Box::new(retain_original)
}
