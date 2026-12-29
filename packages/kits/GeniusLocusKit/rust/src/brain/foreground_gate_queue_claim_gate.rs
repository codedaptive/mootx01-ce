use super::foreground_gate::ForegroundGate;

impl queuekit::QueueClaimGate for ForegroundGate {
    fn may_claim(&self) -> bool {
        !self.is_busy()
    }
}
