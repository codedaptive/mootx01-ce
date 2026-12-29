//! `standalone_selector`: the standalone Arctic selector over a package directory.
use super::{refused, selector_descriptor, ManagedSelector, StandaloneSelector};
use fact_extraction_kit::FactTemplateLibrary;
use fact_extraction_kit_providers::OnnxArcticSelector;
use model_runtime_kit::{RuntimeFailure, RuntimeLabel};
use std::path::Path;

/// The standalone Arctic selector over the package at `directory`, scored in
/// the shared manager under `owner_id`, with its template library and the
/// library digest. The manifest's heads must name exactly the library's
/// templates and variants. The descriptor is `selector_descriptor`'s.
pub(super) fn standalone_selector(directory: &Path, owner_id: &str) -> Result<StandaloneSelector, RuntimeFailure> {
    let manifest: serde_json::Value = serde_json::from_slice(
        &std::fs::read(directory.join("selector_manifest.json"))
            .map_err(|_| RuntimeFailure::AssetMismatch)?,
    )
    .map_err(|_| RuntimeFailure::UnsupportedPackage)?;
    if manifest.get("diagnostic_only").and_then(|v| v.as_bool()) == Some(true) {
        return Err(RuntimeFailure::UnsupportedPackage);
    }
    let digest = manifest
        .get("template_sha256")
        .and_then(|v| v.as_str())
        .ok_or(RuntimeFailure::AssetMismatch)?;
    let policy = OnnxArcticSelector::load(directory, digest)?;
    policy.unload();
    let library = FactTemplateLibrary::load(&directory.join("templates"), digest.into())
        .map_err(|error| refused("selector package's template library", &error.to_string()))?;
    let descriptor = selector_descriptor(directory, digest)?;
    let heads = manifest
        .get("heads")
        .and_then(|v| v.as_object())
        .ok_or(RuntimeFailure::UnsupportedPackage)?;
    let category_labels = heads
        .get("categories")
        .and_then(|v| v.get("labels"))
        .and_then(|v| v.as_array())
        .ok_or(RuntimeFailure::UnsupportedPackage)?
        .iter()
        .map(|v| v.as_str().map(str::to_owned))
        .collect::<Option<std::collections::BTreeSet<_>>>()
        .ok_or(RuntimeFailure::UnsupportedPackage)?;
    if category_labels != library.templates.keys().cloned().collect() {
        return Err(RuntimeFailure::UnsupportedPackage);
    }
    for (name, template) in &library.templates {
        if template.variants.is_empty() {
            continue;
        }
        let labels = heads
            .get(&format!("variant__{name}"))
            .and_then(|v| v.get("labels"))
            .and_then(|v| v.as_array())
            .ok_or(RuntimeFailure::UnsupportedPackage)?
            .iter()
            .map(|v| v.as_str().map(str::to_owned))
            .collect::<Option<std::collections::BTreeSet<_>>>()
            .ok_or(RuntimeFailure::UnsupportedPackage)?;
        if labels != template.variants.keys().cloned().collect() {
            return Err(RuntimeFailure::UnsupportedPackage);
        }
    }
    let mut labels = Vec::new();
    for (head, definition) in heads {
        if head != "categories" && !head.starts_with("variant__") {
            continue;
        }
        for label in definition
            .get("labels")
            .and_then(|v| v.as_array())
            .ok_or(RuntimeFailure::UnsupportedPackage)?
        {
            let label = label.as_str().ok_or(RuntimeFailure::UnsupportedPackage)?;
            labels.push(RuntimeLabel {
                id: serde_json::to_string(&(head, label))
                    .map_err(|_| RuntimeFailure::UnsupportedPackage)?,
                text: label.into(),
            });
        }
    }
    Ok(StandaloneSelector {
        selector: ManagedSelector { policy: Box::new(policy), descriptor, owner_id: owner_id.into(), labels },
        library,
        digest: digest.into(),
    })
}
