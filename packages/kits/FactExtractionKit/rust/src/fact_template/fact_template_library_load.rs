use serde::Deserialize;
use std::{collections::BTreeSet, path::Path};

use super::invalid_library::invalid_library;
use super::{integral_i64, FactTemplateLibrary, FactTemplateLibraryError};

impl FactTemplateLibrary {
    /// Loads every `*.json` definition in `directory`. Each file's
    /// `schema_version` and `template` are read first, so a library written
    /// for another schema is refused by name (`MixedSchemaVersions`,
    /// `UnsupportedSchemaVersion`) rather than as undecodable. Unreadable files
    /// and undecodable definitions (including one without `bit`) refuse the
    /// whole library with `InvalidLibrary`.
    pub fn load(directory: &Path, digest: String) -> Result<Self, FactTemplateLibraryError> {
        // `i64`, as Swift's `Int`, so a negative version is refused by name
        // (`UnsupportedSchemaVersion`) in both ports rather than as undecodable.
        #[derive(Deserialize)]
        struct Header {
            #[serde(deserialize_with = "integral_i64")]
            schema_version: i64,
            template: String,
        }
        let mut files = Vec::new();
        for entry in std::fs::read_dir(directory).map_err(|e| invalid_library(&e.to_string()))? {
            let path = entry.map_err(|e| invalid_library(&e.to_string()))?.path();
            if path.extension().and_then(|x| x.to_str()) == Some("json") {
                files.push(std::fs::read(path).map_err(|e| invalid_library(&e.to_string()))?);
            }
        }
        let headers = files
            .iter()
            .map(|bytes| serde_json::from_slice::<Header>(bytes).map_err(|e| invalid_library(&e.to_string())))
            .collect::<Result<Vec<_>, _>>()?;
        if let Some(refusal) = Self::version_refusal(headers.iter().map(|h| (h.template.as_str(), h.schema_version))) {
            return Err(refusal);
        }
        let defs = files
            .iter()
            .map(|bytes| serde_json::from_slice(bytes).map_err(|e| invalid_library(&e.to_string())))
            .collect::<Result<Vec<_>, _>>()?;
        Self::new(defs, digest)
    }
    /// Why definitions carrying these `(template, schema_version)` pairs are
    /// not one library of `SCHEMA_VERSION`, `None` when they are: more than one
    /// version is `MixedSchemaVersions`; otherwise a version other than
    /// `SCHEMA_VERSION` is `UnsupportedSchemaVersion` naming the first template
    /// by name. Swift: `FactTemplateLibrary.versionRefusal`.
    pub(super) fn version_refusal<'a>(versions: impl Iterator<Item = (&'a str, i64)> + Clone) -> Option<FactTemplateLibraryError> {
        let distinct: BTreeSet<i64> = versions.clone().map(|(_, v)| v).collect();
        if distinct.len() > 1 {
            return Some(FactTemplateLibraryError::MixedSchemaVersions { versions: distinct.into_iter().collect() });
        }
        let version = *distinct.iter().next()?;
        if version == Self::SCHEMA_VERSION {
            return None;
        }
        let template = versions.map(|(t, _)| t).min()?.to_owned();
        Some(FactTemplateLibraryError::UnsupportedSchemaVersion { template, version })
    }
}
