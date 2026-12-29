//! Writes the sidecar.

use std::io;
use std::path::Path;

use aria_mcp::sensitivity_grant_ledger::SensitivityTier;

use crate::core::create_owner_only::create_owner_only;

use super::constants::SCHEMA_VERSION;
use super::hashes_path::hashes_path;
use super::hex_enc::hex_enc;
use super::tier_word::tier_word;
use super::SensitivityHashes;

/// Write the sidecar to disk: the version and the pair of every tier that is
/// set. A sealed tier writes no keys, so it stays sealed on reload.
///
/// The write goes to a sibling staging file that is then renamed over the
/// sidecar, so an interrupted write leaves the previous file intact rather
/// than a truncated one (which would read as corrupt and refuse every gated
/// command). The staging file is always freshly created owner-only, never
/// reused (see `write_private`), so the hashes are not readable by other
/// users. Two concurrent saves contend for the one staging path; the loser
/// fails and reports the error, leaving no partial file: on Unix its rename,
/// after the other save unlinked its staging file; on Windows its unlink or
/// create while the other save has the staging file open with no sharing, or
/// its rename, if the other save unlinked the staging file after it was
/// written. A staging file that cannot be made owner-only fails the save with
/// that error.
pub fn save(data_dir: &Path, hashes: &SensitivityHashes) -> io::Result<()> {
    let mut json = serde_json::Map::new();
    json.insert("version".into(), serde_json::Value::from(SCHEMA_VERSION));
    for tier in [SensitivityTier::Restricted, SensitivityTier::Secret] {
        if let Some(credential) = hashes.tier(tier) {
            let word = tier_word(tier);
            json.insert(format!("{word}_salt"), hex_enc(&credential.salt).into());
            json.insert(format!("{word}_hash"), hex_enc(&credential.hash).into());
        }
    }
    let text = serde_json::to_string_pretty(&serde_json::Value::Object(json))?;
    std::fs::create_dir_all(data_dir)?;
    let staging = data_dir.join("sensitivity_hashes.json.tmp");
    write_private(&staging, text.as_bytes())?;
    std::fs::rename(&staging, hashes_path(data_dir))
}

/// Write `data` to `path` as an owner-only file, synced to disk before the
/// caller renames it into place.
///
/// Removes whatever sits at `path` (a stale staging file or a planted
/// symlink), then creates it new through `create_owner_only`: on Unix
/// exclusively (`create_new`, O_EXCL) with `O_NOFOLLOW` and mode 0600; on
/// Windows with the owner-only access list (one entry for the process's user,
/// inheritance off) given at creation. The file's privacy is its own and does
/// not rely on the data directory's permissions. Permissions apply only when
/// the open creates the file, and opening an existing path keeps that file's
/// permissions and writes through a symlink, so the path is never reused.
fn write_private(path: &Path, data: &[u8]) -> io::Result<()> {
    use std::io::Write;
    // remove_file on a symlink removes the link, not its target.
    match std::fs::remove_file(path) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    // The create fails if anything reappeared at the path between the remove
    // and the open.
    let mut file = create_owner_only(path)?;
    file.write_all(data)?;
    file.sync_all()
}
