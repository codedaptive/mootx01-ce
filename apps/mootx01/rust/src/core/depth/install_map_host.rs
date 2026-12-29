//! `InstallMapHost`, one host row of the embedded install-map; its impl lives in
//! `core/depth/install_map_host/`.

use serde::Deserialize;

mod methods;

/// One host row from the embedded install-map.
#[derive(Debug, Clone, Deserialize)]
pub struct InstallMapHost {
    pub id: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
    pub family: String,
    #[serde(rename = "mcpMapKey")]
    pub mcp_map_key: String,
    #[serde(rename = "mcpUserFormat")]
    pub mcp_user_format: String,
    #[serde(rename = "mcpUserPath")]
    pub mcp_user_path: String,
    pub roadmap: String,
    #[serde(rename = "skillUserPath")]
    pub skill_user_path: String,
}
