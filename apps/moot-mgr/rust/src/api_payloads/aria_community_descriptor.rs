//! `AriaCommunityDescriptor`: one governor community descriptor in a stored snapshot.

use serde::Deserialize;

/// One governor-written community descriptor inside a stored topology
/// snapshot. It carries `id`, `size`, `dominantUdcCode`, and optional layout and
/// fold fields. Every field except `id` decodes tolerantly: an absent key takes its
/// default (`None`, or 0 for `size`), so a snapshot from an older daemon still decodes.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct AriaCommunityDescriptor {
    pub id: i64,
    #[serde(default)]
    pub size: i64,
    #[serde(rename = "dominantUdcCode", default)]
    pub dominant_udc_code: Option<String>,
    #[serde(rename = "stableKey", default)]
    pub stable_key: Option<String>,
    #[serde(default)]
    pub x: Option<f64>,
    #[serde(default)]
    pub y: Option<f64>,
    #[serde(default)]
    pub z: Option<f64>,
    #[serde(rename = "foldCount", default)]
    pub fold_count: Option<i64>,
    #[serde(rename = "representativeIds", default)]
    pub representative_ids: Option<Vec<String>>,
    #[serde(rename = "classificationPurity", default)]
    pub classification_purity: Option<f64>,
}
