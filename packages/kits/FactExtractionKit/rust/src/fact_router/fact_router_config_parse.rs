use super::router_refusal::router_refusal;
use super::{
    is_router_id, json_has_duplicate_keys, json_integer, json_is_well_formed, FactRouterConfig, FactRouterCurves,
    FactRouterGroup, FactRouterThresholdMode, FactSettingSource,
};
use crate::FactExtractionError;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

impl FactRouterConfig {
    /// Parses and validates the config, with the estate's threshold-mode
    /// setting (`fact_extraction.threshold_mode`) when it has one. The
    /// effective mode is `setting` when given, else the config's
    /// `threshold_mode`, else `Bins`; the curves mode needs every group's
    /// `curves` and is never replaced by bins.
    ///
    /// Text not well formed for both ports (`json_is_well_formed`) or a
    /// malformed config (a `curves` object present but malformed, or a
    /// template listed in two groups, included) is
    /// `InvalidRequest("invalid finder router")`; the curves mode over a
    /// group with no `curves` is
    /// `InvalidRequest("finder router curves mode needs groups.<group>.curves")`,
    /// naming the first such group in name order, as Swift.
    pub fn parse(bytes: &[u8], setting: Option<FactRouterThresholdMode>) -> Result<Self, FactExtractionError> {
        // Text both ports' parsers read alike, before the decoder (`json_is_well_formed`).
        if !json_is_well_formed(bytes) {
            return Err(router_refusal());
        }
        let root: Value = serde_json::from_slice(bytes).map_err(|_| router_refusal())?;
        if json_has_duplicate_keys(bytes) {
            return Err(router_refusal());
        }
        let root = root.as_object().ok_or_else(router_refusal)?;
        if json_integer(root.get("schema_version")) != Some(1) {
            return Err(router_refusal());
        }
        let ceiling = json_integer(root.get("ceiling")).filter(|c| *c >= 1).ok_or_else(router_refusal)? as usize;
        let package_mode = match root.get("threshold_mode") {
            None => FactRouterThresholdMode::Bins,
            Some(v) => v.as_str().and_then(FactRouterThresholdMode::parse).ok_or_else(router_refusal)?,
        };
        let mode = setting.unwrap_or(package_mode);
        let mode_source = match (setting, root.contains_key("threshold_mode")) {
            (Some(_), _) => FactSettingSource::Setting,
            (None, true) => FactSettingSource::Package,
            (None, false) => FactSettingSource::Default,
        };
        let raw_groups = root.get("groups").and_then(Value::as_object).filter(|g| !g.is_empty()).ok_or_else(router_refusal)?;
        let mut groups = BTreeMap::new();
        let mut models = BTreeMap::new();
        for (name, raw) in raw_groups {
            if !is_router_id(name) {
                return Err(router_refusal());
            }
            let g = raw.as_object().ok_or_else(router_refusal)?;
            let strings = |v: Option<&Value>| -> Option<Vec<String>> {
                v?.as_array()?.iter().map(|s| s.as_str().map(String::from)).collect()
            };
            let string_map = |v: Option<&Value>| -> Option<BTreeMap<String, String>> {
                v?.as_object()?.iter().map(|(k, s)| s.as_str().map(|s| (k.clone(), s.to_string()))).collect()
            };
            let templates = strings(g.get("templates")).ok_or_else(router_refusal)?;
            let trusted = string_map(g.get("trusted")).ok_or_else(router_refusal)?;
            let mut variants = Vec::new();
            for variant in g.get("variants").and_then(Value::as_array).ok_or_else(router_refusal)? {
                let id = variant.get("id").and_then(Value::as_str).ok_or_else(router_refusal)?;
                let model = variant.get("model").and_then(Value::as_str).ok_or_else(router_refusal)?;
                if !(model == "gliclass" || model == "arctic") || models.contains_key(id) {
                    return Err(router_refusal());
                }
                variants.push(id.to_string());
                models.insert(id.to_string(), model.to_string());
            }
            let mut cut_bytes = BTreeMap::new();
            for (variant, by_t) in g.get("cut").and_then(Value::as_object).ok_or_else(router_refusal)? {
                let mut cuts = BTreeMap::new();
                for (template, cut) in by_t.as_object().ok_or_else(router_refusal)? {
                    let byte = json_integer(cut.get("byte")).filter(|b| (0..=255).contains(b)).ok_or_else(router_refusal)?;
                    cuts.insert(template.clone(), byte as u8);
                }
                cut_bytes.insert(variant.clone(), cuts);
            }
            let curves = match g.get("curves") {
                None => None,
                Some(raw) => {
                    let curves = raw.as_object().ok_or_else(router_refusal)?;
                    let k = json_integer(curves.get("K")).filter(|k| (0..=65535).contains(k)).ok_or_else(router_refusal)?;
                    let k_floor =
                        json_integer(curves.get("KF")).filter(|k| (0..=65535).contains(k)).ok_or_else(router_refusal)?;
                    let mut curve_tables = BTreeMap::new();
                    for (variant, by_t) in curves.get("L_table").and_then(Value::as_object).ok_or_else(router_refusal)? {
                        let mut tables = BTreeMap::new();
                        for (template, table) in by_t.as_object().ok_or_else(router_refusal)? {
                            let values: Option<Vec<u16>> = table
                                .as_array()
                                .ok_or_else(router_refusal)?
                                .iter()
                                .map(|v| json_integer(Some(v)).filter(|v| (0..=65535).contains(v)).map(|v| v as u16))
                                .collect();
                            tables.insert(template.clone(), values.ok_or_else(router_refusal)?);
                        }
                        curve_tables.insert(variant.clone(), tables);
                    }
                    Some(FactRouterCurves { tables: curve_tables, k: k as u32, k_floor: k_floor as u32 })
                }
            };
            groups.insert(name.clone(), FactRouterGroup::new(templates, variants, trusted, cut_bytes, curves)?);
        }
        // A template belongs to one group: its level rule, its trusted variant and its fact kind are then
        // one each. Checked after every group validated, so a malformed group is refused as such first.
        let mut listed = BTreeSet::new();
        if !groups.values().flat_map(|g: &FactRouterGroup| g.templates.iter()).all(|t| listed.insert(t)) {
            return Err(router_refusal());
        }
        // Checked after every group validated, so a malformed config is refused as such first; the
        // BTreeMap walks groups in name order, so both ports name the same group.
        if mode == FactRouterThresholdMode::Curves {
            if let Some((bare, _)) = groups.iter().find(|(_, group)| group.curves.is_none()) {
                return Err(FactExtractionError::InvalidRequest(format!(
                    "finder router curves mode needs groups.{bare}.curves"
                )));
            }
        }
        Ok(Self { mode, mode_source, package_mode, ceiling, groups, variant_models: models })
    }
}
