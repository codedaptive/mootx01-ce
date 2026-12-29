// One integration-test program for the crate. Every file in this directory is a module of
// this program instead of its own statically linked executable, so a change relinks one
// program, not one per file, and the shared Rust cache holds one copy of the kit stack.
// Run one file's tests with a name filter: `CARGO_TEST_ARGS="<module>::"`. A new test
// file is added here as `mod <file>;`; autotests is off in the manifest, so a file that
// is not listed does not run.
//
// Tests that build the FDC bundle or access the global word-class table hold
// serial::global_lock(). The first FDC build seeds that table from a reconciled writable
// artifact or bundled fallback without bumping table_version. Recording lookup and
// word_class can append tokens to SHARED_NOVEL_CACHE when initialized; it drains at 50
// entries to a submitter that is a no-op unless LATTICE_POOL_DIR was non-empty at init.
// Nothing here sets environment variables, changes cwd, or calls swap_global_table.
//
// The lock removes concurrency, not order. The word-class shared-vector test reads the
// bundled seed table before the first FDC build and the resolved table afterwards; the two
// differ only when a writable artifact on the machine differs from the bundle.

mod lookup_conformance_test;
mod lookup_contract_test;
mod scored_anchor_test;
mod serial;
mod shared_vectors_test;
mod warm_test;
