//! `ShadowAdmissionState`: what a `ShadowAdmission` controller has admitted.

use super::ShadowSession;
use std::sync::Arc;

#[derive(Default)]
pub(super) struct ShadowAdmissionState {
    pub(super) ordinary: usize,
    pub(super) exclusive: Option<Arc<ShadowSession>>,
}
