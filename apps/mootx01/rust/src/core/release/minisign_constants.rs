//! The minisign trust root, bounds and install hint: one table.

use std::time::Duration;

// Minisign Ed25519 public key for release signature verification, bundled at
// compile time from distribution/minisign.pub in the repository root. The installer
// shell script uses the same file at runtime (same trust source, different
// distribution path). If the key contains the PLACEHOLDER sentinel, verification
// fails closed — the operator must commit a real keypair to distribution/minisign.pub.
pub(super) const MINISIGN_PUBLIC_KEY: &str = include_str!("../../../../../../distribution/minisign.pub");

/// Upper bound on each `minisign` child (the `--version` probe and the `-V`
/// verify). A child still running at the bound is killed and the release is
/// refused. The Swift twin is `ReleaseDownloader.minisignTimeout` (same 30 s).
pub(crate) const MINISIGN_TIMEOUT: Duration = Duration::from_secs(30);

/// Maximum time to reap a `minisign` child after killing it. Verification returns
/// its error after this grace even if the child has not been reaped.
pub(super) const MINISIGN_REAP_GRACE: Duration = Duration::from_secs(2);

/// Install guidance for a `minisign` that cannot be spawned (not on PATH).
/// The Swift twin is `ReleaseDownloader.minisignInstallHint` (same bytes).
pub(super) const MINISIGN_INSTALL_HINT: &str = concat!(
    "minisign is required for release signature verification but was not found. ",
    "Install minisign: Debian/Ubuntu: apt-get install minisign | ",
    "Arch: pacman -S minisign | ",
    "Fedora: dnf install minisign | ",
    "Homebrew: brew install minisign | ",
    "Source: https://github.com/jedisct1/minisign",
);
