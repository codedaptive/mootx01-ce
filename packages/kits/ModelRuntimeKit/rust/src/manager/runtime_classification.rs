use uuid::Uuid;
use super::RuntimeScore;

#[derive(Clone,Debug,PartialEq)]
pub struct RuntimeClassification { pub request_id:Uuid,pub scores:Vec<RuntimeScore>,
    pub covered_labels:usize,pub truncated:bool }
