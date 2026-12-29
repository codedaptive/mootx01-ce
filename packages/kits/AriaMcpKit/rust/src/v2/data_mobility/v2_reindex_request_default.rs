//! `impl Default for V2ReindexRequest`: an estate-wide reindex of all lanes.

use super::V2ReindexRequest;

impl Default for V2ReindexRequest { fn default() -> Self { Self { estate_id: None, scope: "estate".into(), wing_id: None, lanes: "all".into() } } }
