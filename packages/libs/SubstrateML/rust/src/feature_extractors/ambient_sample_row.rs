// feature_extractors/ambient_sample_row.rs
//
// `AmbientSampleRow`.

use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;

#[derive(Debug, Clone)]
pub struct AmbientSampleRow {
    pub row_id: u128,
    pub capture_hlc: HLC,
    pub stream_source: u8,            // bitmap field p06
    pub fingerprint: Fingerprint256,
    pub lattice_udc: String,
    pub payload: Vec<u8>,
}
