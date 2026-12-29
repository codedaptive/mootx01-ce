//! The estate a v2 recall runs against.

use uuid::Uuid;

use crate::estate_registry::{EstateRegistry, OpenEstate};
use crate::v2::render::V2OperationalRefusal;

/// The registry's default estate when no estate is requested or the request
/// names the default; any other estate is a non-retryable
/// `estate_unavailable` refusal.
pub(crate) fn estate_for<'a>(registry: &'a EstateRegistry, requested: Option<Uuid>) -> Result<&'a OpenEstate, V2OperationalRefusal> {
    match requested {
        None => Ok(&registry.default),
        Some(id) if id == registry.default.estate_id => Ok(&registry.default),
        Some(_) => Err(V2OperationalRefusal {
            code: "estate_unavailable".to_owned(),
            message: "The requested estate is not available to this caller.".to_owned(),
            retryable: false,
            recovery: None,
        }),
    }
}
