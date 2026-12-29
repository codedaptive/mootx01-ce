//! Setup shared by the telemetry tests: the capturing sink, the store and estate
//! builders, the sample nouns, the frame builder, `TelemetryReset`, the enabled
//! sink installer and the wing filer.
//! One support file serves the whole folder, so it runs past 150 lines.

use std::sync::{Arc, Mutex};

use intellectus_lib::{Intellectus, NoOpSink, StatSample, StatsSink};
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::kg_fact::KGFact;
use locus_kit::node_store::NodeStore;
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelKind;
use uuid::Uuid;

// ─────────────────────────────────────────────────────────────────
// CapturingSink — records every received StatSample, thread-safe
// ─────────────────────────────────────────────────────────────────

pub(super) struct CapturingSink {
    pub(super) samples: Mutex<Vec<StatSample>>,
}

impl CapturingSink {
    pub(super) fn new() -> Self {
        CapturingSink { samples: Mutex::new(Vec::new()) }
    }

    /// Count this estate's metrics and events, excluding unrelated emitters.
    pub(super) fn count_for_estate_tag(&self, estate_tag: &str) -> usize {
        self.all_samples().into_iter().filter(|sample| match sample {
            StatSample::Metric { tags, .. } => tags.get("estate").map(String::as_str) == Some(estate_tag),
            StatSample::Event { estate, .. } => estate == estate_tag,
        }).count()
    }

    pub(super) fn all_samples(&self) -> Vec<StatSample> {
        self.samples.lock().unwrap().clone()
    }

    /// Count metrics with the given name AND matching estate tag.
    /// Used to filter out emissions from concurrent tests on different
    /// stores — each store has a unique estate UUID.
    pub(super) fn count_for_estate(&self, name: &str, estate_tag: &str) -> usize {
        self.all_samples().into_iter().filter(|s| {
            if let StatSample::Metric { name: n, tags, .. } = s {
                n == name && tags.get("estate").map(|s| s.as_str()) == Some(estate_tag)
            } else {
                false
            }
        }).count()
    }

    /// All samples with the given name AND matching estate tag.
    pub(super) fn samples_for_estate(&self, name: &str, estate_tag: &str) -> Vec<StatSample> {
        self.all_samples().into_iter().filter(|s| {
            if let StatSample::Metric { name: n, tags, .. } = s {
                n == name && tags.get("estate").map(|s| s.as_str()) == Some(estate_tag)
            } else {
                false
            }
        }).collect()
    }

    /// All Event samples whose `estate` field matches `estate_tag`.
    pub(super) fn event_samples_for_estate(&self, estate_tag: &str) -> Vec<StatSample> {
        self.all_samples().into_iter().filter(|s| {
            if let StatSample::Event { estate, .. } = s {
                estate == estate_tag
            } else {
                false
            }
        }).collect()
    }
}

impl StatsSink for CapturingSink {
    fn receive(&self, sample: StatSample) {
        self.samples.lock().unwrap().push(sample);
    }
}

// ─────────────────────────────────────────────────────────────────
// Store helpers
// ─────────────────────────────────────────────────────────────────

/// Derives a deterministic UUID string from a short label using FNV-1a
/// hashing, so the same short label produces a consistent, valid UUID across runs.
pub(super) fn tid(label: &str) -> String {
    if Uuid::parse_str(label).is_ok() {
        return label.to_string();
    }
    let mut bytes = [0u8; 16];
    let mut h: u64 = 0xcbf29ce484222325u64;
    for (i, b) in label.bytes().enumerate() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
        bytes[i % 16] ^= (h & 0xff) as u8;
        bytes[(i + 7) % 16] ^= ((h >> 32) & 0xff) as u8;
    }
    for i in 0..16usize {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(0x100000001b3);
        bytes[i] = bytes[i].wrapping_add((h & 0xff) as u8);
    }
    bytes[6] = (bytes[6] & 0x0f) | 0x40; // UUID v4 version nibble
    bytes[8] = (bytes[8] & 0x3f) | 0x80; // UUID variant nibble
    let hex: String = bytes.iter().map(|b| format!("{:02x}", b)).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// Creates a fresh InMemoryDrawerStore with a new estate UUID each call.
pub(super) fn make_fresh_store() -> InMemoryDrawerStore {
    InMemoryDrawerStore::new(1_000_000, None).expect("InMemoryDrawerStore::new must succeed")
}

/// Returns the estate UUID string from a store via its manifest.
pub(super) fn estate_tag_of(store: &InMemoryDrawerStore) -> String {
    store.read_manifest().expect("read_manifest must succeed").estate_uuid
}

