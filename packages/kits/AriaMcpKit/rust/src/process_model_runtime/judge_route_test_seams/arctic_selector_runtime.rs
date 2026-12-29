//! Folder index, not a symbol: declares the pass-throughs to
//! `arctic_selector_runtime`'s judge package load and judge attachment, one per
//! file, and re-exports them. Dev-only, not product API.

mod judge_package;
mod judged;

pub use judge_package::judge_package;
pub use judged::judged;
