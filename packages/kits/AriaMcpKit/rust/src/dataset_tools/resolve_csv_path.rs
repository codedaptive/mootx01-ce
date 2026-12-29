//! `resolve_csv_path`: resolve, confine and size-check a csv_path, with the size cap it enforces.

/// Maximum CSV file size accepted by moot_file_dataset.
///
/// 100 MiB (104,857,600 bytes).
/// Rationale: generous for substantial real-world datasets while bounding peak
/// parse memory. Larger files should be pre-split or use a streaming import path.
const CSV_SIZE_CAP_BYTES: i64 = 100 * 1_048_576;

/// Resolve, security-check, and size-check a caller-supplied csv_path.
///
/// Security rules:
///   1. Canonicalize: `std::fs::canonicalize` resolves all symlinks to get the
///      real path. The RESOLVED path is what we check and record — symlinks to
///      regular files are accepted; symlinks to directories or devices are rejected.
///   2. Regular file: must be a regular file (not a directory, device, pipe,
///      or broken symlink). Checked via `std::fs::metadata`.
///   3. Size cap: file size must be ≤ CSV_SIZE_CAP_BYTES (100 MiB). Checked
///      before reading to avoid loading an unexpectedly large file into memory.
///
/// Returns the resolved (canonical) absolute path string on success.
pub(super) fn resolve_csv_path(raw: &str) -> Result<String, String> {
    // 1. Canonicalize to resolve all symlink chains.
    let canonical = std::fs::canonicalize(raw).map_err(|e| {
        format!(
            "moot_file_dataset: csv_path does not exist or cannot be resolved: {} ({})",
            raw, e
        )
    })?;
    let resolved = canonical.to_string_lossy().into_owned();

    // 1.5. Import-root confinement.
    //
    // After canonicalization (symlinks resolved, relative components collapsed),
    // the path MUST lie inside the allowed import root. This prevents a
    // prompt-injected client from reading arbitrary filesystem locations such as
    // /etc/passwd by supplying a relative path or a symlink that escapes the
    // intended directory.
    //
    // Root resolution: the user's home directory is the default import root;
    // refuse if it cannot be found or canonicalized. Compare path components,
    // not strings, so sibling prefixes and platform separators are handled safely.
    //
    // Future: make the root configurable via estate configuration if a per-estate
    // config surface is added.
    {
        let home_raw = std::env::home_dir().ok_or_else(|| {
            "moot_file_dataset: cannot determine the home directory for the allowed import root"
                .to_string()
        })?;
        let import_root = std::fs::canonicalize(&home_raw).map_err(|e| {
            format!(
                "moot_file_dataset: allowed import root does not exist or cannot be resolved: {} ({})",
                home_raw.display(), e
            )
        })?;
        let canonical_root = import_root.to_string_lossy().into_owned();
        if !crate::path_is_within::path_is_within(&import_root, &canonical) {
            return Err(format!(
                "moot_file_dataset: csv_path must be inside the allowed import \
                root ({}): {}",
                canonical_root, resolved
            ));
        }
    }

    // 2. Check that the resolved path is a regular file.
    let meta = std::fs::metadata(&canonical).map_err(|e| {
        format!(
            "moot_file_dataset: cannot read csv_path attributes: {} ({})",
            resolved, e
        )
    })?;
    if !meta.is_file() {
        return Err(format!(
            "moot_file_dataset: csv_path must be a regular file \
            (not a directory, device, or non-file symlink target): {}",
            resolved
        ));
    }

    // 3. Size cap: reject before reading to avoid loading a very large file.
    let file_size = meta.len() as i64;
    if file_size > CSV_SIZE_CAP_BYTES {
        let cap_mib = CSV_SIZE_CAP_BYTES / 1_048_576;
        let file_mib = file_size as f64 / 1_048_576.0;
        return Err(format!(
            "moot_file_dataset: csv_path exceeds size cap \
            ({:.1} MiB > {} MiB limit): {}",
            file_mib, cap_mib, resolved
        ));
    }

    Ok(resolved)
}
