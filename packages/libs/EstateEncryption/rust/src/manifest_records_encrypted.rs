//! Whether an estate manifest records an encrypted estate, and the SQL that checks it.

use crate::{
    manifest_shape_check, read_no_follow, sqlite_open_v2, MigrationError, MigrationResult,
    ESTATE_MANIFEST_MAX_BYTES, ESTATE_MANIFEST_NAME, UTF8_BYTE_ORDER_MARK,
};
use std::path::Path;

/// Whether the estate manifest at `path` records an encrypted estate: its
/// top-level `encryption` member is the JSON string `"encrypted"`, exactly.
/// Content that is not UTF-8, not valid JSON, or has that member missing, of
/// another type, or of another value records nothing and returns `false`.
///
/// The manifest is read without following a link on unix. On Windows the `lstat`
/// below is the only link check, and a link swapped in between the `lstat` and
/// the read is followed (see `encrypted_estate_in`). A failure to read it returns
/// `InstallKeyUnavailable` with `directory` as its path: a link or other entry
/// that is not a regular file, a file over `ESTATE_MANIFEST_MAX_BYTES`, or a
/// read error. At most one byte past the limit is read, so a file that grows
/// after the `lstat` is still never held whole.
///
/// One leading UTF-8 byte-order mark is dropped. The JSON is then checked with
/// SQLite's JSON functions on an in-memory connection through `sqlite_open_v2`,
/// so the crate takes no JSON dependency. An initialization refusal propagates
/// unchanged; every other error is `InstallKeyUnavailable`. SQLite 3.39 and 3.53
/// were measured to read an escaped member name, a `\u0000` escape in a string,
/// and nesting past 1000 levels differently; `manifest_shape_check` refuses all
/// three first, so the result does not depend on the SQLite release linked.
pub(crate) fn manifest_records_encrypted(path: &Path, directory: &Path) -> MigrationResult<bool> {
    let unavailable = |detail: String| MigrationError::InstallKeyUnavailable {
        path: directory.display().to_string(),
        detail,
    };
    let oversize = |count: u64| {
        format!(
            "{ESTATE_MANIFEST_NAME} is {count} bytes, more than the {ESTATE_MANIFEST_MAX_BYTES} \
             an estate manifest may hold"
        )
    };
    let named = std::fs::symlink_metadata(path)
        .map_err(|e| unavailable(format!("inspect {ESTATE_MANIFEST_NAME}: {e}")))?;
    if !named.file_type().is_file() {
        return Err(unavailable(format!(
            "{ESTATE_MANIFEST_NAME} is not a regular file (links are not followed)"
        )));
    }
    if named.len() > ESTATE_MANIFEST_MAX_BYTES {
        return Err(unavailable(oversize(named.len())));
    }
    let bytes = read_no_follow(path, ESTATE_MANIFEST_MAX_BYTES + 1)
        .map_err(|e| unavailable(format!("read {ESTATE_MANIFEST_NAME}: {e}")))?;
    // The file may have grown between the `lstat` and the read.
    if bytes.len() as u64 > ESTATE_MANIFEST_MAX_BYTES {
        return Err(unavailable(format!(
            "{ESTATE_MANIFEST_NAME} grew past the {ESTATE_MANIFEST_MAX_BYTES} bytes an estate \
             manifest may hold while it was read"
        )));
    }
    let json = bytes.strip_prefix(UTF8_BYTE_ORDER_MARK).unwrap_or(&bytes);
    let Ok(text) = std::str::from_utf8(json) else {
        return Ok(false);
    };
    manifest_shape_check(json).map_err(unavailable)?;
    // A fixed text, the same in both ports; SQLite's own message differs
    // between the bindings and names nothing the user can fix.
    let parse_failed = |_: rusqlite::Error| {
        unavailable(format!("check {ESTATE_MANIFEST_NAME}: SQLite could not evaluate the manifest"))
    };
    let connection = sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())?
        .map_err(parse_failed)?;
    connection
        .query_row(ESTATE_MANIFEST_ENCRYPTED_SQL, [text], |row| row.get::<_, i64>(0))
        .map(|flag| flag == 1)
        .map_err(parse_failed)
}

/// 1 when `?1` is valid JSON whose top-level `encryption` member is the text
/// `encrypted`, else 0. `json_valid` guards `json_type`, which raises an error
/// on malformed input; `coalesce` maps a missing member (NULL) to 0. Shared
/// verbatim with the Swift port; `manifest_shape_check` runs first, because
/// SQLite 3.39 and 3.53 do not evaluate it alike on every input.
const ESTATE_MANIFEST_ENCRYPTED_SQL: &str = "SELECT CASE WHEN json_valid(?1) THEN \
     coalesce(json_type(?1, '$.encryption') = 'text' AND json_extract(?1, '$.encryption') = 'encrypted', 0) \
     ELSE 0 END";
