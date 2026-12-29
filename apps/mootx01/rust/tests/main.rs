// One integration-test program for the crate: each test file is a module, so a
// change relinks one copy of the product stack. Add every new file here because
// autotests is disabled. Filter one module with CARGO_TEST_ARGS="--test main <module>::".

// Keep the shared test program's native SQLCipher dependency explicit
// (packages/libs/SQLCipher/AGENTS.md, Swift and Rust mapping).
extern crate sqlcipher;

#[path = "support/scratch.rs"]
mod scratch;
#[path = "support/serial.rs"]
mod serial;

mod encryption_pending_notice;
mod home_unset_gates;
mod install_no_encrypt_posture;
mod kgf_acceptance;
mod onnx_runtime_load_dispatch;
mod platform_log;
mod preencryption_orphan_guard;
mod serve_residency;
mod tty_password;
mod upgrade;
mod upgrade_real_entry;
mod version_output;
