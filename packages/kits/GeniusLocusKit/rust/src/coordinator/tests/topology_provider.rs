// codechi:test rit
//! Node topology provider registration and its read-once contract (CO-NT-1, 3 to 5).
use super::*;
use super::support::*;

// -----------------------------------------------------------------
// Node topology provider — coordinator-level wiring.
//
// These tests exercise the coordinator surface (register_node_topology +
// recall_tunnels merge), not just the trait.
//
// CO-NT-1: no registered provider → recall_tunnels returns stored tunnels
//          only (behaviour unchanged, no synthetic containment tunnels).
// CO-NT-3: provider is called EXACTLY ONCE per recall_tunnels call (G1).
// CO-NT-4: closing an estate drops its topology provider — closed handle
//          leaves no stale provider entry.
// CO-NT-5: unregistered estate unchanged — registering a provider on
//          handle A does not affect handle B.
// CO-NT-2 and CO-NT-6 to 8 (the G5 wing filter and the synthetic tunnel field
// values) are in tests/topology_provider_g5.rs.
// -----------------------------------------------------------------

/// Instrumented provider for coordinator-level tests (CO-NT-3 call-count gate).
///
/// Uses `std::cell::Cell` so the call count can be mutated through a
/// shared reference — the coordinator holds the provider behind `Arc<dyn …>`
/// and never gives us `&mut` back. This is safe because tests are
/// single-threaded and the coordinator is also not `Send` in these tests.
struct CallCountProvider {
    edges: Vec<(String, String)>,
    call_count: std::cell::Cell<usize>,
}

impl CallCountProvider {
    fn new(edges: Vec<(String, String)>) -> Self {
        Self { edges, call_count: std::cell::Cell::new(0) }
    }
    fn call_count(&self) -> usize { self.call_count.get() }
}

// SAFETY: single-threaded tests only; Cell is not Sync but the Arc wrapping
// for the coordinator requires Send+Sync. In tests we know no concurrent
// access occurs. The `unsafe impl Sync` is the same technique used for the
// test-seam RefCell fields on EstateCoordinator itself.
unsafe impl Send for CallCountProvider {}

unsafe impl Sync for CallCountProvider {}

impl crate::node_topology::NodeTopologyProvider for CallCountProvider {
    fn parent_id(&self, _: &str) -> Option<String> { None }
    fn child_ids(&self, _: &str) -> Vec<String> { Vec::new() }
    fn tree_edges(&self, _scope: Option<&[String]>) -> Vec<(String, String)> {
        self.call_count.set(self.call_count.get() + 1);
        self.edges.clone()
    }
}

/// Build the canonical 4-edge test tree: root→A, root→B, A→C, B→D.
fn small_tree_edges() -> Vec<(String, String)> {
    vec![
        ("root".to_string(), "A".to_string()),
        ("root".to_string(), "B".to_string()),
        ("A".to_string(),    "C".to_string()),
        ("B".to_string(),    "D".to_string()),
    ]
}

// CO-NT-1: when no NodeTopologyProvider is registered, recall_tunnels
// returns only the estate's stored tunnels — identical to pre-registration
// behaviour. Synthetic containment tunnels must NOT appear.
#[test]
fn co_nt1_no_provider_behaviour_unchanged() {
    let (coord, h) = open_one();

    // Capture a tunnel and read it back without a provider.
    let estate = coord.estate_for(&h).expect("estate");
    estate
        .capture_tunnel(tunnel_frame("wing-a", "wing-b", "links"), NOW)
        .unwrap();

    let tunnels = coord.recall_tunnels(&h, "wing-a").expect("recall_tunnels");

    // Stored tunnel is present.
    assert_eq!(tunnels.len(), 1, "expected 1 stored tunnel; got {}", tunnels.len());
    // No containment labels when no provider is registered.
    let containment_count = tunnels.iter().filter(|t| t.label == "containment").count();
    assert_eq!(
        containment_count, 0,
        "no provider registered — no containment tunnels expected, found {containment_count}"
    );
}

// CO-NT-3: the provider's tree_edges is called EXACTLY ONCE per
// recall_tunnels invocation (G1 read-once-and-freeze contract).
#[test]
fn co_nt3_provider_called_exactly_once_per_recall() {
    let provider = Arc::new(CallCountProvider::new(small_tree_edges()));
    let provider_ref = Arc::clone(&provider);
    let (mut coord, h) = open_one();
    coord.register_node_topology(&h, provider);

    // First recall_tunnels call.
    _ = coord.recall_tunnels(&h, "wing-1").expect("recall_tunnels 1");
    assert_eq!(
        provider_ref.call_count(), 1,
        "after first recall_tunnels: call count must be exactly 1"
    );

    // Second recall_tunnels call must increment independently.
    _ = coord.recall_tunnels(&h, "wing-2").expect("recall_tunnels 2");
    assert_eq!(
        provider_ref.call_count(), 2,
        "after second recall_tunnels: call count must be exactly 2 (one per call)"
    );
}

// CO-NT-4: closing an estate drops its topology provider — the provider
// registry entry for the handle is removed on close.
#[test]
fn co_nt4_close_drops_topology_provider() {
    let (mut coord, h) = open_one();
    let provider: Arc<dyn crate::node_topology::NodeTopologyProvider> =
        Arc::new(crate::node_topology::MemoryTopologyProvider::new(
            [("A".to_string(), "root".to_string())]
        ));
    coord.register_node_topology(&h, provider);
    // The provider is registered before close.
    coord.close(&h).expect("close");
    // After close, the provider entry must be gone — not just the estate.
    // We prove this by confirming the node_topology_providers map no longer
    // holds the handle. Direct field access via the internal registry.
    assert!(
        !coord.node_topology_providers.contains_key(&h),
        "topology provider entry must be dropped when estate is closed"
    );
}

// CO-NT-5: registering a provider on handle A does not affect handle B —
// unregistered estates remain unchanged.
#[test]
fn co_nt5_unregistered_estate_unchanged() {
    let mut coord = EstateCoordinator::new();
    let store_a: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let store_b: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let ha = coord.open(store_a, OwnerCredentials::new("owner-a"), 0, 100).expect("open A");
    let hb = coord.open(store_b, OwnerCredentials::new("owner-b"), 0, 100).expect("open B");

    // Register provider on A only.
    let provider: Arc<dyn crate::node_topology::NodeTopologyProvider> =
        Arc::new(crate::node_topology::MemoryTopologyProvider::new(
            [("A".to_string(), "root".to_string())]
        ));
    coord.register_node_topology(&ha, provider);

    // B has no stored tunnels and no provider — must return empty, no containment.
    let tunnels_b = coord.recall_tunnels(&hb, "any-wing").expect("recall_tunnels B");
    let containment_b = tunnels_b.iter().filter(|t| t.label == "containment").count();
    assert_eq!(
        containment_b, 0,
        "estate B has no provider — no containment tunnels expected"
    );
    assert!(
        tunnels_b.is_empty(),
        "estate B has no stored tunnels — result must be empty"
    );
}
