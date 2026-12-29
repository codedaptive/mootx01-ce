//! The recording relay, the test authorizer and the two-peer sender.

use super::fixtures::{envelope_verifies, identity, make_storage, manifest, new_engine, LWW};
use super::probe::Barrier;
use super::*;

// ----- relay and authorizer ----------------------------------------------------

/// Records every handoff, including failed attempts, and optionally refuses peers
/// before delivery so receipts can be compared with exactly which peers accepted.
pub(super) struct RecordingRelay {
    inner: FederationRelay,
    sent: Mutex<Vec<([u8; 32], SignedEnvelope)>>,
    pub(super) failures: Mutex<HashSet<[u8; 32]>>,
}

impl RecordingRelay {
    pub(super) fn new() -> Arc<RecordingRelay> {
        Arc::new(RecordingRelay { inner: FederationRelay::new(), sent: Mutex::new(Vec::new()), failures: Mutex::new(HashSet::new()) })
    }

    pub(super) fn sent_count(&self) -> usize {
        self.sent.lock().expect("relay log").len()
    }
}

impl Relay for RecordingRelay {
    fn register(&self, identity: PeerIdentity) -> Receiver<SignedEnvelope> {
        self.inner.register(identity)
    }
    fn broadcast(&self, from: &PeerIdentity, envelope: SignedEnvelope) {
        self.inner.broadcast(from, envelope)
    }
    fn send_to(
        &self,
        from: &PeerIdentity,
        to_public_key: &[u8; 32],
        envelope: SignedEnvelope,
    ) -> Result<(), String> {
        self.sent.lock().expect("relay log").push((*to_public_key, envelope.clone()));
        if self.failures.lock().expect("relay failures").contains(to_public_key) {
            return Err("peer handoff refused by the test relay".to_string());
        }
        self.inner.send_to(from, to_public_key, envelope)
    }
}

/// A sender paired with two peers in handoff order, with each engine enabled.
pub(super) fn two_peer_sender(
    storage: Arc<dyn Storage>,
    relay: &Arc<RecordingRelay>,
) -> (FederationSyncEngine, FederationSyncEngine, FederationSyncEngine) {
    let mut first = new_engine(&identity(), relay);
    first.enable(manifest(&["items"], LWW, None), make_storage()).expect("enable the first peer");
    let mut second = new_engine(&identity(), relay);
    second.enable(manifest(&["items"], LWW, None), make_storage()).expect("enable the second peer");
    let mut sender = new_engine(&identity(), relay);
    sender.enable(manifest(&["items"], LWW, None), storage).expect("enable the sender");
    sender.pair(&first, HyperplaneFamilySpec::new(0x5259_0021)).expect("pair the first peer");
    sender.pair(&second, HyperplaneFamilySpec::new(0x5259_0021)).expect("pair the second peer");
    (sender, first, second)
}

/// The record batch of every envelope handed to `to`, in attempt order. Each envelope must verify.
pub(super) fn sent_batches(relay: &RecordingRelay, to: &[u8; 32]) -> Vec<Vec<SyncRecord>> {
    let sent = relay.sent.lock().expect("relay log");
    let batches: Vec<Vec<SyncRecord>> = sent
        .iter()
        .filter(|(recipient, _)| recipient == to)
        .map(|(_, envelope)| {
            assert!(envelope_verifies(envelope), "an envelope sent to a peer does not verify over its own signing bytes");
            serde_json::from_slice::<Vec<SyncRecord>>(&envelope.payload).expect("the payload is a SyncRecord batch")
        })
        .collect();
    batches
}

/// The row keys of each batch attempted for `to`, including failures, in attempt order.
pub(super) fn sent_row_keys(relay: &RecordingRelay, to: &[u8; 32]) -> Vec<Vec<Uuid>> {
    let batches = sent_batches(relay, to);
    let keys: Vec<Vec<Uuid>> = batches
        .iter()
        .map(|batch| batch.iter().map(|record| record.row_key).collect::<Vec<Uuid>>())
        .collect();
    keys
}

/// Permits every outbound row and counts each call. With `hold_first`, the first call waits
/// at the barrier until the test opens it.
struct TestAuthorizer {
    barrier: Arc<Barrier>,
    hold_first: bool,
}

impl OutboundSyncAuthorizing for TestAuthorizer {
    fn permits_outbound(&self, _table: &str, _values: &BTreeMap<String, TypedValue>) -> SyncResult<bool> {
        if self.barrier.arrive() == 1 && self.hold_first {
            self.barrier.hold();
        }
        Ok(true)
    }
}

pub(super) fn authorizer(barrier: &Arc<Barrier>, hold_first: bool) -> Arc<dyn OutboundSyncAuthorizing> {
    Arc::new(TestAuthorizer { barrier: barrier.clone(), hold_first })
}
