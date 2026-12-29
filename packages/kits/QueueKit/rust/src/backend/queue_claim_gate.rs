pub trait QueueClaimGate: Send + Sync {
    fn may_claim(&self) -> bool;
}
