/// An inbound accepted fact filed contested on arrival: the row's id, its
/// source, and the bitmap the peer sent. The seam appends its demotion event in
/// the write's transaction ([`append_arrival_demotion`](super::append_arrival_demotion)).
#[derive(Debug, Clone)]
pub struct ArrivalDemotion {
    pub fact_id: String,
    pub source_id: String,
    pub sent: i64,
}
