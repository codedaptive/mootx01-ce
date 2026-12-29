//! `CoordinatorRecallLensLower`: the direct lower-kit adapter for v2 lens operations.

use std::sync::{Arc, Mutex};

use genius_locus_kit::EstateCoordinator;
use locus_kit::adjectives::AdjectiveSensitivity;

/// Direct adapter for v2 lens operations whose lower engines already
/// return typed data:
///
/// - `CognitionKit::run_keystones`
/// - `CognitionKit::run_constellation`
/// - `CognitionKit::run_free_association`
/// - `CognitionKit::run_bias`
/// - `CognitionKit::run_contradiction` (the content-cohesion engine)
/// - `CognitionKit::run_theme_weather`
/// - `CognitionKit::run_latent_themes`
/// - `CognitionKit::run_drift`
/// - `CognitionKit::run_trust_grounded_synthesis`
/// - `CognitionKit::run_partial_cue_recall`
/// - `CognitionKit::run_anticipate`
///
/// The coordinator is shared with the selected-estate authority.  Every lower
/// call uses `admission.estate_handle` and `admission.now_millis`; it never
/// performs name-based estate resolution.
///
/// `comparison_peers` is the closed set of estates `moot_lens_overlap` and
/// `moot_lens_divergence` may compare the selected estate with: the registered
/// peers (the registry's extras) and nothing else. The coordinator holds more
/// estates than that, because a mounted estate is opened into the same
/// coordinator but is not addressable from the wire; resolving a comparison id
/// against the coordinator's open handles would let a caller read a mount.
pub struct CoordinatorRecallLensLower {
    pub(super) coordinator: Arc<Mutex<EstateCoordinator>>,
    pub(super) comparison_peers: Vec<genius_locus_kit::handle::EstateHandle>,
    /// The caller's explicit sensitivity ceiling, set only by the first-party
    /// provider (Swift's lens context `maximumSensitivity`). `None` on the
    /// public lane, whose frame may still carry its grant ceiling.
    pub(super) maximum_sensitivity: Option<AdjectiveSensitivity>,
}
