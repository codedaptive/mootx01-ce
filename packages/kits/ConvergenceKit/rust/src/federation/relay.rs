use super::*;

// ----- in-process relay -----

/// Transport abstraction for federated sync. The engine moves signed
/// envelopes through a `Relay`; swapping the implementation swaps the
/// transport without touching the engine. The in-process
/// `FederationRelay` serves local peering and tests. Any other
/// transport, such as a hosted relay, implements this trait.
pub trait Relay: Send + Sync {
    /// Register a peer; returns the receiver its inbound envelopes arrive on.
    fn register(&self, identity: PeerIdentity) -> Receiver<SignedEnvelope>;
    /// Deliver a signed envelope to every registered peer except `from`.
    fn broadcast(&self, from: &PeerIdentity, envelope: SignedEnvelope);
    /// Deliver a signed envelope to a specific registered peer.
    ///
    /// Returns `Ok(())` on successful delivery, or `Err(String)` on transport
    /// failure. `push()` retains the record when this returns `Err`.
    /// The in-process `FederationRelay` never returns `Err`; a network relay
    /// may return `Err` on transport errors.
    fn send_to(
        &self,
        from: &PeerIdentity,
        to_public_key: &[u8; PUBLIC_KEY_LENGTH],
        envelope: SignedEnvelope,
    ) -> Result<(), String>;
}
