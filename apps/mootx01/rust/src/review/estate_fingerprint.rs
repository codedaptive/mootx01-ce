//! `estate_fingerprint`: a compact, stable fingerprint of the active drawers.

use sha2::{Digest, Sha256};

use super::DrawerInput;

/// Compute a compact, stable fingerprint of the active estate drawers.
///
/// Input: active drawer IDs sorted alphabetically, joined by "\n".
/// Output: "sha256:{first32hexchars}:{activeCount}"
pub fn estate_fingerprint(active: &[&DrawerInput]) -> String {
    let mut sorted_ids: Vec<&str> = active.iter().map(|d| d.id.as_str()).collect();
    sorted_ids.sort_unstable();
    let joined = sorted_ids.join("\n");

    let mut hasher = Sha256::new();
    hasher.update(joined.as_bytes());
    let digest = hasher.finalize();

    // First 32 hex chars (16 bytes) — compact but collision-resistant for
    // estate-change detection.
    let hex: String = digest.iter().map(|b| format!("{:02x}", b)).collect();
    let hex32 = &hex[..32];

    format!("sha256:{}:{}", hex32, active.len())
}

#[cfg(test)]
#[path = "estate_fingerprint_tests.rs"]
mod tests;
