use sha2::{Digest, Sha256};
use std::io;
use std::path::{Path, PathBuf};

use super::file_sets;
use super::known_tokenizer_hashes::known_tokenizer_hashes;

/// Returns `Some(dir)` when the directory exists, one complete file set for
/// the model is present, and vocab.txt sha256 matches the known hash. Returns `None`
/// with one stderr line on sha256 mismatch; returns `None` silently on
/// absence so the caller can continue to the next search slot.
pub(super) fn verified(dir: &Path, model_id: &str, source: &str) -> Option<PathBuf> {
    if !dir.is_dir() {
        return None;
    }

    // Confirm one complete file set is present.
    let hashes = known_tokenizer_hashes();
    let Some(sets) = file_sets(model_id) else {
        eprintln!("[ModelDirectoryResolver] unknown model ID {model_id} — no required-file list");
        return None;
    };
    if !sets.iter().any(|set| set.is_present(dir)) {
        // No complete set in this slot: move on to next slot silently.
        return None;
    }

    // Verify vocab.txt sha256 as the integrity sentinel.
    let Some(&expected) = hashes.get(model_id) else {
        eprintln!("[ModelDirectoryResolver] no known tokenizer_hash for {model_id}");
        return None;
    };
    let vocab_path = dir.join("vocab.txt");
    match sha256_hex_file(&vocab_path) {
        Err(e) => {
            eprintln!(
                "[ModelDirectoryResolver] cannot read vocab.txt at {}: {e}",
                vocab_path.display()
            );
            return None;
        }
        Ok(actual) if actual != expected => {
            eprintln!(
                "[ModelDirectoryResolver] vocab.txt sha256 mismatch for {model_id} \
                 in {source} slot — expected {expected}, got {actual}. \
                 Session runs lexical-only."
            );
            return None;
        }
        Ok(_) => {}
    }

    Some(dir.to_path_buf())
}

/// Compute the sha256 hex digest of a file. Returns an error when the file
/// cannot be read.
fn sha256_hex_file(path: &Path) -> io::Result<String> {
    let bytes = std::fs::read(path)?;
    let digest = Sha256::digest(&bytes);
    Ok(hex_encode(&digest))
}

/// Encode bytes as lowercase hex.
fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
