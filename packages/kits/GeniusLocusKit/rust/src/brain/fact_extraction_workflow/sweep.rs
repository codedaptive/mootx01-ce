// `Sweep`: the background selection's sweep cursor checkpoint.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Sweep {
    pub(super) after_source_id: Option<String>,
    #[serde(default)]
    pub(super) recipe_id: Option<String>,
}
