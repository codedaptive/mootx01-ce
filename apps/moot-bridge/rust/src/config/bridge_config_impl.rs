use super::{BridgeConfig, ConfigError};

impl BridgeConfig {
    /// Decodes config.json from a string, then validates that `primary` names a
    /// real backend and both required verbs are present (serde enforces the
    /// latter via the non-`Option` `write`/`query` fields; a missing one yields a
    /// parse error that we map to `MissingField`).
    pub fn parse_str(s: &str) -> Result<BridgeConfig, ConfigError> {
        let config: BridgeConfig = serde_json::from_str(s).map_err(|e| {
            let msg = e.to_string();
            // Map serde's "missing field" error to MissingField, which carries the
            // field path.
            if let Some(field) = missing_field_name(&msg) {
                ConfigError::MissingField(field)
            } else {
                ConfigError::Parse(msg)
            }
        })?;
        if config.primary != config.backend_a.name && config.primary != config.backend_b.name {
            return Err(ConfigError::UnknownPrimary(config.primary));
        }
        Ok(config)
    }

    /// Loads + validates config.json from a path.
    pub fn load(path: &str) -> Result<BridgeConfig, ConfigError> {
        let data = std::fs::read_to_string(path)
            .map_err(|e| ConfigError::Parse(format!("read {path}: {e}")))?;
        BridgeConfig::parse_str(&data)
    }
}

/// Extracts the field name from a serde "missing field `x`" message, prefixing
/// `verbMap.` for the two required verbs.
fn missing_field_name(msg: &str) -> Option<String> {
    let marker = "missing field `";
    let start = msg.find(marker)? + marker.len();
    let rest = &msg[start..];
    let end = rest.find('`')?;
    let field = &rest[..end];
    if field == "write" || field == "query" {
        Some(format!("verbMap.{field}"))
    } else {
        Some(field.to_string())
    }
}
