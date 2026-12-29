//! `CURRENT_VERSION`: the installed binary's SemVer.

/// SemVer for the installed binary. Development builds carry the beta
/// pre-release component; stable builds use a bare numeric version.
/// `--version` prints it alongside `RELEASE_DATE`. Must equal the Swift
/// `Mootx01.currentVersion`; the two are bumped together.
///
/// Derived from Cargo.toml at compile time — Cargo.toml is the single source
/// (CI's candidate/release meta reads it too).
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
