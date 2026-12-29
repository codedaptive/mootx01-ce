//! `VaultExportManifest`'s JSON codec: decode, canonical encode, and the base a
//! merge starts from. Messages match Swift's `VaultExportManifest+Codec`.

use std::collections::BTreeMap;

use crate::error::VaultKitError;
use crate::manifest_json_value::ManifestJsonValue;
use crate::vault_export_manifest::VaultExportManifest;
use crate::vault_export_manifest_entry::VaultExportManifestEntry;

fn adapter_error(message: &str) -> VaultKitError {
    VaultKitError::AdapterError(message.to_owned())
}

impl VaultExportManifest {
    /// Decode a manifest from any valid JSON layout (compact or pretty, `\/` or `/`).
    ///
    /// The root and `files` must be objects, `exportedAt` a string, `noteCount` and
    /// `version` (each when present) integers, and each entry an object whose
    /// `sha256` is a string and whose `drawerID`, when present and not `null`, is a
    /// string. Anything else is `VaultKitError::AdapterError`. A present `noteCount`
    /// is kept as written; an absent one is the number of entries in the decoded
    /// `files` (keys equal under Unicode NFC count once: the first wins). Unknown keys at
    /// the top level and in entries are kept, numbers among them as their source text.
    pub fn decode(data: &[u8]) -> Result<Self, VaultKitError> {
        let ManifestJsonValue::Object(mut top) = ManifestJsonValue::parse(data)? else {
            return Err(adapter_error("The export manifest is not a JSON object"));
        };
        let version = top.remove("version").map(|value| value.manifest_integer("version")).transpose()?;
        let Some(ManifestJsonValue::String(exported_at)) = top.remove("exportedAt") else {
            return Err(adapter_error("The export manifest's exportedAt is missing or not a string"));
        };
        let note_count = top.remove("noteCount");
        let Some(ManifestJsonValue::Object(raw_files)) = top.remove("files") else {
            return Err(adapter_error("The export manifest's files is missing or not an object"));
        };
        let note_count = note_count.map(|value| value.manifest_integer("noteCount")).transpose()?;
        let files: BTreeMap<_, _> = raw_files
            .into_iter()
            .map(|(path, value)| Ok((path, entry(value)?)))
            .collect::<Result<_, VaultKitError>>()?;
        let note_count = note_count.unwrap_or_else(|| i64::try_from(files.len()).unwrap_or(i64::MAX));
        Ok(Self { version, exported_at, note_count, files, unknown: top })
    }

    /// The manifest as canonical JSON bytes: compact, keys sorted by UTF-8 bytes,
    /// minimal string escaping, `drawerID` omitted when `None`, `version` omitted
    /// when `None`, no trailing newline. `ManifestJsonValue::canonical_json` gives
    /// the exact form.
    pub fn encoded(&self) -> Vec<u8> {
        let mut top = self.unknown.clone();
        if let Some(version) = self.version {
            top.insert("version".to_owned(), ManifestJsonValue::manifest_integer_value(version));
        }
        top.insert("exportedAt".to_owned(), ManifestJsonValue::String(self.exported_at.clone()));
        top.insert("noteCount".to_owned(), ManifestJsonValue::manifest_integer_value(self.note_count));
        let files = self.files.iter().map(|(path, stamp)| (path.clone(), entry_value(stamp)));
        top.insert("files".to_owned(), ManifestJsonValue::Object(files.collect()));
        ManifestJsonValue::Object(top).canonical_json().into_bytes()
    }

    /// The manifest a merge starts from: `existing` decoded, or `empty()` when
    /// there is none. A manifest newer than `SCHEMA_VERSION` is
    /// `VaultKitError::AdapterError`, so a merge never rewrites a format it does
    /// not know.
    // Its callers are the on-disk `merge`, built on unix and Windows, and the
    // test-only in-memory resident vault files.
    #[cfg_attr(not(any(unix, windows)), allow(dead_code))]
    pub(crate) fn merge_base(existing: Option<&[u8]>) -> Result<Self, VaultKitError> {
        let Some(existing) = existing else { return Ok(Self::empty()) };
        let manifest = Self::decode(existing)?;
        match manifest.version {
            Some(version) if version > Self::SCHEMA_VERSION => Err(VaultKitError::AdapterError(format!(
                "The export manifest has version {version}, newer than {}, so it is left unchanged",
                Self::SCHEMA_VERSION
            ))),
            _ => Ok(manifest),
        }
    }
}

fn entry(value: ManifestJsonValue) -> Result<VaultExportManifestEntry, VaultKitError> {
    let no_sha256 = || adapter_error("An export manifest entry has no string sha256");
    let ManifestJsonValue::Object(mut unknown) = value else { return Err(no_sha256()) };
    let Some(ManifestJsonValue::String(sha256)) = unknown.remove("sha256") else { return Err(no_sha256()) };
    let drawer_id = match unknown.remove("drawerID") {
        None | Some(ManifestJsonValue::Null) => None,
        Some(ManifestJsonValue::String(drawer_id)) => Some(drawer_id),
        Some(_) => return Err(adapter_error("An export manifest entry's drawerID is not a string")),
    };
    Ok(VaultExportManifestEntry { sha256, drawer_id, unknown })
}

fn entry_value(stamp: &VaultExportManifestEntry) -> ManifestJsonValue {
    let mut members = stamp.unknown.clone();
    members.insert("sha256".to_owned(), ManifestJsonValue::String(stamp.sha256.clone()));
    if let Some(drawer_id) = &stamp.drawer_id {
        members.insert("drawerID".to_owned(), ManifestJsonValue::String(drawer_id.clone()));
    }
    ManifestJsonValue::Object(members)
}
