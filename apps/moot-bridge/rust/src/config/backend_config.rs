use super::VerbMap;
use serde::Deserialize;

/// One MCP backend the bridge talks to. `command` is the full stdio launch
/// command (an env-var prefix is honored, e.g. `LOG=/tmp/x.log some-mcp`; a
/// mootx01 backend selects its estate with `mootx01 serve --db <dir>/<name>`).
/// Treated at CLI-argument trust level.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct BackendConfig {
    pub name: String,
    pub command: String,
    #[serde(rename = "verbMap")]
    pub verb_map: VerbMap,
}
