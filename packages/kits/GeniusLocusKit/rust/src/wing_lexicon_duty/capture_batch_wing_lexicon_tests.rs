//! The product batch path end to end: an `EstateCoordinator::capture_batch`
//! writes every drawer in one source transaction, in input order, so the
//! installed wing-lexicon observer decodes each touched wing's counts row once
//! per batch, and one failing drawer leaves nothing behind.

mod decode_tests;
mod equivalence_tests;
mod rollback_tests;
mod test_support;
