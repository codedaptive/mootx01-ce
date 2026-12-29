//! commands/models/tests.rs — index of the models tests: one child per behaviour,
//! the ones that need fixtures sharing `tests/support.rs`.

mod support;
mod finders_and_stub_judge;

mod compile;
mod fetch;
mod finders;
mod install;
mod install_arguments;
mod ort_library_arguments;
mod install_refusals;
mod manifest;
