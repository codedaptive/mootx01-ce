//! `drawers_from_vector`: the `DrawerInput`s of a review vector's `drawers` array.

use super::DrawerInput;

/// Load and parse a DrawerInput slice from the vector JSON `drawers` array.
///
/// Panics if the JSON structure is invalid — test-only helper.
pub fn drawers_from_vector(vector: &serde_json::Value) -> Vec<DrawerInput> {
    let arr = vector["drawers"].as_array().expect("drawers must be array");
    arr.iter()
        .map(|d| DrawerInput {
            id: d["id"].as_str().expect("drawer.id").to_string(),
            subject: d.get("subject").and_then(|v| v.as_str()).map(String::from),
            content: d["content"].as_str().expect("drawer.content").to_string(),
            filed_at: d["filedAt"].as_str().expect("drawer.filedAt").to_string(),
            tombstoned_at: d.get("tombstonedAt").and_then(|v| v.as_str()).map(String::from),
            // addedBy is optional in the vector format. Vectors without it have no
            // system-origin drawers, so None is the correct default.
            added_by: d.get("addedBy").and_then(|v| v.as_str()).map(String::from),
        })
        .collect()
}
