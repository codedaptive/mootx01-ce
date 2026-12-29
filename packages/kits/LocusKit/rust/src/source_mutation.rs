//! Derived source observers join the canonical transaction; no nested storage
//! call or coordinator re-entry is permitted from an observer.
//!
//! An installed observer makes one session per source transaction. The
//! session sees every changed drawer row of that transaction through
//! `observe`, in write order, then `finish` once after the transaction body
//! returns and before it commits, so the expensive derived work runs once per
//! transaction rather than once per row. When the body fails, `finish` is not
//! called and the session is dropped with the rolled-back transaction. The
//! session is made inside the transaction closure (a fresh one per attempt),
//! `observe` calls are serialized by the writer, `finish` runs at most once, and
//! a source transaction opened inside another one's body gets its own session
//! (it writes to the storage, not the outer wrapper). The row store handed to
//! both calls is the transaction's own rows (not the observing wrapper).

mod estate_source_mutation_observer;
mod source_mutation_observer;
mod source_mutation_rows;
mod source_mutation_rows_methods;
mod source_mutation_rows_row_store;
mod source_mutation_session;
mod source_mutation_transaction;
mod source_mutation_transaction_storage_transaction;

pub use self::source_mutation_observer::SourceMutationObserver;
pub use self::source_mutation_session::SourceMutationSession;
pub(crate) use self::source_mutation_transaction::SourceMutationTransaction;
