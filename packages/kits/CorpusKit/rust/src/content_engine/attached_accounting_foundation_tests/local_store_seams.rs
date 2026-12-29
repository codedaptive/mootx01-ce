//! Caller-row seams of the configuration, coverage, index-state and generation stores,
//! paired by name with the Swift suite `CorpusStoreTransactionSeamTests`. Every store
//! under test is built on a `TapStorage` whose own row handle refuses all work while a
//! caller block runs, so a helper that reached for the store's storage instead of the
//! caller's rows fails. The tap logs each row operation and transaction, injects read and
//! delete faults on one table, and can rewrite one returned column.

mod test_constants;
mod tap;
mod tap_rows;
mod tap_transaction;
mod tap_storage;
mod fixtures;
mod configuration_tests;
mod coverage_tests;
mod index_read_tests;
mod remove_and_clear_tests;
mod generation_tests;
mod failure_rollback_tests;
mod transaction_ownership_tests;
