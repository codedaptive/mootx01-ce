// Two devices joined by a real Federation transport, and reads of what it delivered.
use super::*;

// ── Real Federation transport: repeated erasure and concurrent first erasures ─

/// A device with a Federation engine on its inbound seam, paired later with the other peer.
/// The engine is declared before the device, so it stops its observers before the storage goes.
pub(crate) struct Peer {
    pub(crate) engine: FederationSyncEngine,
    pub(crate) device: Device,
}

pub(crate) fn peer(tag: &str, relay: &Arc<dyn Relay>) -> Peer {
    let device = Device::open(tag);
    let mut engine = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), Arc::clone(relay));
    CorpusKitSync::enable(&mut engine, corpus_kit::CorpusSyncEngineKind::Federation,
        CorpusKitSync::manifest(ZONE), Arc::clone(&device.storage)).expect("enable the federation engine");
    Peer { engine, device }
}

/// Pair two peers both ways over the relay.
pub(crate) fn pair(a: &mut Peer, b: &mut Peer) {
    a.engine.pair(&b.engine, HyperplaneFamilySpec::new(7)).expect("A pairs with B");
    b.engine.pair(&a.engine, HyperplaneFamilySpec::new(7)).expect("B pairs with A");
}

/// Queued `_fed_outbox` rows of `table`.
pub(crate) fn queued(device: &Device, table: &str) -> usize {
    let predicate = StoragePredicate::Eq(Column::new("_fed_outbox", "table_name"), TypedValue::Text(table.to_string()));
    device.storage.row_store().count("_fed_outbox", Some(&predicate)).expect("count the outbox")
}

/// Wait until `table` has more queued rows than `before`. The engine's observer appends on its
/// own thread; the wait subscribes to the outbox inserts before it reads the count, so an append
/// that commits after the read still wakes it. It gives up after 5 seconds, so a missing append
/// fails at the caller's assertion.
pub(crate) fn wait_for_more(device: &Device, table: &str, before: usize) -> bool {
    let appends = outbox_appends(&device.storage);
    let deadline = Instant::now() + Duration::from_secs(5);
    while queued(device, table) <= before {
        if appends.recv_timeout(deadline.saturating_duration_since(Instant::now())).is_err() {
            return queued(device, table) > before;
        }
    }
    true
}

/// The committed inserts into `_fed_outbox` on `storage`, from the moment of the call.
pub(crate) fn outbox_appends(storage: &Arc<dyn Storage>) -> Receiver<TableChange> {
    storage
        .observer()
        .observe("_fed_outbox", BTreeSet::from([StorageEvent::Insert]))
        .expect("subscribe to the outbox inserts")
}

/// The terminal fact of the shared fixture, e6: the packed maximum stamp (physical i64::MAX,
/// logical 65535, node i32::MAX). The shared fixture carries its UUID; the Rust key rule is
/// the S-250 stamp-keyed one.
pub(crate) fn terminal_fact() -> (Uuid, HLC, &'static str) {
    let fixture = identity_fixture();
    let vector = fixture_vector(&fixture, "erasure_vectors", "e6_packed_maximum_stamp");
    (vector_uuid(vector), vector_stamp(vector), "source-S")
}
