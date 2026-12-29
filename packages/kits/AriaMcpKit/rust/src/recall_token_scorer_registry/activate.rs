//! `activate`: register an estate's token scorer, replacing any earlier one.
use std::sync::Arc;
use context_distill_lib::learned_evidence_compression::TokenScorer;
use genius_locus_kit::EstateHandle;

use super::locked;

pub fn activate(handle:EstateHandle,scorer:Arc<dyn TokenScorer>) {
    locked().insert(handle,scorer);
}
