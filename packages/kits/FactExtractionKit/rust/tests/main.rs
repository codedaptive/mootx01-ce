//! One test executable for the crate. Every file in this directory is a module of this
//! program instead of its own statically linked executable, so a change relinks one
//! program, not one per file, and the shared Rust cache holds one copy of the kit stack.
//! Run one file's tests with a name filter: `CARGO_TEST_ARGS="<module>::"`. A new test
//! file is added here as `mod <file>;`; autotests is off in the manifest, so a file that
//! is not listed does not run. (CorpusKit's pattern.)

mod fact_level_map_conformance;
mod fact_router_conformance;
mod grounding;
mod p09_fact_qualification_tests;
mod p11_canonical_fact_tests;
mod template_adapter_table_conformance;
mod template_bits_conformance;
mod template_integer_fields_conformance;
mod template_library_error_text_conformance;
mod template_projection_conformance;
mod template_v4_conversion_conformance;
