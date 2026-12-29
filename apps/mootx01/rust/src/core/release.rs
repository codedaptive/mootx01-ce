//! core/release.rs — GitHub release download / verify / place for `upgrade`.
//!
//! ⚠️ EDITION-DIVERGENT — DO NOT let an EE→CE sync overwrite this file.
//! CE ships the minisign Ed25519 signature-verification path (CAND-004) wired
//! into this module; EE's copy differs. The push-script / moot-packager sync
//! MUST exclude `apps/mootx01/rust/src/core/release.rs`, the `release/` folder beside it
//! (and `distribution/minisign.pub`)
//! from byte-identical replacement, or CE's minisign trust root is silently lost.
//! If you are reconciling editions, port changes by hand — never bulk-copy.

//! The index of `release/`, one item per file; the minisign constants are one
//! table, `release/minisign_constants.rs`.

mod curl_timeouts;
mod download_and_verify;
mod is_newer;
mod latest_version;
mod latest_version_within;
mod minisign_constants;
mod place_binary;
mod platform;
mod release_asset_name;
mod release_curl;
mod release_error;
mod repo;
mod sha256_hex;
mod stage_minisign_public_key;
#[cfg(test)]
mod test_support;
mod unsafe_link_member_reason;
mod unsafe_member_reason;
mod upgrade_placements;
mod validate_tarball_links;
mod validate_tarball_members;
mod verify_minisign_signature;
mod verify_minisign_signature_with;
mod wait_for_minisign;

pub(crate) use curl_timeouts::CURL_TIMEOUTS;
pub use download_and_verify::download_and_verify;
pub use is_newer::is_newer;
pub use latest_version::latest_version;
pub use latest_version_within::latest_version_within;
pub(crate) use minisign_constants::MINISIGN_TIMEOUT;
pub use place_binary::place_binary;
pub use platform::platform;
pub use release_asset_name::release_asset_name;
pub use release_error::ReleaseError;
pub use repo::REPO;
pub use sha256_hex::sha256_hex;
pub(crate) use stage_minisign_public_key::stage_minisign_public_key;
pub use unsafe_member_reason::unsafe_member_reason;
pub use upgrade_placements::upgrade_placements;
pub use validate_tarball_members::validate_tarball_members;
pub use verify_minisign_signature::verify_minisign_signature;
pub(crate) use verify_minisign_signature_with::verify_minisign_signature_with;
