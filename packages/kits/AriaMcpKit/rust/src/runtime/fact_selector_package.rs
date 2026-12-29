use super::{fact_package, fact_section};

/// `fact_extraction.selector_package` from the parsed `config.json`: the
/// root and `fact_extraction` must be objects, and the value, when present,
/// an absolute existing directory. Shared by `fact_chain_settings` and the
/// upgrade's template re-projection.
pub fn fact_selector_package(config: Option<&serde_json::Value>) -> Result<Option<std::path::PathBuf>, &'static str> {
    fact_package(fact_section(config)?, "selector_package", "fact_extraction.selector_package must be an absolute directory")
}
