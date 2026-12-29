//! Row change notifications are delivered at
//! commit, not at write time. Inside a transaction every row write's change
//! is buffered; after the outer COMMIT succeeds they are delivered in write
//! order, once; a rollback discards them. A nested level (SAVEPOINT) that
//! rolls back discards only its own changes; one that is released keeps them
//! for the outer level.
//!
//! Runs on SQLite and InMemory (PERSISTENCEKIT_SPEC B-2a, change notifications
//! at commit).

mod support;
mod delivery_support;
mod transaction_delivery;
mod dataset_rows;
mod subscribe_before_return;
mod slow_subscriber;
