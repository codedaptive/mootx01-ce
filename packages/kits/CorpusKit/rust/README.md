# corpus-kit (Rust)

Rust port of the Swift `CorpusKit` Swift Package. The RAG layer of the GeniusLocus substrate: chunking, BM25 inverted index, content-plus-vector bundle storage, hybrid retrieval, and the sync manifest for cross-device replication.

## Storage and retrieval

- `Chunk` and `ScoredChunk` -- content unit and retrieval-scored variant. `Chunk` embeds substrate's `HLC` directly (no flat-field decomposition); `metadata` is the only serde-crossing field.
- `Tokenizer` trait + `default_keyword_tokens` helper. Concrete tokenizer implementations -- including the `DeterministicTokenizer` test stub -- live in the sibling `corpus-kit-providers` crate, mirroring Swift's `CorpusKit` / `CorpusKitProviders` target split.
- `Chunker` -- sentence-aware chunking with delimiter fallback (matches Swift's Linux fallback path since there's no `NaturalLanguage` framework on Rust)
- `BM25Index` -- in-memory BM25 inverted index (k1=1.5, b=0.75 defaults, tunable)
- `BundleStore` -- PersistenceKit-backed operations over the `chunks` table; same schema as Swift's `BundleStore`
- `recall` -- hybrid retrieval composition: vector kNN (via synapsekit's `VectorStore`) + BM25 keyword scoring fused via Reciprocal Rank Fusion
- `CorpusKitSync::manifest` -- builds a `convergence_kit::SyncManifest` for standalone sync

`Corpus` and `CorpusContentEngine` share an `Arc<InvertedIndexStore>` per
storage object. `open_for_storage` checks the schema; `open_readonly_for_storage`
runs no DDL. Postings and lengths persist in `iix_termfreqs` and `iix_doclens`.
Committed changes update the resident overlay. `keyword_index_residency()` on
the engine reports whether a disk-backed hint, a ledger refusal or a pending
rebuild has left queries using the durable tables.

## Opening and draining

Open registers current schemas and creates missing ones. Use `Corpus::migrate`
with a model slice and the caller’s instant for explicit upgrades. It refuses
a below-current PostgreSQL estate before any write.

Install `with_claim_gate` before mounting a queue to control background claims.
`await_ingest_drain` observes without claiming. To run one pass while the gate is
closed, call `CorpusContentEngine::drain_content_queue_once()`. There is no
drain-until-empty call (CORPUSKIT_SPEC B-32, ADR 0225).

## Tests

The crate requires Rust 1.86 or later. From the repository root, run the unit
program (`tests/main.rs`) or the integration program (`tests/integration/main.rs`):

```sh
make test-one DIR=packages/kits/CorpusKit/rust
make test-one DIR=packages/kits/CorpusKit/rust GROUP=integration
```

## See also

- Swift counterpart: `CorpusKit/Sources/`
- Sibling providers crate: `CorpusKit/rust-providers/`
- Kit graph rule: `docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#21-dependency-direction-and-kit-ownership`
