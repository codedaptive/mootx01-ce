use uuid::Uuid;
use super::ResidentBaseAsset;

pub const ADVERTISED_MAXIMUM_INPUT: usize = 2048;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResidentBaseLoadRecord {
    pub kv_max: usize,
    pub prefill_input_length: usize,
    pub bound_adapter_input_count: usize,
    pub bound_adapter: String,
    pub advertised_maximum_input: usize,
    pub assets: Vec<ResidentBaseAsset>,
    pub run_id: Uuid,
}
