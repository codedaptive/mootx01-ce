//! The R-93 pre-encryption orphan guard, as PersistenceKit's open and create
//! paths apply it (contract `preencryption-orphan-guard`, Rust vectors V1 to V8,
//! V11, and V12 to V20).
//!
//! `<estate>.pre-encryption` is the plaintext original a swap sidelined. When the
//! estate file itself is absent and that aside is present, the estate is
//! missing, not new: opening the path would create an empty estate in its place
//! and leave the only copy of the data beside it. Every entry point that would
//! create the file asks `estate_encryption::check_pre_encryption_orphan` first
//! and refuses with the guard's text, before anything is written.
//!
//! The guard also refuses a zero-length regular file at the estate path when the
//! aside is present (ruling R-123). A zero-length file is what a new database
//! looks like, so every open path that keys or creates such a file runs the guard
//! on it: the `Empty` and `Ciphertext` arms of `decide_file_key`, the row-encryption
//! open, `SqliteShard::create`, and `merge_shard`. The zero-length vectors (V12 to
//! V17) plant an empty file where the name would otherwise be absent, so each also
//! checks that the empty file and the aside are left unchanged. V19 is the same
//! shape with a `-wal` sibling beside the empty file, and is checked the same way.
//!
//! The expected text is never copied into these tests. Each refusal case calls the
//! published guard on the same path and takes its error text, so the entry point
//! must carry the guard's wording exactly. Each refusal case also checks that the
//! refusal names the aside path, and that nothing was created: no estate file, no
//! shard file, no key, and the directory listing is unchanged.
//!
//! The control cases (V4, V5, V8, V18, V20) cover paths the guard must not refuse: a
//! new estate in an empty directory, an estate that is present beside an aside and an
//! `.encrypting` sidecar, an ordinary shard create and merge, and a zero-length
//! estate with no aside beside it. V20 is the `-wal` form of the last one with no
//! aside: the guard passes, and the missing install key refuses it instead.
//!
//! Fixture: each test gets a fresh scratch directory. The estates directory is
//! `<scratch>/estates`, the estate is `estate.sqlite` inside it, and the aside is
//! `estate.sqlite.pre-encryption`. The install-key backup is a folder beside the
//! estates directory (ruling R-40), so no test writes into `$HOME` and no test
//! uses the platform default backup.

mod support;
mod support_asserts;
mod open_orphan;
mod shard_orphan;
mod empty_open;
mod empty_shard;
mod public_path;
