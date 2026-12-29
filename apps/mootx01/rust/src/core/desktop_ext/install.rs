//! `install`: the three writes that register mootx01 as a Claude Desktop extension.

use super::EXTENSION_ID;
use crate::core::clients::McpClient;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::Path;

/// Install (or refresh) the Desktop extension for `client` (claude-desktop).
/// Returns `Ok(false)` when Claude Desktop's data dir is not present on this
/// machine (nothing to do); `Err` only on a genuine write failure.
pub fn install(
    client: &McpClient,
    home: &Path,
    binary_path: &str,
    version: &str,
) -> std::io::Result<bool> {
    // The Claude data dir is the directory that holds claude_desktop_config.json
    // — the same dir Desktop keeps its extension registry in. On Windows this
    // resolution reads %LOCALAPPDATA% (MSIX Store layout), NOT `home` — which is
    // why the unit test calls `install_into` with an explicit dir instead of
    // this resolver (a temp `home` would not stop a write to the live registry).
    let config = match client.config_path(home) {
        Some(c) => c,
        None => return Ok(false),
    };
    let claude_dir = match config.parent() {
        Some(d) => d.to_path_buf(),
        None => return Ok(false),
    };
    if !claude_dir.exists() {
        return Ok(false);
    }
    install_into(&claude_dir, binary_path, version)?;
    Ok(true)
}

/// The three writes, into an explicit Claude data dir. Split from `install` so
/// the writes are testable hermetically on every platform (no env-dependent
/// path resolution).
fn install_into(claude_dir: &Path, binary_path: &str, version: &str) -> std::io::Result<()> {

    // Manifest — display_name matches `name` ("mootx01") so this collapses with
    // the raw mcpServers entry install also writes.
    let manifest = json!({
        "manifest_version": "0.2",
        "name": "mootx01",
        "display_name": "mootx01",
        "version": version,
        "description": "MOOTx01 as active long-term memory and a low-token reasoning substrate: recall, analyze, contradiction-check, and write back durable knowledge.",
        "author": { "name": "Codedaptive", "url": "https://mootx01.ai" },
        "homepage": "https://mootx01.ai",
        "server": {
            "type": "binary",
            "entry_point": "mootx01",
            "mcp_config": { "command": binary_path, "args": ["proxy"], "env": {} }
        }
    });
    let manifest_bytes = serde_json::to_vec_pretty(&manifest)?;

    // 1. Unpack the manifest into the extensions dir.
    let ext_dir = claude_dir.join("Claude Extensions").join(EXTENSION_ID);
    std::fs::create_dir_all(&ext_dir)?;
    std::fs::write(ext_dir.join("manifest.json"), &manifest_bytes)?;

    // 2. Register it (merge — never clobber other installed extensions). The
    //    hash is a record only: Desktop discards the .mcpb after unpacking and
    //    zip output is non-deterministic, so it cannot re-derive it on load — a
    //    stable sha256 of the manifest serves.
    let reg_path = claude_dir.join("extensions-installations.json");
    let mut reg: Value = std::fs::read(&reg_path)
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .filter(|v| v.is_object())
        .unwrap_or_else(|| json!({}));
    let hash: String = {
        let mut h = Sha256::new();
        h.update(&manifest_bytes);
        h.finalize().iter().map(|b| format!("{b:02x}")).collect()
    };
    let entry = json!({
        "id": EXTENSION_ID,
        "version": version,
        "hash": hash,
        "installedAt": now_iso8601(),
        "manifest": manifest,
        "signatureInfo": { "status": "unsigned" },
        "source": "local"
    });
    {
        let obj = reg.as_object_mut().expect("reg is an object");
        let exts = obj.entry("extensions").or_insert_with(|| json!({}));
        if !exts.is_object() {
            *exts = json!({});
        }
        exts.as_object_mut()
            .expect("extensions is an object")
            .insert(EXTENSION_ID.to_string(), entry);
    }
    std::fs::write(&reg_path, serde_json::to_vec_pretty(&reg)?)?;

    // 3. Enable it — the enabled flag lives in a separate settings file, and an
    //    absent file reads as DISABLED (the extension would install but stay off
    //    until the user toggles it).
    let settings_dir = claude_dir.join("Claude Extensions Settings");
    std::fs::create_dir_all(&settings_dir)?;
    std::fs::write(
        settings_dir.join(format!("{EXTENSION_ID}.json")),
        serde_json::to_vec(&json!({ "isEnabled": true }))?,
    )?;

    Ok(())
}

/// ISO8601 UTC timestamp `yyyy-mm-ddTHH:MM:SS.000Z`, dependency-free (the crate
/// ships no chrono). Civil-from-days (Howard Hinnant) per `depth::backup_stamp`.
fn now_iso8601() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (h, mi, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}.000Z")
}

#[cfg(test)]
#[path = "install_tests.rs"]
mod tests;
