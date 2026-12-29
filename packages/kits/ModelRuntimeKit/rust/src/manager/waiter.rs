use uuid::Uuid;
use crate::RuntimePriority;

pub(super) struct Waiter { pub(super) package_id:String, pub(super) request_id:Uuid, pub(super) priority:RuntimePriority, pub(super) granted:bool }
