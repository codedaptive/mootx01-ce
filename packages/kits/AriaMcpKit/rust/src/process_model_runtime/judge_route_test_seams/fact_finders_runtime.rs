//! Folder index, not a symbol: declares the pass-through to
//! `fact_finders_runtime`'s finder test package and re-exports it. Dev-only,
//! not product API.

mod test_package;

pub use test_package::test_package;
