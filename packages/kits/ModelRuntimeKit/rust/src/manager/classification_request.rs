use uuid::Uuid;
use super::RuntimeLabel;

#[derive(Clone,Debug)]
pub struct ClassificationRequest { pub request_id:Uuid,pub text:String,pub labels:Vec<RuntimeLabel>,
    pub multi_label:bool,pub task_recipe:String,pub limit:usize,pub deadline_millis:i64 }
