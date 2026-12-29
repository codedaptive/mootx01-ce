use std::collections::BTreeSet;
use std::path::Path;
use serde_json::Value;
use crate::is_digest::is_digest;
use super::{INSTALLED_PACKAGE_FILE, INSTALLED_PACKAGE_MAXIMUM_BYTES, INSTALLED_PACKAGE_SCHEMA_VERSION, InstalledModelPackage, PinnedFile, is_model_package_id, is_package_path, is_valid_weights_id, json_integer_literal, parse_first_wins_json, regular_files_under, verify_pinned_file};

impl InstalledModelPackage {
    /// A record from its values, validated as `from_slice` validates. The error
    /// names the broken rule.
    pub fn new(id: &str, kind: &str, runtime: &str, archive_sha256: &str, weights_id: &str,
               mut files: Vec<PinnedFile>) -> Result<Self, String> {
        if !is_model_package_id(id) { return Err("model package id is invalid".into()); }
        if kind.is_empty() || runtime.is_empty() { return Err("model package kind or runtime is empty".into()); }
        if !is_digest(archive_sha256) { return Err("model package archive sha256 is invalid".into()); }
        if !is_valid_weights_id(weights_id) { return Err("model package weights_id is invalid".into()); }
        if files.is_empty() { return Err("model package lists no files".into()); }
        let mut seen = BTreeSet::new();
        for file in &files {
            if !is_package_path(&file.path) || file.path == INSTALLED_PACKAGE_FILE {
                return Err("model package lists an invalid path".into());
            }
            if !is_digest(&file.sha256) || file.bytes < 0 {
                return Err(format!("model package pins an invalid sha256 or size for {}", file.path));
            }
            if !seen.insert(file.path.clone()) { return Err(format!("model package lists {} twice", file.path)); }
        }
        files.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(Self { id: id.into(), kind: kind.into(), runtime: runtime.into(), archive_sha256: archive_sha256.into(),
                  weights_id: weights_id.into(), files })
    }

    /// Parse and validate record bytes. Integers must be JSON integer literals;
    /// unknown keys are ignored; a repeated key keeps its first value.
    pub fn from_slice(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() as u64 > INSTALLED_PACKAGE_MAXIMUM_BYTES { return Err("model package record does not parse".into()); }
        let root = parse_first_wins_json(bytes).ok_or("model package record does not parse")?;
        let object = root.as_object().ok_or("model package record does not parse")?;
        if json_integer_literal(object.get("schema_version")) != Some(INSTALLED_PACKAGE_SCHEMA_VERSION) {
            return Err("model package record schema_version is unsupported".into());
        }
        let text = |key: &str| object.get(key).and_then(Value::as_str)
            .ok_or_else(|| format!("model package record has no {key}"));
        let raw_files = object.get("files").and_then(Value::as_array).ok_or("model package record has no files")?;
        let mut files = Vec::new();
        for raw in raw_files {
            let entry = raw.as_object().ok_or("model package record has an invalid file entry")?;
            match (entry.get("path").and_then(Value::as_str), entry.get("sha256").and_then(Value::as_str),
                   json_integer_literal(entry.get("bytes"))) {
                (Some(path), Some(sha256), Some(bytes)) =>
                    files.push(PinnedFile { path: path.into(), sha256: sha256.into(), bytes }),
                _ => return Err("model package record has an invalid file entry".into()),
            }
        }
        Self::new(&text("id")?, &text("kind")?, &text("runtime")?, &text("archive_sha256")?, &text("weights_id")?, files)
    }

    /// The record's bytes: sorted keys, files sorted by path.
    pub fn to_bytes(&self) -> Vec<u8> {
        let files: Vec<Value> = self.files.iter().map(|f| serde_json::json!({
            "bytes": f.bytes, "path": f.path, "sha256": f.sha256 })).collect();
        let root = serde_json::json!({
            "archive_sha256": self.archive_sha256, "files": files, "id": self.id, "kind": self.kind,
            "runtime": self.runtime, "schema_version": INSTALLED_PACKAGE_SCHEMA_VERSION, "weights_id": self.weights_id,
        });
        serde_json::to_vec_pretty(&root).expect("a JSON value serializes")
    }

    /// The record at the root of `directory`, or `None` when it has none. A
    /// record that is not a regular file, is oversized, or does not validate is
    /// an error.
    pub fn read(directory: &Path) -> Result<Option<Self>, String> {
        let path = directory.join(INSTALLED_PACKAGE_FILE);
        let metadata = match std::fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err("model package record is unreadable".into()),
        };
        if !metadata.is_file() || metadata.len() > INSTALLED_PACKAGE_MAXIMUM_BYTES {
            return Err("model package record is not a regular file within its size bound".into());
        }
        let bytes = std::fs::read(&path).map_err(|_| "model package record is unreadable".to_string())?;
        Self::from_slice(&bytes).map(Some)
    }

    /// Verify `directory` against the record: it holds exactly the listed files
    /// (plus the record), none a symlink or other non-regular file, each of its
    /// pinned size (checked before reading) and sha256. The error names the
    /// first difference.
    pub fn verify(&self, directory: &Path) -> Result<(), String> {
        let present = regular_files_under(directory)?;
        let listed: BTreeSet<&str> = self.files.iter().map(|f| f.path.as_str()).collect();
        if let Some(extra) = present.iter().find(|p| p.as_str() != INSTALLED_PACKAGE_FILE && !listed.contains(p.as_str())) {
            return Err(format!("model package holds {extra}, which its record does not list"));
        }
        for file in &self.files {
            if !present.contains(&file.path) { return Err(format!("model package is missing {}", file.path)); }
            verify_pinned_file(file, &directory.join(&file.path))?;
        }
        Ok(())
    }
}
