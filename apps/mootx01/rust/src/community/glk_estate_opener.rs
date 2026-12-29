//! `GlkEstateOpener`: the estate-lifecycle opener over the estate the serve
//! has already opened.
//!
//! No test file of its own: it needs a real opened estate, which is an
//! integration test.

use std::path::PathBuf;
use std::sync::Arc;

use genius_locus_kit::estate_format::MigrationRequiredCause;
use genius_locus_kit_migrations::{MigrationChainError, MigrationChainExt};
use uuid::Uuid;

use super::estate_lifecycle::{CommunityEstateOpener, EstateOpenFailure};
use super::served_estate::ServedEstate;

pub struct GlkEstateOpener {
    served: ServedEstate,
    clock: Arc<dyn Fn() -> i64 + Send + Sync>,
}

impl GlkEstateOpener {
    pub fn new(served: ServedEstate, clock: Arc<dyn Fn() -> i64 + Send + Sync>) -> Self {
        Self { served, clock }
    }
}

impl CommunityEstateOpener for GlkEstateOpener {
    fn database_path(&self) -> PathBuf {
        self.served.database_path.clone()
    }

    fn open_estate(&self) -> Result<Uuid, EstateOpenFailure> {
        let mut coordinator = self.served.coordinator.lock().map_err(|_| EstateOpenFailure::Unexpected)?;
        match coordinator.run_migration_chain(&self.served.handle, (self.clock)(), Vec::new()) {
            Ok(_) => Ok(Uuid::from_bytes(self.served.handle.estate_uuid)),
            Err(MigrationChainError::MigrationRequired { cause: MigrationRequiredCause::FormatStamp { stored, .. } }) => {
                Err(EstateOpenFailure::UpgradeRequired { found: Some(stored) })
            }
            Err(MigrationChainError::MigrationRequired { .. }) => Err(EstateOpenFailure::UpgradeRequired { found: None }),
            Err(MigrationChainError::UnsupportedFuture { .. } | MigrationChainError::BelowCompiledFloor { .. }) => {
                Err(EstateOpenFailure::FormatUnsupported)
            }
            Err(_) => Err(EstateOpenFailure::Unexpected),
        }
    }
}
