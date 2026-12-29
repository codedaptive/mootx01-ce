use super::*;

impl FederationSyncEngine {
    pub fn new(identity: Arc<LocalIdentity>, relay: Arc<dyn Relay>) -> Self {
        let peer_identity = PeerIdentity::new(identity.public_key_bytes());
        FederationSyncEngine {
            identity,
            relay,
            peer_identity,
            state: EngineState {
                enabled: false,
                manifest: None,
                storage: None,
                last_push_secs: None,
                last_pull_secs: None,
                inbox: None,
                paired_peers: Vec::new(),
                // Random HLC node id in [1, 15]: the low nibble, floored at 1.
                hlc_generator: Arc::new(Mutex::new(HLCGenerator::new(
                    (rand_node_id() & 0x0F).max(1),
                ))),
                observer_workers: Vec::new(),
                observer_stop: Arc::new(AtomicBool::new(false)),
            },
            subscribers: Vec::new(),
        }
    }

    pub fn peer_identity(&self) -> &PeerIdentity {
        &self.peer_identity
    }
}

fn rand_node_id() -> i32 {
    let mut key = [0u8; 4];
    rand_core::Rng::fill_bytes(&mut UnwrapErr(SysRng), &mut key);
    i32::from_le_bytes(key).unsigned_abs() as i32
}
