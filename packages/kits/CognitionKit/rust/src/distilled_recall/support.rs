//! Test setup for distilled_recall: the fixed clock, default limits, recording scorer and estate helpers.

use context_distill_lib::complete_content::ReferenceExpansionLimits;
use context_distill_lib::learned_evidence_compression::{TokenScoreRequest, TokenScoreResult, TokenScorer};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::{
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::OwnerCredentials,
};
use std::sync::{Arc, Mutex};

pub(super) const NOW: i64 = 1_700_000_000;

/// Bounds the existing tests pass explicitly: the same values as the Swift
/// default settings (8_388_608 bytes, ratio 64). v23 does not read the
/// bounds, so the tests' expectations hold for any value.
pub(super) fn default_limits() -> ReferenceExpansionLimits {
    ReferenceExpansionLimits::new(8_388_608, 64)
}

/// Recording `TokenScorer` double for the learned seam. It records the
/// `(block_id, deadline_millis)` of each `score` request, then refuses, so
/// the recipe takes its documented fallback. `count_budget_tokens` and
/// `score_llmlingua` keep their defaults (`Ok(None)`), so the compressor
/// counts words and reaches `score`.
#[derive(Default)]
pub(super) struct RecordingRefusingScorer {
    pub(super) requests: Mutex<Vec<(String, i64)>>,
}

impl TokenScorer for RecordingRefusingScorer {
    fn score(&self, request: &TokenScoreRequest) -> Result<TokenScoreResult, String> {
        self.requests
            .lock()
            .expect("recorder lock")
            .push((request.block_id.clone(), request.deadline_millis));
        Err("recording scorer refused the request".into())
    }
}

pub(super) fn open_estate() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).expect("store"));
    let handle = coord
        .open(store, OwnerCredentials::new("dr-tests"), 0, i64::MAX)
        .expect("open");
    coord.seed_default_wings(&handle, NOW).expect("seed");
    (coord, handle)
}

pub(super) fn capture(coord: &EstateCoordinator, h: &EstateHandle, content: &str) -> String {
    let frame = locus_kit::frames::CaptureFrame::new(
        content,
        locus_kit::drawer_operational::CaptureChannel::Typed,
        "notes",
        locus_kit::estate_types::LatticeAnchor::udc("0"),
        "dr-tests",
        "test-v1",
    );
    coord.capture(h, frame, NOW).expect("capture").id
}
