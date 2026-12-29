//! Build script for the `sqlcipher` crate.
//!
//! Compiles the vendored SQLCipher amalgamation, unedited, into a static archive
//! and links it whole through this crate's rlib.
//!
//! # Why this crate exists
//!
//! rusqlite's `bundled-sqlcipher-vendored-openssl` feature makes libsqlite3-sys
//! compile the copy of SQLCipher 4.5.3 on SQLite 3.39.4 that it ships. Swift
//! links SQLCipher 4.21.0 on SQLite 3.54.1 from
//! `packages/libs/SQLCipher/Sources/SQLCipher/sqlite3.c`. Both ports must report
//! the same engine, so the Rust ports compile that same file.
//!
//! # How the link works
//!
//! With rusqlite's `sqlcipher` feature and no `bundled*` feature anywhere in the
//! dependency graph, libsqlite3-sys emits `cargo:rustc-link-lib=dylib=sqlcipher`
//! and no search path. This script builds OUT_DIR/libsqlcipher.a and links it
//! with `static:+whole-archive` (bundling is the default), to bundle SQLCipher
//! in this crate's rlib and load its objects before the static libcrypto bundled
//! in openssl-sys's rlib. rustc puts a crate's rlib before its dependencies'
//! rlibs, and this crate depends on openssl-sys, so the position does not
//! depend on where libsqlite3-sys lands. GNU ld scans archives once, so libcrypto must follow
//! the SQLCipher objects that reference it. The ordering remains to be verified
//! with a Linux build.
//!
//! OUT_DIR is also a link search path for libsqlite3-sys's `-lsqlcipher`.
//! If SQLCipher's objects have already been loaded, that lookup need not pull
//! them from the archive again.
//!
//! # Compile-time defines
//!
//! The defines mirror `packages/libs/SQLCipher/Package.swift`. There is one
//! deliberate difference, the crypto backend, explained below. Each define
//! changes the compiled engine. The engine-version and limit tests in
//! `packages/kits/PersistenceKit/rust/tests` guard the values.

use std::env;
use std::path::PathBuf;

/// Compile-time ceiling for SQLITE_LIMIT_LENGTH: 2^31 - 3.
///
/// SQLite's default ceiling is 1e9 bytes. `sqlite3_limit` can lower a limit but
/// can never raise it above the compile-time maximum, so this value must be
/// compiled in. Blobs and text larger than 1e9 bytes fail to bind without it.
/// The value matches `SQLITE_MAX_LENGTH` in `Package.swift`.
const SQLITE_MAX_LENGTH: &str = "2147483645";

fn main() {
    // The script itself, and the amalgamation it compiles, are the only inputs.
    // Rebuilding the amalgamation is the slow step, so nothing else may
    // trigger it.
    println!("cargo:rerun-if-changed=build.rs");

    let manifest_dir = PathBuf::from(
        env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"),
    );
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));

    // The amalgamation lives with the Swift package, not in this crate, so the
    // Swift and Rust builds compile the same bytes. Do not copy it here: a copy
    // would drift from the file Swift ships.
    let amalgamation = manifest_dir.join("..").join("Sources").join("SQLCipher");
    let source = amalgamation.join("sqlite3.c");
    let header_dir = amalgamation.join("include");
    assert!(
        source.is_file(),
        "SQLCipher amalgamation not found at {}; this crate expects packages/libs/SQLCipher/Sources/SQLCipher",
        source.display()
    );
    println!("cargo:rerun-if-changed={}", source.display());
    println!("cargo:rerun-if-changed={}", header_dir.display());

    // openssl-sys (vendored) exports its include directory as DEP_OPENSSL_INCLUDE
    // because this crate depends on it directly. The amalgamation's OpenSSL codec
    // includes <openssl/...> headers, so it must compile against the same OpenSSL
    // that is linked, not a system copy.
    let openssl_include = PathBuf::from(
        env::var_os("DEP_OPENSSL_INCLUDE")
            .expect("openssl-sys exports DEP_OPENSSL_INCLUDE to this build script"),
    );

    cc::Build::new()
        .file(&source)
        .include(&header_dir)
        .include(&openssl_include)
        // SQLITE_HAS_CODEC switches on the pager codec hooks. Without it the
        // SQLCipher page cipher is not compiled in, and PRAGMA key does nothing.
        .define("SQLITE_HAS_CODEC", None::<&str>)
        // Temporary tables and indices live in memory, as on the Swift build.
        .define("SQLITE_TEMP_STORE", "2")
        .define("SQLITE_MAX_LENGTH", SQLITE_MAX_LENGTH)
        .define("SQLITE_EXTRA_INIT", "sqlcipher_extra_init")
        .define("SQLITE_EXTRA_INIT_MUTEXED", "sqlcipher_extra_init")
        .define("SQLITE_EXTRA_SHUTDOWN", "sqlcipher_extra_shutdown")
        // Production build with asserts off, as Package.swift does. A debug build
        // that leaves asserts on mismatches the debug-only internals the
        // amalgamation references when SQLITE_DEBUG is off.
        .define("NDEBUG", None::<&str>)
        // SQLCIPHER_CRYPTO_CC is deliberately NOT defined. Package.swift defines
        // it, so the Apple build uses CommonCrypto. The amalgamation's codec
        // selects OpenSSL when no SQLCIPHER_CRYPTO_* macro is set. CommonCrypto
        // does not exist on Linux, and this crate must build there, so the Rust
        // build uses OpenSSL on every target. The page format is the same on both
        // backends. The cross-port conformance gate
        // (packages/libs/EstateEncryption/conformance/cross-port.sh) is what
        // checks that a file written by one port opens in the other.
        //
        // Vendor warnings are not ours to fix. The amalgamation trips
        // implicit-conversion and macro-ambiguity warnings on current compilers.
        // Silencing them here is not a behaviour change.
        .warnings(false)
        // Suppress cc's plain static=sqlcipher directive: the explicit link
        // below requests whole-archive to load SQLCipher before bundled libcrypto.
        .cargo_metadata(false)
        // Writes OUT_DIR/libsqlcipher.a.
        .compile("sqlcipher");
    println!("cargo:rustc-link-lib=static:+whole-archive=sqlcipher");

    // libsqlite3-sys also emits -lsqlcipher, which needs a search path even if
    // the whole-archive link has already loaded SQLCipher's objects.
    println!("cargo:rustc-link-search=native={}", out_dir.display());
}
