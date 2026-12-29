//! `build` with native recall compression compiled in: the scorer loads
//! through the process model runtime.
use std::{path::Path,sync::Arc};
use context_distill_lib::learned_evidence_compression::TokenScorer;
use super::build_with::build_with;

pub fn build(directory:&Path)->Option<Arc<dyn TokenScorer>> {
    build_with(directory, || {
        crate::runtime::configure_mootai_child_from_settings(Some(directory));
        crate::process_model_runtime::manager()
    })
}
