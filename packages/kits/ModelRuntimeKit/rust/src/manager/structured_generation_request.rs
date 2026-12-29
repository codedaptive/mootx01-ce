use uuid::Uuid;

#[derive(Clone,Debug)]
pub struct StructuredGenerationRequest { pub request_id:Uuid,pub rendered_input:Vec<u8>,
    pub maximum_output_tokens:usize,pub deadline_millis:i64 }
