/// What kind of substrate event this diary entry records. Per spec
/// § 5.6, bits 0–3. Contiguous encoding, 12 cases used, raw values
/// 12–15 reserved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum DiaryEventClass {
    Capture = 0,         // a drawer or KGFact was written
    Mutation = 1,        // an adjective bitmap field was updated
    Withdraw = 2,        // state moved to the withdrew cluster
    Expunge = 3,         // hard removal from the estate
    Propose = 4,         // a proposal was emitted
    Associate = 5,       // an association was created
    Learn = 6,           // an agent updated a belief or model
    SignalEmission = 7,  // a standing signal fired
    Maintenance = 8,     // substrate maintenance pass completed
    Migration = 9,       // data migrated in or out of estate
    Training = 10,       // training event recorded
    AuditTombstone = 11, // an audit row was tombstoned
}
