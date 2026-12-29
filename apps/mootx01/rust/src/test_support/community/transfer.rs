//! The transfer fakes and internals: a scripted transfer estate and the calls
//! it records, the inline and held job runners, the fixed clock, the base64
//! encoder dispatch decodes bookmarks with, and the coordinator tests'
//! `Scratch` layout with its plan and result helpers; the import file
//! classification and format detection, the job sidecar's load and save and
//! its stored job, the tools' routes, and the coordinator's state lock and job
//! start through an accessor trait.
//!
//! No test file of its own: it holds only module declarations and re-exports.

mod body;
mod community_transfer_coordinator_test_access;
mod estate_call;
mod exported_plan;
mod fake_transfer_estate;
mod fixed_clock;
mod held_runner;
mod imported_plan;
mod inline_runner;
mod job;
mod no_commit;
mod record;
mod scratch;
mod token;

pub use crate::community::encode_base64::encode_base64;
pub use crate::community::transfer::classification_result::ClassificationResult;
pub use crate::community::transfer::classify_import_file::classify_import_file;
pub use crate::community::transfer::detect_format::detect_format;
pub use crate::community::transfer::load_jobs::load_jobs;
pub use crate::community::transfer::persisted_job::PersistedJob;
pub use crate::community::transfer::save_jobs::save_jobs;
pub use crate::community::transfer::transfer_dispatch::transfer_dispatch;
pub use crate::community::transfer::transfer_state::TransferState;
pub use crate::community::transfer::{ThreadJobRunner, TransferJobRunner};
pub use body::body;
pub use community_transfer_coordinator_test_access::CommunityTransferCoordinatorTestAccess;
pub use estate_call::EstateCall;
pub use exported_plan::exported_plan;
pub use fake_transfer_estate::FakeTransferEstate;
pub use fixed_clock::fixed_clock;
pub use held_runner::HeldRunner;
pub use imported_plan::imported_plan;
pub use inline_runner::InlineRunner;
pub use job::job;
pub use no_commit::no_commit;
pub use record::record;
pub use scratch::Scratch;
pub use token::token;
