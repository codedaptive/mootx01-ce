// hydration_representation.rs — the recall-hydration representation selector.
//
// The selector affects ONLY what text hydrates into results; it never
// affects which results match or how they rank. Every variant is computed
// at read time from the verbatim `content` column: the distilled rendering
// is produced inline by ContextDistillLib (Encoder Rerank contract sheet §9)
// and the tokenized variants run the token-compaction transform. Nothing
// here is stored — these are renderings, not columns.

mod distilled_rendering;
mod estimated_token_count;
#[allow(clippy::module_inception)]
mod hydration_representation;
mod resolve_hydration_representation;
#[cfg(test)]
mod hydration_representation_tests;

pub use distilled_rendering::distilled_rendering;
pub use estimated_token_count::estimated_token_count;
pub use hydration_representation::HydrationRepresentation;
pub use resolve_hydration_representation::resolve_hydration_representation;
