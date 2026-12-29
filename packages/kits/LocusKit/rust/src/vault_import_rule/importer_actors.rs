// One data table: the two fixed importer actors and the deny-list built from them.

/// The JSON import's fixed actor (`vault_kit::json_import_bridge::import_defaults::ADDED_BY`).
pub const JSON_IMPORTER_ACTOR: &str = "jsonimportbridge-import";

/// The palace import's fixed actor (`vault_kit::palace_bridge::added_by::ADDED_BY`).
pub const PALACE_IMPORTER_ACTOR: &str = "palacebridge-import";

/// The actors of the importers that share the `ImportedFile` channel and are
/// not vault import.
pub const OTHER_IMPORTERS: [&str; 2] = [JSON_IMPORTER_ACTOR, PALACE_IMPORTER_ACTOR];
