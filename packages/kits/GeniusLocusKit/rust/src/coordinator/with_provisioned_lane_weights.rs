//! `EstateCoordinator::with_provisioned_lane_weights`: `request` with the estate's PROVISIONED
//! default lane weights (optimizer-owned, manifest key `lane_weights`, JSON of lane key → signed
//! float) merged into its Shape: a key explicit in the Shape wins; a provisioned key fills;
//! anything else stays 1.0 at the read sites.

use super::*;

impl EstateCoordinator {
    /// `request` with the estate's PROVISIONED default lane weights
    /// (optimizer-owned, manifest key `lane_weights`, JSON of lane key →
    /// signed float) merged into its Shape: a key explicit in the Shape wins;
    /// a provisioned key fills; anything else stays 1.0 at the read sites. A
    /// provision with no Shape materializes a neutral Shape carrying only the
    /// weights (`RecallShape::new` is all-neutral). Malformed or absent JSON
    /// leaves the request unchanged: a bad provision degrades to neutral
    /// fusion, never breaks recall.
    pub(crate) fn with_provisioned_lane_weights(
        estate: &locus_kit::estate::Estate, request: GLKRecallRequest,
    ) -> GLKRecallRequest {
        let provisioned: std::collections::HashMap<String, f32> = estate
            .meta(Self::LANE_WEIGHTS_META_KEY)
            .ok()
            .flatten()
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default();
        if provisioned.is_empty() {
            return request;
        }
        let mut request = request;
        let mut shape = request
            .recall_shape
            .take()
            .unwrap_or_else(|| crate::recall::RecallShape::new(std::collections::HashMap::new(), None));
        for (key, weight) in provisioned {
            shape.lane_weights.entry(key).or_insert(weight);
        }
        request.recall_shape = Some(shape);
        request
    }
}
