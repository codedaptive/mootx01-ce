#[derive(Clone,Debug,PartialEq,Eq)]
pub struct RuntimeStatus { pub loaded_packages:Vec<String>,pub physical_copies:usize,
    pub reserved_bytes:i64,pub observed_resident_bytes:Option<i64>,pub observed_worker_bytes:Option<i64>,
    /// Count of loaded backends without an observation: busy or locked backends skipped, or samplers returning neither byte count.
    pub unobserved_backends:usize,
    pub queued_requests:usize,pub active_requests:usize,
    pub external_estimated_bytes:i64,pub external_observed_resident_bytes:Option<i64>,
    pub external_observed_worker_bytes:Option<i64>,pub external_samples_at_millis:Option<i64> }
