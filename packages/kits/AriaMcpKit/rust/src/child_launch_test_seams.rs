//! Re-export index, not a symbol: it holds only `pub use` lines. Each item is
//! defined in its own module's file. The child-launch tests in
//! rust/tests/integration (S-629 item 2) reach these crate-private items through
//! it. Compiled only under `cfg(test)` or the dev-only `test-seams` feature, which
//! only this crate's own dev-dependency enables. Dev-only, not product API.

/// The lib's RAII scratch path (`test_scratch`). Under the seams it is compiled on unix only.
#[cfg(any(test, unix))]
pub use crate::test_scratch::ScratchDir;
pub use crate::recall_compression_builder::build as recall_compression_build;
#[cfg(feature = "native-recall-compression")]
pub use crate::recall_compression_builder::fixture_at::fixture_at;
#[cfg(feature = "native-classifier")]
pub use crate::lattice_scorer_builder::build_for_tests as lattice_scorer_build;
#[cfg(feature = "native-classifier")]
pub use crate::lattice_scorer_builder::build_in_process_for_tests as lattice_scorer_build_in_process;
#[cfg(feature = "native-classifier")]
pub use crate::process_model_runtime::hold_for_receipt_sampling;
