//! `ServedEstate`: the estate the serve has already opened, as the community
//! tools reach it.
//!
//! No test file of its own: a plain record with no behaviour; the adapters
//! that read it need a real opened estate, which is an integration test.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use genius_locus_kit::{EstateCoordinator, EstateHandle};

/// The coordinator that opened the estate, the estate's handle and its
/// database file. Nothing here opens an estate. `EstateCoordinator` is Send
/// but not Sync, so it is shared behind a mutex, as AriaMcpKit's `EstateHost`
/// shares it.
#[derive(Clone)]
pub struct ServedEstate {
    pub coordinator: Arc<Mutex<EstateCoordinator>>,
    pub handle: EstateHandle,
    pub database_path: PathBuf,
}
