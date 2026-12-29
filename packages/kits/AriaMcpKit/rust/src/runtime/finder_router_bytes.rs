/// The finder package's `router_config.json` bytes, pinned by its manifest's
/// `router_config_sha256`, and the manifest's `level_map_sha256` pin when it
/// has one (status calls it after the architecture read names a finder
/// package), in `FactFinderPackage::load`'s order with its texts: a manifest
/// that does not read, is not well formed (`json_is_well_formed`), does not
/// parse, repeats a key, names no `router_config_sha256` or a
/// `level_map_sha256` that is neither a string nor null (null is no pin, as
/// the package load reads it) is "invalid finder package manifest"; a router
/// config that does not read or match is "invalid finder router".
#[cfg(feature = "arctic-selector")]
pub(super) fn finder_router_bytes(selector: &std::path::Path) -> Result<(Vec<u8>, Option<String>), String> {
    use sha2::Digest;
    let manifest_refusal = || "invalid finder package manifest".to_string();
    let router_refusal = || "invalid finder router".to_string();
    let manifest_bytes = std::fs::read(selector.join("selector_manifest.json")).map_err(|_| manifest_refusal())?;
    if !fact_extraction_kit::json_is_well_formed(&manifest_bytes) {
        return Err(manifest_refusal());
    }
    let manifest: serde_json::Value = serde_json::from_slice(&manifest_bytes).map_err(|_| manifest_refusal())?;
    if fact_extraction_kit::json_has_duplicate_keys(&manifest_bytes) {
        return Err(manifest_refusal());
    }
    let pinned = manifest.get("router_config_sha256").and_then(serde_json::Value::as_str).ok_or_else(manifest_refusal)?;
    // As the package load decodes it (`Option<String>`): absent or null is no pin.
    let level_map_pin = match manifest.get("level_map_sha256") {
        None | Some(serde_json::Value::Null) => None,
        Some(pin) => Some(pin.as_str().ok_or_else(manifest_refusal)?.to_string()),
    };
    let bytes = std::fs::read(selector.join("router_config.json")).map_err(|_| router_refusal())?;
    if format!("{:x}", sha2::Sha256::digest(&bytes)) != pinned {
        return Err(router_refusal());
    }
    Ok((bytes, level_map_pin))
}
