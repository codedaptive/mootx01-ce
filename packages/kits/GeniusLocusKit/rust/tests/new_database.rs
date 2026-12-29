//! The classifier's token for a test fixture that provisions.
//!
//! `EstateCoordinator::provision` takes the `NewEstateDatabase` the classifier
//! minted, and the classifier mints it only for a database no store has opened
//! yet (S-234 R-3). A fixture therefore takes the token from its storage first, then
//! builds the drawer store over that storage.
#![allow(dead_code)]

use genius_locus_kit::estate_database_classifier::{classify, EstateDatabaseState};
use genius_locus_kit::NewEstateDatabase;
use persistence_kit::Storage;

/// The token for a storage no store has opened yet. Panics on anything else:
/// a fixture that takes it after the store opened is a fixture bug.
pub fn new_database(storage: &dyn Storage) -> NewEstateDatabase {
    match classify(storage) {
        Ok(EstateDatabaseState::New(token)) => token,
        other => panic!("a never-opened storage is new, got {other:?}"),
    }
}
