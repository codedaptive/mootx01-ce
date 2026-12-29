// lattice_distance/lattice_distance_impl.rs
//
// Inherent impl of `LatticeDistance`.

use super::{LatticeAnchorStr, LatticeDistance, UDCTreeDistance, WikidataAdjacencyProvider, WikidataGraphDistance};

impl LatticeDistance {
    pub const DEFAULT_ALPHA_UDC: f64 = 0.5;
    pub const DEFAULT_ALPHA_QID: f64 = 0.5;

    pub fn distance(
        a: &LatticeAnchorStr,
        b: &LatticeAnchorStr,
        provider: &dyn WikidataAdjacencyProvider,
        alpha_udc: f64,
        alpha_qid: f64,
    ) -> f64 {
        let udc_d = UDCTreeDistance::distance(&a.udc, &b.udc);
        let qid_d = WikidataGraphDistance::distance(
            a.qid, b.qid, provider, WikidataGraphDistance::MAX_DEPTH);
        alpha_udc * udc_d + alpha_qid * qid_d
    }
}
