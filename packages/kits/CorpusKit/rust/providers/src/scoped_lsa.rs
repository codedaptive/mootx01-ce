//! Wing-specific LSA over the existing basis/count/coverage/vector stores.
//! A distinct scoped model identity keeps every wing's coordinates separate.

mod owned_building_generation;
mod scoped_build_report;
mod scoped_build_request;
mod scoped_lsa_document;
mod scoped_lsa_index;
mod scoped_lsa_max_cells;
mod scoped_lsa_read;
mod settle_owned_shadow;

pub(crate) use owned_building_generation::owned_building_generation;
pub use scoped_build_report::ScopedBuildReport;
pub use scoped_build_request::ScopedBuildRequest;
pub use scoped_lsa_document::ScopedLsaDocument;
pub use scoped_lsa_index::ScopedLsaIndex;
pub use scoped_lsa_max_cells::SCOPED_LSA_MAX_CELLS;
pub use scoped_lsa_read::ScopedLsaRead;
pub(crate) use settle_owned_shadow::settle_owned_shadow;
