//! Test helpers shared by the `main` and `integration` test targets. Each
//! target pulls this module in itself (`tests/main.rs` with `mod support;`,
//! `tests/integration/main.rs` with a `#[path]` attribute).

pub mod attached_corpus;
pub mod flat_provider;
mod flat_provider_embedding_provider;
