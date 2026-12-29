//! `EstateRegistry`'s additional in-memory estates.

use std::sync::Arc;

use locus_kit::estate_types::OwnerCredentials;
use uuid::Uuid;

use super::{
    new_inmemory_store, seed_wings_non_fatal, wire_inmemory_semantic_recall, EstateOpening, EstateRegistry,
    EstateStorageBackend, OpenEstate,
};

impl EstateRegistry {
    /// Register an additional in-memory estate without federation or charter
    /// seeding. Returns its UUID.
    ///
    /// **Semantic recall lanes (BM25 + vector) are wired** — same policy as
    /// `new_inmemory`. Used by integration tests and in-crate tests.
    pub fn register_inmemory(&mut self, owner: &str) -> Uuid {
        self.register_inmemory_with(owner, EstateOpening::TRANSIENT)
    }

    /// Register an additional in-memory estate under `opening`, leaving the
    /// default estate unchanged. Returns the additional estate's UUID.
    ///
    /// `opening.federate` enables its in-memory signing identity, and
    /// `opening.seed_charters` seeds the seven default wings and charter hints.
    /// Semantic recall lanes (BM25 + vector) are wired for every opening.
    /// The coordinator's encoder compute units are the registry's, set at
    /// construction; `opening.encoder_compute_units` is not applied per extra estate.
    pub fn register_inmemory_with(&mut self, owner: &str, opening: EstateOpening) -> Uuid {
        let estate_id = Uuid::new_v4();
        let (store, new_database) = new_inmemory_store().expect("additional in-memory estate store must be created");
        let handle = self
            .coord
            .lock()
            .unwrap()
            .open_with_federation(Arc::clone(&store), OwnerCredentials::new(owner), 0, 100, opening.federate)
            .expect("additional estate open must succeed");
        self.coord
            .lock()
            .unwrap()
            .provision_default_encoder_if_absent(&handle)
            .expect("additional in-memory estate default encoder provisioning must succeed");
        wire_inmemory_semantic_recall(&handle, &self.coord, new_database)
            .expect("in-memory semantic recall wiring must succeed");
        if opening.seed_charters {
            seed_wings_non_fatal(&self.coord, &handle, owner, None);
        }
        let estate = OpenEstate {
            coord: Arc::clone(&self.coord),
            handle,
            estate_name: estate_id.to_string(),
            estate_id,
            store,
            backend: EstateStorageBackend::InMemory,
        };
        self.extras.insert(estate_id, estate);
        estate_id
    }
}
