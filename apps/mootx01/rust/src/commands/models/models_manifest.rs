//! commands/models/models_manifest.rs — the models manifest, `models.json`, and its rules.

use super::ManifestEntry;

/// The models manifest, `models.json`: `schema_version` 1 and a `packages`
/// list. Each entry:
///   - `id`: the package id, a single path component (`is_model_package_id`);
///   - `kind`: `finder` | `extractor` | `judge` | `base` | `adapter`;
///     `shape` (`fact` | `factoid`) only on a finder, and optional there,
///     because one `kgf-finders-v2`
///     package holds both finders;
///   - `runtime`: `coreai` | `candle` | `onnx`;
///   - `url`: an `https` or `file` URL of the release tarball, `sha256` its digest;
///   - `weights_id`: `<name>@<sha256>`;
///   - `files`: every file of the package, `{path, sha256, bytes}`;
///   - `default`: whether `--defaults` and `mootx01 upgrade` install it (absent: false).
/// A base or adapter takes only `coreai` or `onnx`.
/// One tarball listed under both runtimes has two entries with distinct ids
/// and the same `url`, `sha256` and `files`.
/// Integers are JSON integer literals; unknown keys are ignored; a repeated key
/// keeps its first value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelsManifest {
    pub packages: Vec<ManifestEntry>,
}
