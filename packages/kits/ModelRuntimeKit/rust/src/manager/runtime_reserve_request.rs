use crate::RuntimePriority;

#[derive(Clone,Debug)]
pub struct RuntimeReserveRequest { pub owner_id:String,pub package_id:String,pub priority:RuntimePriority,
    pub request_bytes:i64,pub deadline_millis:i64 }
