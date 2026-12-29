// test_support.rs: test-only helpers shared by the lib tests and the tests/
// program (built under `cfg(test)` or the `test-seams` feature).

mod attached_corpus;
mod cohort_records;
mod counting_storage;
mod drawer_reads;
#[cfg(test)]
mod counting_storage_tests;
#[cfg(test)]
pub(crate) mod upgrade_recorder;

pub use attached_corpus::attached_corpus;
pub use cohort_records::cohort_records;
pub use counting_storage::CountingStorage;
pub use drawer_reads::DrawerReads;
