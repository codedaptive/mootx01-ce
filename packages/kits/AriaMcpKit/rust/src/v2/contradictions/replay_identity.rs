use sha2::{Digest, Sha256};

/// Prefix the lowercase SHA-256 of UTF-8 analysis_ref, NUL, and UTF-8 candidate_id
/// with `aria-v2:`. It must match Swift byte for byte; both ports check
/// `Tests/Conformance/aria_v2_contradiction_replay_identity.json`.
pub(super) fn replay_identity(analysis_ref: &str, candidate_id: &str) -> String {
    let mut digest = Sha256::new();
    digest.update(analysis_ref.as_bytes());
    digest.update([0]);
    digest.update(candidate_id.as_bytes());
    format!("aria-v2:{}", digest.finalize().iter().map(|byte| format!("{byte:02x}")).collect::<String>())
}
