use persistence_kit::EstateEncryptionConfig;

use crate::dispatch::wall_now;

use super::{EstateOpening, EstateRegistry};

impl EstateRegistry {
    pub(crate) fn new_sqlite_with_created(
        path: &str,
        owner: &str,
        opening: EstateOpening,
        encryption_config: EstateEncryptionConfig,
    ) -> Result<(Self, bool), String> {
        Self::open_sqlite(path, owner, opening, encryption_config, false, wall_now())
            .map(|(registry, _report, created)| (registry, created))
    }
}
