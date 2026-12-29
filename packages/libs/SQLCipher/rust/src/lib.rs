//! SQLCipher 4.21.0 on SQLite 3.54.1, compiled from the vendored amalgamation.
//!
//! This crate exposes no SQLite API. The SQLite functions are reached through
//! rusqlite's `sqlcipher` feature. This crate builds the archive and links it
//! whole through its rlib, aiming to load its objects before the static libcrypto
//! bundled in openssl-sys's rlib. It also keeps libcrypto on the link line.
//!
//! The engine's version is pinned by the PersistenceKit tests, not here. Those
//! tests read `PRAGMA cipher_version` and `sqlite_version()` from a live
//! connection, so they check the engine that is actually linked.

#[cfg(feature = "test-support")]
mod vendored_define;
#[cfg(feature = "test-support")]
mod vendored_engine_version;
#[cfg(feature = "test-support")]
mod vendored_engine_version_error;
#[cfg(feature = "test-support")]
mod vendored_engine_version_from_sources;
#[cfg(feature = "test-support")]
mod vendored_engine_version_type;

#[cfg(feature = "test-support")]
pub use vendored_engine_version::vendored_engine_version;
#[cfg(feature = "test-support")]
pub use vendored_engine_version_error::VendoredEngineVersionError;
#[cfg(feature = "test-support")]
pub use vendored_engine_version_type::VendoredEngineVersion;

/// Returns the version of the libcrypto this build links, in OpenSSL 3's
/// encoding, `0xMNN00PP0L` (major<<28 | minor<<20 | patch<<4). For
/// example, `0x30600030` is OpenSSL 3.6.3.
///
/// The call also keeps openssl-sys on the link line. This crate requests a
/// whole-archive link for SQLCipher; openssl-sys's rlib bundles the static
/// libcrypto its codec calls. Apple's linker resolves archives in any order.
/// GNU ld scans each once, so libcrypto must follow SQLCipher's objects.
/// Only a Linux build proves that this ordering works with GNU ld.
pub fn libcrypto_version_number() -> u64 {
    // SAFETY: OpenSSL_version_num takes no arguments, has no preconditions on
    // OpenSSL 1.1.0 and later, and returns a plain integer. openssl-sys is
    // vendored at OpenSSL 3.x, so the precondition holds.
    unsafe { openssl_sys::OpenSSL_version_num() as u64 }
}
