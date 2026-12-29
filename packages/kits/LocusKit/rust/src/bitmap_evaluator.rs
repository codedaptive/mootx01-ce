//! Bitmap query engine. Compiles a [`crate::filter::RecallFrame`]'s filter chain into the
//! bitmap operator primitives (see [`crate::bitmap_ops`]) and evaluates it against drawer rows.
//! Per spec § 7.9.
//!
//! The evaluator runs a four-stage pipeline against the pre-pruned candidate set the caller
//! hands it. The recall path (`Estate`'s `live_rows`) runs container fingerprint pruning
//! (step 1 below) FIRST via [`BitmapEvaluator::container_survives`] and passes in the
//! surviving rows, not the full corpus:
//!
//! 1. **Default insertion** (§ 7.9.5): prepend implicit filters for state (`CurrentlyBelieve`),
//!    trust (`Trustworthy`), sensitivity (`SensitivityAtMost(Elevated)`) and the recall tier
//!    (`CurrentAndVague`) when the caller did not constrain those concerns. Confirmation is not
//!    defaulted: unconfirmed captures are recallable unless the caller explicitly asks for
//!    `UserConfirmed`. Tombstone exclusion is always enforced and is independent of the chain
//!    (`STATE_TOMBSTONE = 33` rejected at the bitmap tier).
//! 2. **Bitmap-tier evaluation** (§ 7.9.2 / § 7.9.3): each `Filter` case compiles to a predicate
//!    over `(adjective_bitmap, operational_bitmap, provenance)` and is applied via the primitives
//!    in `bitmap_ops`. Historical reconstruction folds the row's audit log via
//!    `AuditLogFold::project_state_at` (cookbook § 5.3) when `frame.as_of` is `Some`; state is
//!    keyed on HLC.
//! 3. **Structured tier** (§ 7.9.4 step 3): `InRoom`, `InWing`, `LineageID`, `CreatedAfter`,
//!    `CreatedBefore`, `EventAfter`, `EventBefore`, `LatticeAnchor`, `LatticeUnder`,
//!    `WikidataConcept`.
//! 4. **Content tier** (§ 7.9.4 step 4): `ContentMatches` via a case-insensitive substring fold.
//!
//! Container pruning (§ 7.9.4 step 1) is exposed via [`BitmapEvaluator::container_survives`].
//! It tests the chain's set-bit filters against a container's OR fingerprint (spec § 11.5), so a
//! container whose fingerprint lacks a required bit is dropped before its rows are fetched. The
//! test is sound (never drops a container holding a match) and conservative (prunes only on
//! set-bit filters such as `HasFeatureFlag`; threshold filters cannot prune through an OR and
//! fall through to the per-row scan).
//!
//! The evaluator is synchronous: it returns `Result<Vec<Drawer>, LocusKitError>`.

use std::collections::BTreeMap;

use crate::adjectives::AdjectiveExportability;
use crate::bitmap_ops::{and_mask, shift_extract, threshold_compare, ThresholdOp};
use crate::container_fingerprint_store::ContainerFingerprint;
use crate::declared_state_raws;
use crate::drawer::Drawer;
use crate::drawer_store::DrawerStore;
use crate::error::LocusKitError;
use crate::filter::{Filter, Ordering, RecallFrame, StateCluster};
use crate::provenance::Confirmation;

mod bit_layout;
mod bitmap_evaluation_result;
mod bitmap_evaluator_struct;
mod bitmap_tier;
mod container_pruning;
mod content_tier;
mod default_insertion;
mod evaluate;
mod evaluate_one;
mod evaluate_with_chain;
mod ordering;
mod reconstruct_at;
mod structured_tier;

pub use bitmap_evaluation_result::BitmapEvaluationResult;
pub use bitmap_evaluator_struct::BitmapEvaluator;

#[cfg(test)]
mod tests;
