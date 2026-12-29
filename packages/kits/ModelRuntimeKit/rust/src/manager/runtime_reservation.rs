use uuid::Uuid;
use crate::RuntimePriority;

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct RuntimeReservation { pub lease_id:Uuid,pub owner_id:String,pub package_id:String,
    pub priority:RuntimePriority,pub reserved_bytes:i64,pub deadline_millis:i64 }
