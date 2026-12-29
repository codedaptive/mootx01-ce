//! The Tiny extractor's client of the process's mootai child
//! (FACTEXTRACTIONKIT_SPEC § The Tiny extractor over the child), over
//! ModelRuntimeKit's `MootAIChild`: the client, which packages the child
//! hosts, and the child's failures as the extractor reports them.

mod mootai_nuextract_client;
mod fact_extractor_for_mootai_nuextract_client;
mod hosted_architectures;
mod hosts;
mod into_extraction_error;
#[cfg(test)]
mod tests;

pub use mootai_nuextract_client::*;
pub use hosted_architectures::*;
pub use hosts::*;
pub use into_extraction_error::*;
