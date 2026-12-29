// settings.rs — product settings read from and written to `config.json`.
//
// Kept past 150 lines: the private file helpers below are shared by the seeder and both
// writers; moving them to a child module would need pub(super).

use std::path::{Path, PathBuf};

/// Name of the settings file inside the configuration directory.
const FILE_NAME: &str = "config.json";

mod product_settings;
mod default_models_release_catalog;
mod product_settings_default;
mod load;
mod load_from_file;
mod parse_settings;
mod seed_defaults_if_absent;
mod write_values;
mod setting_value;
mod setting_value_from_string;
mod setting_value_from_str;
mod setting_value_from_bool;
mod setting_value_into_json;
mod remove_values;
mod read_config_root;
mod encode_and_write;
mod set_at_paths;
mod write_nested_values;

pub use product_settings::ProductSettings;
pub use default_models_release_catalog::DEFAULT_MODELS_RELEASE_CATALOG;
pub use load::load;
pub(crate) use load_from_file::load_from_file;
pub(crate) use parse_settings::parse_settings;
pub use seed_defaults_if_absent::seed_defaults_if_absent;
pub use write_values::write_values;
pub use setting_value::SettingValue;
pub use remove_values::remove_values;
pub use write_nested_values::write_nested_values;

/// The refusal for `config.json` bytes the readability rule refuses (SPEC B-8a):
/// empty or whitespace-only text, text that is not JSON, a byte-order mark,
/// UTF-16, a repeated key, a trailing comma, an out-of-bound number, a control
/// byte, or nesting deeper than 64 levels. The seeder and both writers give this
/// reason for such a file; the Swift writers give the same words (the Swift seeder
/// reports a refusal as `false`).
const UNREADABLE: &str = "config.json is unreadable";

/// The refusal for readable `config.json` text whose root is not a JSON object.
const NOT_AN_OBJECT: &str = "config.json is not a JSON object";

/// The root object of `config.json` bytes, or the reason the bytes are refused.
/// Bytes the readability rule refuses are refused, and so is readable text
/// whose root is not an object. The seeder and both writers refuse these, so
/// none of them overwrites a file it cannot read.
fn readable_root(
    bytes: &[u8],
) -> Result<serde_json::Map<String, serde_json::Value>, &'static str> {
    if !crate::config_json::is_readable(bytes) {
        return Err(UNREADABLE);
    }
    match serde_json::from_slice::<serde_json::Value>(bytes) {
        Ok(serde_json::Value::Object(map)) => Ok(map),
        _ => Err(NOT_AN_OBJECT),
    }
}

/// The most symbolic links `resolve_write_path` follows from `config.json` before it
/// refuses the write. The bound is this loop's own: each link is read with
/// `read_link` and followed here, so a chain may be longer than one kernel path
/// lookup accepts. A chain still a link after that many hops is a loop or an absurd
/// chain, so the write fails rather than guess where the content belongs.
const MAX_LINK_HOPS: usize = 40;

/// The path a write to `path` lands on: `path` followed link by link until it is
/// not a symbolic link. A relative destination is joined to the directory that
/// holds its link, and any `..` in it is left for the kernel to apply, as the
/// kernel applies it when it follows the link itself. The result need not exist:
/// a missing path, or the destination of a dangling link, is where the write
/// creates the file. Fails when the chain is still a link after `MAX_LINK_HOPS`
/// hops, and when `symlink_metadata` fails for any reason but NotFound (an
/// unsearchable directory, a non-directory path component).
///
/// Each link is examined with `symlink_metadata` and read with `read_link`, one at a
/// time, so the kernel never follows the chain as a single lookup. Every write entry
/// point resolves first and reads the path it returns, so the read and the write
/// name the same file. The error is an I/O error; each caller adds the
/// write-failure reason.
fn resolve_write_path(path: &Path) -> std::io::Result<PathBuf> {
    let mut current = path.to_path_buf();
    let mut hops = 0;
    loop {
        let metadata = match std::fs::symlink_metadata(&current) {
            Ok(metadata) => metadata,
            // A missing path is not a link; the write creates the file there.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(current),
            Err(error) => return Err(error),
        };
        if !metadata.file_type().is_symlink() {
            return Ok(current);
        }
        if hops == MAX_LINK_HOPS {
            return Err(std::io::Error::other("too many levels of symbolic links"));
        }
        hops += 1;
        let destination = std::fs::read_link(&current)?;
        current = if destination.is_absolute() {
            destination
        } else {
            current.parent().unwrap_or(Path::new(".")).join(destination)
        };
    }
}