/// A minimal valid Drawer for testing.
/// `label` is a short name; this function converts it to a deterministic
/// UUID via `tid()` so the Rust stores' UUID-format validation passes.
pub(super) fn sample_drawer(label: &str) -> Drawer {
    Drawer {
        id: tid(label),
        lineage_id: Uuid::new_v4(),
        parent_node_id: "test-parent".to_string(),
        content: "Test content for telemetry".to_string(),
        added_by: "test-agent".to_string(),
        embedding_model_id: "minilm-v2".to_string(),
        adjective_bitmap: 0,
        operational_bitmap: 0,
        provenance: 0,
        filed_at: 1_000_000,
        event_time: 1_000_000,
        source_file: None,
        chunk_index: None,
        tombstoned_at: None,
        removed_by_batch: None,
        udc_code: String::new(),
        udc_facets: None,
        wikidata_qid: None,
        wikidata_qids_secondary: None,
        ssc_facts: None,
        subject: None,
        subject_pipeline_version: None,
        subject_at: None,
    }
}

/// A minimal valid Tunnel for testing.
/// `source_label` and `target_label` are short names converted to UUID
/// strings via `tid()` to satisfy the stores' UUID-format validation.
pub(super) fn sample_tunnel(source_label: &str, target_label: &str) -> Tunnel {
    let source_id = tid(source_label);
    let target_id = tid(target_label);
    Tunnel {
        id: tid(&format!("tunnel-{source_label}-{target_label}")),
        source_drawer_id: Some(source_id.clone()),
        target_drawer_id: Some(target_id.clone()),
        source_wing: "wing-tel".to_string(),
        source_room: "room-tel".to_string(),
        target_wing: "wing-tel".to_string(),
        target_room: "room-tel".to_string(),
        label: "test-tunnel".to_string(),
        kind: TunnelKind::References,
        adjective_bitmap: 0,
        operational_bitmap: 0,
        provenance_bitmap: 0,
        filed_at: 1_000_000,
        tombstoned_at: None,
        added_by: "test-agent".to_string(),
        removed_by_batch: None,
        order_key: None,
        ext: None,
    }
}

/// A minimal valid KGFact for testing.
/// `label` and `drawer_label` are short names converted via `tid()`.
pub(super) fn sample_kgfact(label: &str, drawer_label: &str) -> KGFact {
    KGFact::new(
        tid(label),
        "SubjectA".to_string(),
        "relatesTo".to_string(),
        "ObjectB".to_string(),
        tid(drawer_label),
        1_000_000,
    )
}

/// Declared after the shared lock guard, so cleanup runs before unlocking,
/// including when an assertion panics.
pub(super) struct TelemetryReset;

impl Drop for TelemetryReset {
    fn drop(&mut self) {
        Intellectus::set_enabled(false);
        Intellectus::install(Arc::new(NoOpSink));
    }
}

/// Build an Estate over a fresh InMemoryDrawerStore for event-emission tests.
pub(super) fn make_fresh_estate() -> Estate {
    let store = Arc::new(
        InMemoryDrawerStore::new(1_000_000, None).expect("InMemoryDrawerStore::new must succeed"),
    );
    Estate::create(store, OwnerCredentials::new("test-owner"), None)
        .expect("Estate::create must succeed")
}

/// Estate with the in-memory store kept as a concrete handle, so a test can seed
/// drawers directly (the fold-in prior) as the fold-in parity fixtures do.
pub(super) fn make_estate_with_store() -> (Estate, Arc<InMemoryDrawerStore>) {
    let store = Arc::new(
        InMemoryDrawerStore::new(1_000_000, None).expect("InMemoryDrawerStore::new must succeed"),
    );
    let estate = Estate::create(store.clone(), OwnerCredentials::new("test-owner"), None)
        .expect("Estate::create must succeed");
    (estate, store)
}

/// A minimal valid CaptureFrame with the given content, for batch tests that
/// need distinct drawers (`capture_frame` fixes the content).
pub(super) fn capture_frame_with_content(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "room-event-test",
        LatticeAnchor::udc("004"),
        "test-agent",
        "minilm-v2",
    )
}

/// Installs a fresh sink and turns monitoring on. Each install replaces the
/// previous sink, so the returned sink holds only samples emitted after this call.
pub(super) fn install_enabled_sink() -> Arc<CapturingSink> {
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    sink
}

/// Creates a wing named `wing` with one room under it, and files drawer
/// `drawer_label` in that room. A fresh InMemory store has no estate root, so
/// the root is created first. `create_root` is idempotent and returns the
/// existing root when one is present. A later `drawers_in_wing(wing)` then takes
/// its non-empty branch. The caller turns monitoring off first, so the setup is
/// not sampled.
pub(super) fn file_drawer_in_wing(store: &InMemoryDrawerStore, wing: &str, room: &str, drawer_label: &str) {
    let storage = DrawerStore::storage(store).expect("in-memory store must expose its storage");
    let nodes = NodeStore::new(storage, None);
    let root = nodes.create_root("Estate", 1_000_000).expect("create estate root");
    let wing_node = nodes.create_node(wing, root.id, 1_000_000).expect("create wing node");
    let room_node = nodes.create_node(room, wing_node.id, 1_000_000).expect("create room node");
    let mut drawer = sample_drawer(drawer_label);
    drawer.parent_node_id = room_node.id.to_string();
    store.add_drawer(&drawer, 1_000_000).expect("add_drawer into wing room");
}
