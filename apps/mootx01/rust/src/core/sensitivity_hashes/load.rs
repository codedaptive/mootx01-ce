//! Loads the sidecar.

use std::io;
use std::path::Path;

use aria_mcp::sensitivity_grant_ledger::SensitivityTier;

use super::constants::{HASH_LEN, SALT_LEN, SCHEMA_VERSION};
use super::hashes_path::hashes_path;
use super::hex_dec::hex_dec;
use super::load_error::LoadError;
use super::tier_hash::TierHash;
use super::tier_word::tier_word;
use super::SensitivityHashes;

/// Load and parse the sidecar file.
///
/// An absent file is not an error: it means both tiers are sealed, and
/// returns the empty `SensitivityHashes`. An absent salt/hash pair likewise
/// means that one tier is sealed. Anything else that cannot be read as a
/// version-1 sidecar is `LoadError::Corrupt`; see the `sensitivity_hashes`
/// module comment for why corrupt is never folded into "not configured".
pub fn load(data_dir: &Path) -> Result<SensitivityHashes, LoadError> {
    let path = hashes_path(data_dir);
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(SensitivityHashes::default()),
        // Non-UTF-8 content is damage to the file, not an I/O failure.
        Err(e) if e.kind() == io::ErrorKind::InvalidData => {
            return Err(LoadError::Corrupt("not UTF-8 text".into()))
        }
        Err(e) => return Err(LoadError::Io(e)),
    };
    let obj: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| LoadError::Corrupt(format!("not JSON: {e}")))?;
    let Some(map) = obj.as_object() else {
        return Err(LoadError::Corrupt("not a JSON object".into()));
    };

    // Schema version gate.
    match map.get("version").and_then(|v| v.as_u64()) {
        Some(SCHEMA_VERSION) => {}
        Some(other) => return Err(LoadError::Corrupt(format!("unknown version {other}"))),
        None => return Err(LoadError::Corrupt("missing version".into())),
    }

    Ok(SensitivityHashes {
        restricted: load_tier(map, SensitivityTier::Restricted)?,
        secret: load_tier(map, SensitivityTier::Secret)?,
    })
}

/// Read one tier's `<tier>_salt` / `<tier>_hash` pair: both absent is a
/// sealed tier, both present and well formed is the credential, anything in
/// between is corrupt.
fn load_tier(
    map: &serde_json::Map<String, serde_json::Value>,
    tier: SensitivityTier,
) -> Result<Option<TierHash>, LoadError> {
    let word = tier_word(tier);
    let salt_key = format!("{word}_salt");
    let hash_key = format!("{word}_hash");
    match (map.get(&salt_key), map.get(&hash_key)) {
        (None, None) => Ok(None),
        (Some(salt), Some(hash)) => {
            let salt = fixed_hex::<SALT_LEN>(salt, &salt_key)?;
            let hash = fixed_hex::<HASH_LEN>(hash, &hash_key)?;
            Ok(Some(TierHash { salt, hash }))
        }
        _ => Err(LoadError::Corrupt(format!("{word} tier has only half of its salt/hash pair"))),
    }
}

/// Decode a JSON string of exactly `N` hex-encoded bytes.
fn fixed_hex<const N: usize>(value: &serde_json::Value, key: &str) -> Result<[u8; N], LoadError> {
    let bytes = value
        .as_str()
        .and_then(hex_dec)
        .ok_or_else(|| LoadError::Corrupt(format!("{key} is not hex")))?;
    <[u8; N]>::try_from(bytes.as_slice())
        .map_err(|_| LoadError::Corrupt(format!("{key} is {} bytes, expected {N}", bytes.len())))
}
