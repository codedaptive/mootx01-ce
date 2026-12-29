//! SynapseKit -- on-device embedding generation and persistence-kit-backed
//! vector storage.
//!
//! Ownership follows the current kit ownership section 4.6:
//! - Storage flows through `persistence-kit`, not direct rusqlite. The
//!   `VectorStore` is backend-agnostic: it holds an `Arc<dyn Storage>` and
//!   never names a backend. The application selects the backend. The
//!   InMemory and the on-disk SQLite (`persistence_kit::SqliteStorage`)
//!   backends both ship and are both exercised by SynapseKit's tests; over
//!   the SQLite backend the resident binary array and float lane survive a
//!   process restart (rebuilt from the durable `vectors` table — or from the
//!   `.vec` sidecar when one is supplied — on the next open). PostgreSQL is
//!   the remote-backed v1.1 path (ships with federation) and is not present
//!   here. See SYNAPSEKIT_SPEC §cross-restart persistence.
//! - `FloatSimHashEmbeddingProvider` is the only provider shipped
//!   today. It accepts a host-supplied inference closure that
//!   returns a `Vec<f32>`, then projects through
//!   `substrate_ml::float_simhash::project` (the canonical
//!   SimHash projection) with a stable per-provider seed.
//! - `find_by_keyword` is a literal substring match on
//!   `item_id` (full BM25 lives in CorpusKit).
//!
//! Tests that need a deterministic provider construct
//! `FloatSimHashEmbeddingProvider::new(model_id, version, seed, closure)` with
//! a closure that returns a hash-derived `Vec<f32>` -- the canonical
//! projection runs against that vector, giving the same determinism but real
//! Hamming geometry.

pub mod embedding_provider;
pub mod engine;
pub mod error;
// Representation-ownership manifest (GLK shared-content 1.1).
pub mod representation_claims;
pub mod simhash_embedding_provider;
pub mod vector_store;

pub use embedding_provider::EmbeddingProvider;
pub use engine::{
    // Foundation types.
    BinaryMetric, DenseHit, DenseIndex, DenseMetric, FloatMetric, IndexKind, LaneTag,
    MetadataFilter, ModelPartitionEntry, ResidentVectorArray, SearchDirection, VectorKind,
    VectorPayload, VectorRecordKey,
    // Binary brute-force oracle + persistence.
    BruteForceIndex, ResidentArrayStore,
    // Float brute-force implementation.
    FloatBruteForceIndex,
    // HNSW approximate float-lane NN index.
    GraphRow,
    // Binary ColBERT MaxSim scorer (Exact-A exhaustive).
    MaxSimHit, MaxSimScorer,
};
pub use error::SynapseKitError;
pub use simhash_embedding_provider::FloatSimHashEmbeddingProvider;
pub use representation_claims::{VectorRepresentationClaims, VectorRepresentationKey};
pub use vector_store::ri_representation::RIRepresentation;
pub use vector_store::{
    ContainerVectorRow, ContainerVectorWrite, SpanVectorHit, SpanVectorInput, SpanVectorRow, SpanVectorWrite, StrictSpanVectorMalformedRow,
    StrictSpanVectorSnapshot, StoredVector, VectorExactKey, VectorMatch,
    VectorPayloadInput, VectorStore,
};


/// Every schema declaration this crate ships has a migration ladder that ends
/// exactly at its declared version (PERSISTENCEKIT_SPEC I-7,
/// `SchemaDeclaration::ladder_ends_at_declared_version`). A ladder that stopped
/// below would let the runner stamp the declared version past operations that
/// never ran. A new declaration joins this list.
#[cfg(test)]
mod ladder_end_tests {

    #[test]
    fn every_ladder_ends_at_its_declared_version() {
        let declarations: Vec<(&str, persistence_kit::SchemaDeclaration)> = vec![
            ("VectorStore", crate::vector_store::VectorStore::schema_declaration()),
            ("VectorRepresentationClaims", crate::representation_claims::VectorRepresentationClaims::schema_declaration()),
        ];
        for (name, declaration) in declarations {
            let end = declaration.migrations.iter().map(|m| m.to_version).max();
            assert!(
                declaration.ladder_ends_at_declared_version(),
                "{name}: declared {}, ladder ends at {end:?}",
                declaration.version
            );
        }
    }
}
