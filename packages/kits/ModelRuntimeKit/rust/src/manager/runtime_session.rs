use uuid::Uuid;
use crate::RuntimeHostPolicy;

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct RuntimeSession { pub session_id:Uuid,pub package_id:String,pub host:RuntimeHostPolicy }
