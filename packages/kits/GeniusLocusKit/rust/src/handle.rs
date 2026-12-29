// handle.rs — EstateHandle value type.
//
// Carries the estate's stable identifier and the zoom-window snapshot the
// coordinator's lattice-overlap predicate needs without re-reading the manifest.

mod estate_handle;
mod estate_uuid;

pub use estate_handle::EstateHandle;
pub use estate_uuid::EstateUuid;
