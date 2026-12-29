//! `CoordinatorMemoryMutationLower`: the production lower over the estate
//! coordinator.

use std::sync::{Arc, Mutex};

use genius_locus_kit::EstateCoordinator;

/// Production direct lower adapter. It does not resolve an item for display
/// before acting. Coordinator mutation errors retain typed discipline states
/// as well as gate text so the service can name a lifecycle refusal. Lookups,
/// lock failures and sensitivity refusals are opaque, so absent and
/// inaccessible state stay indistinguishable.
pub struct CoordinatorMemoryMutationLower { pub(super) coordinator: Arc<Mutex<EstateCoordinator>> }
