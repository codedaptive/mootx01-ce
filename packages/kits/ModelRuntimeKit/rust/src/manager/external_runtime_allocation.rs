#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ExternalRuntimeAllocation { pub id:String,pub owner_id:String,pub estimated_peak_bytes:i64,
    pub observed_resident_bytes:Option<i64>,pub observed_worker_bytes:Option<i64>,
    pub sampled_at_millis:Option<i64>,pub worker_included:bool }
