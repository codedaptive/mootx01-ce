//! The architecture a selector package's manifest declares.
use std::path::Path;

/// The `architecture` a package's `selector_manifest.json` declares
/// (`kgf-finders-v2` or `arctic-cls-multihead-v1`). The activation reads it
/// first to choose the selector; the chosen selector then validates the whole
/// manifest. Refusals, with the texts both ports give: "selector manifest is
/// unreadable"; "selector manifest is not JSON" (not well formed for both
/// parsers, `json_is_well_formed`, a strict parse included); "selector
/// manifest repeats a key" (a repeated `architecture` would send the ports to
/// different selectors); "selector manifest names no architecture". Swift:
/// `SelectorTemplatePackage.architecture(directory:)`.
pub fn selector_package_architecture(directory: &Path) -> Result<String, String> {
    let bytes = std::fs::read(directory.join("selector_manifest.json"))
        .map_err(|_| "selector manifest is unreadable".to_string())?;
    // Every selector path (activation, the installed library, the Arctic loaders) and status start here, so
    // text both ports do not read alike, or that repeats a key, stops here with one text in both.
    if !fact_extraction_kit::json_is_well_formed(&bytes) {
        return Err("selector manifest is not JSON".to_string());
    }
    if fact_extraction_kit::json_has_duplicate_keys(&bytes) {
        return Err("selector manifest repeats a key".to_string());
    }
    let value: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|_| "selector manifest is not JSON".to_string())?;
    value
        .get("architecture")
        .and_then(|v| v.as_str())
        .map(str::to_owned)
        .ok_or_else(|| "selector manifest names no architecture".to_string())
}
