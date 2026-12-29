//! The community fakes and internals, by endpoint family. The fakes here are
//! the contract and estate-lifecycle tests': the contract folder, an identity
//! dispatch with no lifecycle, a scripted estate opener and the dispatch over
//! it, and the migrating operation sidecar. Each family's own fakes and
//! internals are in its submodule.
//!
//! No test file of its own: it holds only module declarations and re-exports.

mod call;
mod community_fake_constants;
mod dispatch;
pub mod estate_lifecycle;
mod fake_opener;
pub mod lan;
mod make_dispatch;
pub mod manager_lane;
pub mod obsidian;
pub mod review;
mod root;
mod scripted;
mod seed;
mod setup;
mod setup_failing;
pub mod transfer;

pub use call::call;
pub use community_fake_constants::{ESTATE, OP, OPERATION, PLAN};
pub use dispatch::dispatch;
pub use fake_opener::FakeOpener;
pub use make_dispatch::make_dispatch;
pub use root::root;
pub use seed::seed;
pub use setup::setup;
pub use setup_failing::setup_failing;
