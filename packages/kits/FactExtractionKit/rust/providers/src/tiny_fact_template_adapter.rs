//! Prompt and response adapter for NuExtract's catalog-bounded Tiny path.
//! The generation callback is supplied by the already activated provider, so
//! this layer cannot start a second model engine or bypass runtime admission.

mod fact_extractor_for_runtime_tiny_fact_extractor;
mod literal_complete_generic_fact;
mod literal_fact;
mod native_diagnostic;
mod native_fields;
mod native_phrases;
mod native_relations;
mod native_source_lines;
mod native_text;
mod runtime_tiny_fact_extractor;
mod shaped_fact_extractor_for_tiny_fact_template_adapter;
mod tiny_fact_template_adapter_impl;
mod tiny_fact_template_adapter_parse;

pub(crate) use native_diagnostic::native_diagnostic;
pub(crate) use native_fields::native_fields;
pub use runtime_tiny_fact_extractor::RuntimeTinyFactExtractor;
pub use tiny_fact_template_adapter_impl::TinyFactTemplateAdapter;
