//! StorageObserver: change-notification primitive.
//!
//! Downstream kits subscribe to table changes to wake on writes
//! (QueueKit's watch(), Brain layer standing signals, ConvergenceKit's
//! outbound replication).
//!
//! Delivery uses `std::sync::mpsc::Receiver<TableChange>`: Rust's async story
//! varies by runtime, so a synchronous channel is the lowest common denominator.
//! Semantics match the Swift port's `AsyncStream<TableChange>` (single producer
//! per write, multiple consumers via multiple subscriptions). A future
//! tokio-based backend can wrap the receiver in `tokio_stream`.

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Primitives such as SimHash, Hamming distance, OR-reduce, Fingerprint256 ops,
// HammingNN top-K, HLC tick, AuditGate admit, MatrixDecay, audit-log fold,
// Bradley-Terry update, NMF, FFT and eigenvalue centrality are listed in
// docs/engineering/HARNESS_REFERENCE.md and already live in substrate-types,
// substrate-kernel, or substrate-ml. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────

mod change_origin;
mod storage_event;
mod table_change;
pub use change_origin::ChangeOrigin;
pub use storage_event::StorageEvent;
pub use table_change::TableChange;

// MARK: - BlobEvent / BlobChange

mod blob_change;
mod blob_event;
pub use blob_change::BlobChange;
pub use blob_event::BlobEvent;

// MARK: - Dirty-chain event (node-tree integrity)

mod dirty_chain_event;
pub use dirty_chain_event::DirtyChainEvent;

// MARK: - StorageObserver trait

mod no_op_observer;
mod storage_observer;
pub use no_op_observer::NoOpObserver;
pub use storage_observer::StorageObserver;

// MARK: - BlobObserverHub

mod blob_observer_hub;
pub(crate) use blob_observer_hub::BlobObserverHub;

// MARK: - ObserverHub (row changes)

mod observer_hub;
pub(crate) use observer_hub::ObserverHub;

// MARK: - DirtyChainHub

mod dirty_chain_hub;
pub use dirty_chain_hub::DirtyChainHub;
