use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoraAdapterBoundRequest {
    pub request_id: Uuid,
    pub adapter_id: String,
    pub rendered_input: Vec<u8>,
    pub maximum_output_tokens: usize,
    pub deadline_millis: i64,
}
