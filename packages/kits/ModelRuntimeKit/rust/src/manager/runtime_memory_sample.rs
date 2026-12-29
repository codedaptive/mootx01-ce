#[derive(Clone,Debug)]
pub struct RuntimeMemorySample { pub resident_bytes:Option<i64>,pub worker_bytes:Option<i64>,pub sampled_at_millis:i64 }
