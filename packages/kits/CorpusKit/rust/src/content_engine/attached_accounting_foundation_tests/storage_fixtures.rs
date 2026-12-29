// storage_fixtures.rs: in-memory estates and the caller-transaction runner.

use crate::basis_store::BasisStore;
use crate::corpus_provider_counts_store::CorpusProviderCountsStore;
use crate::engine::ingest_accounting_schema::schema_declaration;
use crate::error::CorpusKitError;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    BackendConfiguration, EstateConfiguration, IsolationLevel, RowStore, Storage, StorageError,
};
use std::sync::Arc;
use uuid::Uuid;

pub(super) fn plain_storage() -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(
        Uuid::from_u128(0xACC0_0000_0000_0000_0000_0000_0000_0001),
        BackendConfiguration::InMemory,
    );
    Arc::new(InMemoryStorage::new(config))
}

/// An estate with the counts, basis and ingest-accounting declarations registered.
pub(super) fn full_storage() -> Arc<dyn Storage> {
    let storage = plain_storage();
    storage
        .migrate(&CorpusProviderCountsStore::schema_declaration())
        .expect("migrate counts");
    storage
        .migrate(&BasisStore::schema_declaration())
        .expect("migrate basis");
    storage
        .migrate(&schema_declaration())
        .expect("migrate ingest accounting");
    storage
}

/// Runs `read` inside one serializable transaction and hands it the block's own row handle.
pub(super) fn in_transaction<T>(
    storage: &Arc<dyn Storage>,
    read: impl FnOnce(&Arc<dyn RowStore>) -> T,
) -> T {
    let mut read = Some(read);
    let mut out = None;
    storage
        .transaction(IsolationLevel::Serializable, &mut |txn| {
            let rows = txn.row_store();
            if let Some(run) = read.take() {
                out = Some(run(&rows));
            }
            Ok(())
        })
        .expect("transaction commits");
    out.expect("transaction block ran")
}

pub(super) fn to_storage_error(error: CorpusKitError) -> StorageError {
    StorageError::BackendError {
        underlying: format!("{error:?}"),
    }
}
