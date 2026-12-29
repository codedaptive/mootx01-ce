//! commands/models/maximum_archive_bytes.rs — the byte cap of a package's release tarball.

use model_runtime_kit::PinnedFile;

/// The most bytes a package's release tarball may hold: its pinned files, a
/// 1 KiB tar header and padding allowance per file, a thirty-second for gzip
/// on incompressible data, and 1 MiB for directories and the archive's end.
/// A fetch past it stops during the transfer, so a hostile host cannot fill
/// the disk before the sha256 check refuses the bytes.
///
/// The arithmetic saturates at `i64::MAX`, so a manifest's pins can never
/// overflow it.
pub fn maximum_archive_bytes(files: &[PinnedFile]) -> u64 {
    let total = files.iter().fold(0u64, |sum, f| sum.saturating_add(f.bytes.max(0) as u64));
    let cap = total.saturating_add(total / 32).saturating_add(1024u64.saturating_mul(files.len() as u64 + 1)).saturating_add(1 << 20);
    cap.min(i64::MAX as u64)
}