/// The permission bits a replacement of `resolved` keeps: the file's
/// `st_mode & 0o777` as it is now, or `None` when there is no file yet. A new file
/// takes the default mode, 0666 masked by the umask, as `OpenOptions` gives it.
#[cfg(unix)]
fn kept_mode(resolved: &Path) -> std::io::Result<Option<u32>> {
    use std::os::unix::fs::PermissionsExt;
    match std::fs::metadata(resolved) {
        Ok(metadata) => Ok(Some(metadata.permissions().mode() & 0o777)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Non-unix targets have no permission bits to keep, so a replacement takes the
/// default mode.
#[cfg(not(unix))]
fn kept_mode(_resolved: &Path) -> std::io::Result<Option<u32>> {
    Ok(None)
}

/// Creates the temporary sibling exclusively. With a kept mode it is created with
/// that mode, which the umask can only narrow, so it is never wider than the file
/// it replaces. `set_kept_mode` then sets the exact bits before any content is
/// written.
#[cfg(unix)]
fn create_temporary(temporary: &Path, mode: Option<u32>) -> std::io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    if let Some(bits) = mode {
        options.mode(bits);
    }
    options.open(temporary)
}

/// Non-unix targets create the sibling with the default mode.
#[cfg(not(unix))]
fn create_temporary(temporary: &Path, _mode: Option<u32>) -> std::io::Result<std::fs::File> {
    std::fs::OpenOptions::new().write(true).create_new(true).open(temporary)
}

/// Sets the open temporary file's permission bits to `mode` exactly. It uses
/// fchmod, so the umask does not change them, and it runs before any content is
/// written.
#[cfg(unix)]
fn set_kept_mode(file: &std::fs::File, mode: Option<u32>) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    match mode {
        Some(bits) => file.set_permissions(std::fs::Permissions::from_mode(bits)),
        None => Ok(()),
    }
}

/// Non-unix targets keep no permission bits, so there is nothing to set.
#[cfg(not(unix))]
fn set_kept_mode(_file: &std::fs::File, _mode: Option<u32>) -> std::io::Result<()> {
    Ok(())
}

/// Write `bytes` over `resolved`, atomically (SPEC B-18).
///
/// `resolved` is a path `resolve_write_path` returned, so it is not a symbolic link
/// and this function does not follow one. Every caller resolves first and reads the
/// same path, so the read and the write name one file and every link in the chain
/// stays a link to the same destination. A destination that does not exist yet is
/// created at that path; its directory is not created, so a missing directory fails
/// the write.
///
/// A replacement keeps the permission bits of the file it replaces, exactly,
/// whatever the umask. A new file takes the default mode, 0666 masked by the umask.
///
/// The content goes to a temporary sibling of the resolved file, which is then
/// renamed over it, so either the whole new content replaces the file or the file
/// is unchanged. The sibling is in the resolved file's directory because `rename`
/// replaces a file atomically only within one filesystem. Its name embeds the
/// process id and a nanosecond clock reading, so concurrent writers do not normally
/// collide, and `create_new` makes a clash a failed write instead of an overwrite.
/// A failed create returns without removing anything, because this call did not
/// create that file. The sibling is created with the kept mode, and its exact bits
/// are set before any content is written, so it is never wider than the file it
/// replaces. The content is synced before the rename so the renamed file never
/// holds bytes that were not flushed. The directory is not synced after the rename,
/// so a crash just after a successful return may still show the previous file. Any
/// error once the sibling exists removes it, so a failed write leaves no temporary
/// file behind.
fn write_atomically(resolved: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mode = kept_mode(resolved)?;
    let directory = resolved.parent().unwrap_or_else(|| Path::new("."));
    let file_name = resolved.file_name().unwrap_or(std::ffi::OsStr::new(FILE_NAME)).to_string_lossy();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let temporary = directory.join(format!(".{file_name}.{}.{nanos}.tmp", std::process::id()));
    let mut file = create_temporary(&temporary, mode)?;
    let synced = set_kept_mode(&file, mode)
        .and_then(|()| file.write_all(bytes))
        .and_then(|()| file.sync_all());
    // Closed before the rename and the removal, so no handle is held across them.
    drop(file);
    let written = synced.and_then(|()| std::fs::rename(&temporary, resolved));
    if written.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    written
}

#[cfg(test)]
#[path = "settings/settings_tests.rs"]
mod tests;
