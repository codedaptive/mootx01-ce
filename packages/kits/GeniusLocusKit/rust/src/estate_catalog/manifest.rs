// EstateCatalog per-estate manifest: read, file gate and write.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::PathBuf;

use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateManifest;
use super::EstateRecord;
use super::resolve::resolve;
use super::write_atomically::write_atomically;

impl EstateCatalog {
    // MARK: Per-estate manifest

    /// Read `estate.json` from the record's directory. Refuses a file whose
    /// name does not match the record: a directory renamed by hand is not
    /// silently adopted under a new name.
    pub fn read_manifest(record: &EstateRecord) -> Result<EstateManifest, EstateCatalogError> {
        let path = record.manifest_path();
        let unreadable = |detail: String| EstateCatalogError::UnreadableEstateManifest { path: path.clone(), detail };
        let text = fs::read_to_string(&path).map_err(|e| unreadable(e.to_string()))?;
        // Strict shape: every top-level key must be one this version knows. A
        // path, a redirect or any unknown field could hide a rogue database
        // under a manifest that looks right.
        let object: BTreeMap<String, serde_json::Value> =
            serde_json::from_str(&text).map_err(|_| unreadable("not a JSON object".to_string()))?;
        let unknown: Vec<&str> = object
            .keys()
            .map(String::as_str)
            .filter(|k| !EstateManifest::ALLOWED_KEYS.contains(k))
            .collect();
        if !unknown.is_empty() {
            return Err(unreadable(format!(
                "unknown keys {unknown:?}; a manifest may not carry paths or redirects"
            )));
        }
        let manifest: EstateManifest = serde_json::from_str(&text).map_err(|e| unreadable(e.to_string()))?;
        if manifest.file_version != EstateManifest::CURRENT_FILE_VERSION {
            return Err(unreadable(format!("unsupported estate.json version {}", manifest.file_version)));
        }
        if manifest.name != record.name {
            return Err(unreadable(format!(
                "names estate '{}' but the directory is '{}'", manifest.name, record.name
            )));
        }
        Self::verify_files_stay_inside(record)?;
        Ok(manifest)
    }

    /// The estate directory itself must not be a symbolic link, and every estate
    /// file that exists must be a regular file inside the estate directory. A
    /// link at the directory would hand its target's files over as the estate's;
    /// a symbolic link among the files would let a manifest that looks right
    /// front for a database somewhere else. Both are refused. A directory that
    /// does not exist yet is not refused.
    pub fn verify_files_stay_inside(record: &EstateRecord) -> Result<(), EstateCatalogError> {
        // The lstat runs on the directory with any trailing separator dropped,
        // because `symlink_metadata` on `link/` follows the link. The `resolve`
        // below follows links too, so without this check a hand-made link at the
        // estate directory would pass as the estate it points at. The details
        // below name this same lexical path, so a trailing separator never shows.
        let lexical: PathBuf = record.directory.components().collect();
        if fs::symlink_metadata(&lexical).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
            return Err(EstateCatalogError::UnreadableEstateManifest {
                path: record.manifest_path(),
                detail: format!(
                    "'{}' is a symbolic link, not an estate directory",
                    lexical.display()
                ),
            });
        }
        let directory = resolve(&record.directory);
        for file in record.owned_file_paths() {
            let Ok(metadata) = fs::symlink_metadata(&file) else { continue };
            let file_name = file.file_name().unwrap_or_default().to_string_lossy().into_owned();
            if metadata.file_type().is_symlink() {
                return Err(EstateCatalogError::UnreadableEstateManifest {
                    path: record.manifest_path(),
                    detail: format!(
                        "{file_name} is a symbolic link; estate files must be regular files in {}",
                        lexical.display()
                    ),
                });
            }
            if !resolve(&file).starts_with(&directory) {
                return Err(EstateCatalogError::UnreadableEstateManifest {
                    path: record.manifest_path(),
                    detail: format!("{file_name} resolves outside the estate directory"),
                });
            }
        }
        Ok(())
    }

    /// Write `estate.json` into the record's directory, atomically, creating
    /// the directory if needed. The one file the catalog writes inside an
    /// estate; it is the manifest, not estate content.
    pub fn write_manifest(manifest: &EstateManifest, record: &EstateRecord) -> Result<(), EstateCatalogError> {
        let path = record.manifest_path();
        if manifest.name != record.name {
            return Err(EstateCatalogError::UnreadableEstateManifest {
                path,
                detail: format!("configuration names '{}' but the record is '{}'", manifest.name, record.name),
            });
        }
        let write = || -> io::Result<()> {
            let text = serde_json::to_string_pretty(manifest).map_err(io::Error::other)?;
            fs::create_dir_all(&record.directory)?;
            write_atomically(&path, text.as_bytes())
        };
        write().map_err(|e| EstateCatalogError::UnwritableCatalog { path: record.manifest_path(), detail: e.to_string() })
    }
}
