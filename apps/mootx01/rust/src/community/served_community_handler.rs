//! `ServedCommunityHandler`: the community tools of the resident serve, built
//! over the estate the runtime opens. AriaMcpKit's `CommunityToolHandler` impl
//! is its own file beside this one, built with `amk-community-hook`.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use genius_locus_kit::{EstateCoordinator, EstateHandle};

use super::community_dispatch_for::community_dispatch_for;
use super::contract::CommunityDispatch;
use super::served_estate::ServedEstate;

/// The layout directory and database file the community dispatch is built
/// with, and that dispatch once the runtime has attached its served estate.
/// The serve builds the handler before the runtime opens the estate, so the
/// dispatch is built later, in `attach`.
pub struct ServedCommunityHandler {
    layout_dir: PathBuf,
    database_path: PathBuf,
    dispatch: OnceLock<CommunityDispatch>,
}

impl ServedCommunityHandler {
    /// A handler with no dispatch yet. `layout_dir` must exist by the time
    /// `attach` runs (`community_dispatch_for` requires it).
    pub fn new(layout_dir: PathBuf, database_path: PathBuf) -> Self {
        Self { layout_dir, database_path, dispatch: OnceLock::new() }
    }

    /// Builds the community dispatch over the runtime's served coordinator and
    /// estate handle. Only the first call builds it; a later call is ignored.
    pub fn attach(&self, coordinator: Arc<Mutex<EstateCoordinator>>, handle: EstateHandle) {
        self.dispatch.get_or_init(|| {
            community_dispatch_for(
                ServedEstate { coordinator, handle, database_path: self.database_path.clone() },
                self.layout_dir.clone(),
            )
        });
    }

    /// The dispatch `attach` built, or `None` before the first `attach`.
    pub fn attached(&self) -> Option<&CommunityDispatch> {
        self.dispatch.get()
    }
}

#[cfg(test)]
#[path = "served_community_handler_tests.rs"]
mod tests;
