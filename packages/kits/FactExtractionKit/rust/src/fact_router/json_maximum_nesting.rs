/// The deepest container nesting a file both ports read may use
/// (`json_is_well_formed`): serde_json refuses nesting past 128 and
/// Foundation reads deeper, so the ports would disagree there; these files
/// nest a few levels. Swift: `FactJSONKeys.maximumNesting`.
pub const JSON_MAXIMUM_NESTING: usize = 64;
