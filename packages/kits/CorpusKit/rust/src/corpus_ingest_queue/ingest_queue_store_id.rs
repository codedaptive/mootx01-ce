// ingest_queue_store_id.rs: `ingest_queue_store_id`, the in-memory ingest queue's estate id.

/// Fixed estate identity for the transient in-memory ingest-queue backend. The
/// backend is per-Corpus and never shared (each `InMemoryStorage` owns its own
/// independent state — no global registry), so the id is cosmetic; a constant
/// avoids UUID nondeterminism in the engine.
pub(super) fn ingest_queue_store_id() -> uuid::Uuid {
    uuid::Uuid::from_u128(0xC0B0_C0DE_0000_0000_0000_0000_0000_0000)
}
