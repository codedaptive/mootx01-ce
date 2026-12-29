use super::*;

pub struct FederationSyncEngine {
    pub(super) identity: Arc<LocalIdentity>,
    // Pluggable transport behind the `Relay` trait.
    pub(super) relay: Arc<dyn Relay>,
    pub(super) peer_identity: PeerIdentity,
    // The engine owns its state directly; mutating verbs take `&mut self`.
    // (The relay is `Arc`-shared across peers, so it keeps its own lock.)
    pub(super) state: EngineState,
    /// Subscribers receive SyncEvent on every push and pull.
    pub(super) subscribers: Vec<Sender<SyncEvent>>,
}
