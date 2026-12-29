//! commands/models/models_manifest_impl.rs — `ModelsManifest`' methods: parse and validate, the shipped path,
//! load from a path or URL; with the size bound, runtime list and entry parser only
//! they use.

use std::path::{Path, PathBuf};

use model_runtime_kit::{InstalledModelPackage, PinnedFile};
use serde_json::Value;

use super::curl_https::curl_https;
use super::package_url::{file_url_path, is_package_url};
use super::refuse_second_default::refuse_second_default;
use super::{ManifestEntry, ModelsManifest, KINDS};

/// A manifest lists packages and their files; anything larger is refused unread.
const MAXIMUM_MANIFEST_BYTES: u64 = 4 << 20;
const RUNTIMES: [&str; 3] = ["coreai", "candle", "onnx"];

impl ModelsManifest {
    /// Parse and validate manifest bytes; the error names the broken rule.
    pub fn from_slice(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() as u64 > MAXIMUM_MANIFEST_BYTES { return Err("models manifest does not parse".into()); }
        let root = model_runtime_kit::parse_first_wins_json(bytes).ok_or("models manifest does not parse")?;
        let root = root.as_object().ok_or("models manifest does not parse")?;
        if model_runtime_kit::json_integer_literal(root.get("schema_version")) != Some(1) {
            return Err("models manifest schema_version is unsupported".into());
        }
        let raw = root.get("packages").and_then(Value::as_array).ok_or("models manifest has no packages")?;
        let mut packages = Vec::new();
        for entry in raw {
            packages.push(entry_from(entry.as_object().ok_or("models manifest has an invalid package entry")?)?);
        }
        let mut ids: Vec<&str> = packages.iter().map(|p| p.id.as_str()).collect();
        ids.sort_unstable();
        if ids.windows(2).any(|w| w[0] == w[1]) { return Err("models manifest lists a package id twice".into()); }
        refuse_second_default(&packages)?;
        Ok(Self { packages })
    }

    /// The shipped manifest in the installed share of `executable`,
    /// `<share>/models.json` (`moot_product_identity::installed_share`).
    pub fn default_path(executable: &Path) -> PathBuf {
        moot_product_identity::installed_share::share_dir(executable).join("models.json")
    }

    /// The manifest at `location`: a path, or a `file` or `https` URL.
    pub fn load(location: &str) -> Result<Self, String> {
        let bytes = if location.starts_with("https://") {
            curl_https(std::ffi::OsStr::new("curl"), location, None, MAXIMUM_MANIFEST_BYTES)
                .map_err(|error| format!("models manifest {location} could not be fetched: {}", error.reason))?
        } else {
            let path = match location.strip_prefix("file://") { Some(_) => file_url_path(location)?, None => PathBuf::from(location) };
            let unreadable = || format!("models manifest {} is not a readable file within its size bound", path.display());
            // `symlink_metadata`: a symlinked manifest is refused.
            std::fs::symlink_metadata(&path).ok().filter(|m| m.is_file() && m.len() <= MAXIMUM_MANIFEST_BYTES).ok_or_else(unreadable)?;
            std::fs::read(&path).map_err(|_| unreadable())?
        };
        Self::from_slice(&bytes)
    }
}

fn entry_from(object: &serde_json::Map<String, Value>) -> Result<ManifestEntry, String> {
    let text = |key: &str| object.get(key).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned)
        .ok_or_else(|| format!("models manifest entry has no {key}"));
    let id = text("id")?;
    let refuse = |reason: &str| format!("models manifest entry {id}: {reason}");
    if !model_runtime_kit::is_model_package_id(&id) { return Err("models manifest entry id is invalid".into()); }
    let kind = text("kind")?;
    if !KINDS.contains(&kind.as_str()) {
        return Err(refuse("kind is not finder, extractor, judge, base or adapter"));
    }
    let shape = match object.get("shape") {
        None | Some(Value::Null) => None,
        Some(Value::String(value)) if kind == "finder" && (value == "fact" || value == "factoid") => Some(value.clone()),
        Some(_) => return Err(refuse("shape is fact or factoid, on a finder only")),
    };
    let runtime = text("runtime")?;
    if !RUNTIMES.contains(&runtime.as_str()) { return Err(refuse("runtime is not coreai, candle or onnx")); }
    let resident = match kind.as_str() {
        "base" => Some("a base"),
        "adapter" => Some("an adapter"),
        _ => None,
    };
    if let Some(package) = resident.filter(|_| !matches!(runtime.as_str(), "coreai" | "onnx")) {
        return Err(refuse(&format!("{package} runtime is coreai or onnx")));
    }
    let url = text("url")?;
    if !is_package_url(&url) { return Err(refuse("url is not an https or file URL")); }
    let sha256 = text("sha256")?;
    if sha256.len() != 64 || !sha256.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return Err(refuse("sha256 is not 64 lowercase hex characters"));
    }
    let weights_id = text("weights_id")?;
    if !model_runtime_kit::is_valid_weights_id(&weights_id) {
        return Err(refuse("weights_id is not <name>@<sha256>"));
    }
    let raw = object.get("files").and_then(Value::as_array).filter(|f| !f.is_empty())
        .ok_or_else(|| refuse("files lists nothing"))?;
    let mut files = Vec::new();
    for file in raw {
        match (file.get("path").and_then(Value::as_str), file.get("sha256").and_then(Value::as_str),
               model_runtime_kit::json_integer_literal(file.get("bytes"))) {
            (Some(path), Some(sha), Some(bytes)) => files.push(PinnedFile { path: path.into(), sha256: sha.into(), bytes }),
            _ => return Err(refuse("files holds an invalid entry")),
        }
    }
    // The record's own rules (paths, digests, sizes, no duplicate) apply to the manifest's list.
    InstalledModelPackage::new(&id, &kind, &runtime, &sha256, &weights_id, files.clone()).map_err(|reason| refuse(&reason))?;
    let is_default = match object.get("default") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(value)) => *value,
        Some(_) => return Err(refuse("default is not a boolean")),
    };
    Ok(ManifestEntry { id, kind, shape, runtime, url, sha256, weights_id, files, is_default })
}
