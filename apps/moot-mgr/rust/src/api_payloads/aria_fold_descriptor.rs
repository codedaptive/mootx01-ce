//! `AriaFoldDescriptor`: one governor fold descriptor in a stored snapshot.

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct AriaFoldDescriptor {
    #[serde(rename = "stableKey")]
    pub stable_key: String,
    #[serde(rename = "communityKey")]
    pub community_key: String,
    pub size: i64,
    #[serde(rename = "dominantUdcCode", default)]
    pub dominant_udc_code: Option<String>,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    #[serde(rename = "representativeIds", default)]
    pub representative_ids: Vec<String>,
}
