// One test executable for the crate. Every file in this directory is a module of this
// program instead of its own statically linked executable, so a change relinks one
// program, not one per file. Run one file's tests with a name filter, for example
// `CARGO_TEST_ARGS="kernel_telemetry_tests::"`. A new test file is added here as
// `mod <file>;`; autotests is off in the manifest, so a file that is not listed does not run.
// Tests that set or read the process-wide Intellectus sink take `crate::serial::global_lock()`.

mod serial;

mod avx512_hamming_conformance;
mod bit_field_vectors;
mod float_simhash_batch;
mod float_vec_ops_vectors;
mod hamming_nn_conformance_vector;
mod hamming_nn_tie_break;
mod hkdf_vectors;
mod int8_vec_vectors;
mod pbkdf2_vectors;
mod kernel_conformance;
mod kernel_telemetry_tests;
mod sha256_sweep;
mod sha256_vectors;
