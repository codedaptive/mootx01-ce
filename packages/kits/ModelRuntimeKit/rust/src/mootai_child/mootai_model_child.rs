use std::sync::Arc;
use super::Shared;

#[derive(Clone)]
pub(crate) struct MootAIModelChild {
    pub(super) shared: Arc<Shared>,
}
