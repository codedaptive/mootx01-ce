use super::TunnelReviewLedger;

impl PartialEq for TunnelReviewLedger {
    fn eq(&self, other: &Self) -> bool {
        // Canonical bytes are the identity.
        self.serialized() == other.serialized()
    }
}
