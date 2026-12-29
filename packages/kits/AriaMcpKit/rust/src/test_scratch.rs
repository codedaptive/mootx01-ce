//! Scratch paths for the in-module tests and the install scenario behind
//! `runtime::mootai_install_test_support`, removed when their guard drops.
//!
//! A test that removes its fixture after its asserts leaks the fixture the
//! moment an assert panics, because the removal line never runs. A `ScratchDir`
//! owns the path instead: `Drop` runs during unwinding too, so the tree goes on
//! a pass and on a panic alike.
//!
//! Construction touches no disk. Each test creates the directories and files it
//! needs; the guard only owns their removal. A path that a
//! test expects to be absent is still joined under the guard, so a code path
//! that creates it cannot leak it.
//!
//! No `tempfile` dependency: the crate does not declare one, and the name is
//! unique by process id and UUID.
//!
//! The type, its impl and its `Drop` each sit in their own file under
//! `test_scratch/`; this file declares them and re-exports `ScratchDir` at its
//! `crate::test_scratch::` path.

mod scratch_dir;
mod scratch_dir_drop;
mod scratch_dir_impl;
#[cfg(test)]
mod scratch_dir_tests;

pub use scratch_dir::ScratchDir;
