//! A selector package's `templates/`, checked against its manifest's identity.
use super::TEMPLATE_IDENTITY_FORMAT;
use crate::arctic_selector::{template_directory_digest, template_file_digests};
use fact_extraction_kit::FactTemplateLibrary;
use std::{collections::BTreeMap, path::Path};

/// Checks `directory/templates/` against a manifest's identity and loads it:
/// the `*.json` file set must equal `files`' keys, each file's SHA-256 must
/// match, and the SHA-256 of the sorted `name\tsha\n` lines must equal
/// `digest`. Swift: `SelectorTemplatePackage.verifiedLibrary`.
pub(crate) fn verified_library(
    directory: &Path,
    files: &BTreeMap<String, String>,
    digest: &str,
    identity_format: &str,
) -> Result<FactTemplateLibrary, String> {
    if identity_format != TEMPLATE_IDENTITY_FORMAT || files.is_empty() {
        return Err("unsupported selector template identity".into());
    }
    let templates = directory.join("templates");
    if &template_file_digests(&templates)? != files {
        return Err("selector template files differ".into());
    }
    if template_directory_digest(&templates)? != digest {
        return Err("selector template identity differs".into());
    }
    FactTemplateLibrary::load(&templates, digest.into()).map_err(|e| format!("invalid selector templates: {e}"))
}
