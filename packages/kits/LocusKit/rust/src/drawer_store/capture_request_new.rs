use crate::drawer::Drawer;
use crate::drawer_store::CaptureRequest;

impl CaptureRequest {
    /// Construct a request with `prior_id` and `lineage_id` set to `None`.
    /// Set optional predecessor and lineage intent by field assignment.
    pub fn new(drawer: Drawer) -> Self {
        Self {
            drawer,
            prior_id: None,
            lineage_id: None,
            fold_in_actor: None,
        }
    }
}
