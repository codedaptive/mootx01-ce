//! `EstateRegistry`'s construction helpers: the base coordinator and the
//! assembly of a registry around its default estate.

use std::collections::HashMap;
use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;

use super::{EstateRegistry, OpenEstate};

impl EstateRegistry {
    pub(super) fn coordinator() -> EstateCoordinator {
        // Even an in-memory default can host durable federating mounts.
        // LocusKit selects in-memory key custody for an InMemory backend,
        // ignoring this folder; durable federating estates require it.
        EstateCoordinator::new().with_identity_folder(
            genius_locus_kit::EstateCatalog::configuration_directory()
                .join(moot_product_identity::storage::IDENTITY_FOLDER),
        )
    }

    /// A registry whose default estate is `default_estate`: the shared
    /// coordinator it was opened in, the default as the only extra, and the
    /// default server identity (the production entry point overrides it).
    pub(super) fn assemble(default_estate: OpenEstate) -> Self {
        let mut extras = HashMap::new();
        extras.insert(default_estate.estate_id, default_estate.clone());
        EstateRegistry {
            backend: default_estate.backend,
            coord: Arc::clone(&default_estate.coord),
            default: default_estate,
            extras,
            // Default identity; production entry point overrides via server_identity.
            server_identity: "mootx01".to_owned(),
        }
    }
}
