//! The Tiny extractor through the shared runtime manager (`RuntimeFactExtractor`), and the factory of its
//! runtime backend in the process's mootai child (`NuExtractRuntimeBackendFactory`).

mod fact_extractor_for_runtime_fact_extractor;
mod map_error;
mod model_runtime_backend_for_nu_extract_runtime_backend;
mod nu_extract_host;
mod nu_extract_runtime_backend;
mod nu_extract_runtime_backend_factory;
mod raw_template_wire;
mod runtime_fact_extractor_impl;

pub use nu_extract_runtime_backend_factory::NuExtractRuntimeBackendFactory;
pub use runtime_fact_extractor_impl::RuntimeFactExtractor;

#[cfg(test)]
mod map_error_tests;
#[cfg(test)]
mod test_support;

#[cfg(all(test, unix))]
#[path = "runtime_fact_extractor_mootai_tests.rs"]
mod mootai_host_tests;
