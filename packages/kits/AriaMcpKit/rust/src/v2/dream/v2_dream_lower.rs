use super::{V2DreamAdmission, V2DreamRequest, V2DreamSourceOutcome};

/// Direct lower seam.  It accepts typed authority output and returns a typed
/// source result; it must never call a dispatcher or parse a rendered payload.
pub trait V2DreamLower: Send + Sync {
    fn run(
        &self,
        admission: &V2DreamAdmission,
        request: &V2DreamRequest,
    ) -> Result<V2DreamSourceOutcome, ()>;
}
