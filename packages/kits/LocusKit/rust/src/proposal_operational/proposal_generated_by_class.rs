/// What class of producer generated this proposal. Per cookbook §2.4
/// bits 18–23. Contiguous encoding; 5 used (raws 0..4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum ProposalGeneratedByClass {
    DreamingDaemon = 0,
    McpAgent = 1,
    FederationSync = 2,
    Manual = 3,
    TierAggregator = 4,
}
