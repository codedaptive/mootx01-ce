// migration/mod.rs — GeniusLocusKit migration API.
//
// Ships ExternalCorpus, ExternalEntry, and the migration verb types
// (ParallelRunHandle, MigrationVerification, MigrationDivergence,
// ParallelCaptureMode, MigrationError). The hybrid_recall method
// routes through CorpusKit's canonical-content engine.
//
// `run_parallel` and `verify_migration` are free functions that take
// the coordinator by reference. `ParallelRunHandle::capture` takes it
// as a parameter too: the handle does not hold a reference to the
// coordinator, so the caller that owns both threads them through.

mod external_corpus;
mod external_entry;
mod migration_divergence;
mod migration_error;
mod migration_verification;
mod parallel_capture_mode;
mod parallel_run_handle;
mod run_parallel;
mod verify_migration;

pub use external_corpus::ExternalCorpus;
pub use external_entry::ExternalEntry;
pub use migration_divergence::MigrationDivergence;
pub use migration_error::MigrationError;
pub use migration_verification::MigrationVerification;
pub use parallel_capture_mode::ParallelCaptureMode;
pub use parallel_run_handle::ParallelRunHandle;
pub use run_parallel::run_parallel;
pub use verify_migration::verify_migration;
