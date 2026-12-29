//! GET /api/lattice and GET /api/graph: the response keys, the unclassified
//! sentinel left out, and the topology snapshot read from the stats store.

use aria_mcp::dispatcher::Dispatcher;

use super::support::{round_trip_get, round_trip_get_with, round_trip_get_with_stats_store};

#[test]
fn http_get_lattice_returns_200_with_addresses_key() {
    let (status, body) = round_trip_get("/api/lattice");
    assert_eq!(status, 200);
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    // Top-level "addresses" key must be present (array, may be empty on fresh store).
    assert!(v.get("addresses").is_some(), "expected 'addresses' key in /api/lattice response");
    assert!(v["addresses"].is_array());
}

#[test]
fn http_get_lattice_omits_unclassified_sentinel() {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;

    let registry = aria_mcp::estate_registry::EstateRegistry::new_inmemory_bare();
    let handle = registry.default.handle;
    {
        let coord = registry.coord.lock().unwrap();
        let now = aria_mcp::dispatch::wall_now();
        coord
            .capture(
                &handle,
                CaptureFrame::new(
                    "git status\nrm .git/index.lock",
                    CaptureChannel::ImportedFile,
                    "http-lattice",
                    LatticeAnchor::udc("000"),
                    "http-tests",
                    "test-model",
                ),
                now,
            )
            .expect("000 fixture capture must succeed");
        coord
            .capture(
                &handle,
                CaptureFrame::new(
                    "computing systems and data processing",
                    CaptureChannel::ImportedFile,
                    "http-lattice",
                    LatticeAnchor::udc("006"),
                    "http-tests",
                    "test-model",
                ),
                now,
            )
            .expect("006 fixture capture must succeed");
    }

    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let (status, body) = round_trip_get_with("/api/lattice", dispatcher);
    assert_eq!(status, 200);
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let addresses = v["addresses"].as_array().expect("addresses array");
    assert_eq!(addresses.len(), 1, "000 sentinel must not appear in /api/lattice: {v}");
    assert_eq!(addresses[0]["code"].as_str(), Some("006"));
    assert_eq!(addresses[0]["count"].as_i64(), Some(1));
}

#[test]
fn http_get_graph_returns_200_with_nodes_edges_communities_keys() {
    let (status, body) = round_trip_get("/api/graph");
    assert_eq!(status, 200);
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(v.get("nodes").is_some(), "expected 'nodes' key in /api/graph response");
    assert!(v.get("edges").is_some(), "expected 'edges' key in /api/graph response");
    assert!(v["nodes"].is_array());
    assert!(v["edges"].is_array());
    // communities is part of the GraphPayload wire contract even when the
    // store is empty — an empty array, never a missing key.
    let communities = v["communities"].as_array().expect("communities array");
    assert!(communities.is_empty(), "fresh store must yield zero communities");
}


/// GET /api/graph with no stats store wired returns `structurePending: true`
/// and empty arrays. This is the correct cold-start behavior — the governor has
/// not yet fired, or no stats store is configured.
#[test]
fn http_get_graph_no_store_returns_structure_pending() {
    // round_trip_get passes None for stats_store → structurePending: true.
    let (status, body) = round_trip_get("/api/graph");
    assert_eq!(status, 200);
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(
        v["structurePending"].as_bool(),
        Some(true),
        "no store → structurePending must be true"
    );
    assert!(v["nodes"].as_array().expect("nodes").is_empty());
    assert!(v["edges"].as_array().expect("edges").is_empty());
}

/// GET /api/graph with a stats store that holds a topology snapshot returns
/// that payload verbatim. Tests the full store-read path at the HTTP layer
/// without needing a governor run.
#[test]
fn http_get_graph_store_payload_returned_verbatim() {
    use observer_sink::StatsStore;
    use uuid::Uuid;

    let store = StatsStore::new(":memory:").expect("in-memory stats store must open");
    store.open().expect("store.open must succeed");

    // Craft a minimal pre-built snapshot and write it directly to the store.
    let registry = aria_mcp::estate_registry::EstateRegistry::new_inmemory();
    // The snapshot key is the uppercase hyphenated id, as Swift's `uuidString` renders it.
    let estate_id = Uuid::from_bytes(registry.default.handle.estate_uuid).to_string().to_uppercase();
    let pre_built_payload = r#"{"nodes":[{"id":"abc","nounType":0,"communityId":1,"centrality":0.5,"anomaly":false,"tombstonedTs":null}],"edges":[],"structurePending":false,"communities":[{"id":1,"size":1,"dominantUdcCode":"510"}],"generatedTs":"2026-01-01T00:00:00Z"}"#;
    // 1_735_689_600.0 == 2025-01-01T00:00:00Z in Unix epoch seconds.
    store
        .write_topology_snapshot(&estate_id, 1_735_689_600.0, pre_built_payload, None)
        .expect("write_topology_snapshot must succeed");

    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let (status, body) = round_trip_get_with_stats_store("/api/graph", dispatcher, Some(&store));
    assert_eq!(status, 200);
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();

    // Payload returned verbatim — structurePending is false, node count correct.
    assert_eq!(
        v["structurePending"].as_bool(),
        Some(false),
        "store has snapshot → structurePending must be false"
    );
    let nodes = v["nodes"].as_array().expect("nodes array");
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0]["id"].as_str(), Some("abc"));
    let communities = v["communities"].as_array().expect("communities array");
    assert_eq!(communities.len(), 1);
    // generatedTs forwarded verbatim — transport is transparent.
    assert_eq!(v["generatedTs"].as_str(), Some("2026-01-01T00:00:00Z"));
}

/// GET /api/graph reads the topology snapshot keyed by the uppercase hyphenated estate id,
/// and only that key. Half (a): a row under the uppercase key is served verbatim
/// (structurePending false, the node id and generatedTs asserted). Half (b): a store holding
/// only the lowercase-keyed row stays structurePending true. Reading both cases would be a
/// bridge. Each half uses its own in-memory store and dispatcher.
#[test]
fn topology_snapshot_reader_uses_the_canonical_estate_key() {
    use observer_sink::StatsStore;
    use uuid::Uuid;

    let payload = r#"{"nodes":[{"id":"canonical-node","nounType":0,"communityId":1,"centrality":0.5,"anomaly":false,"tombstonedTs":null}],"edges":[],"structurePending":false,"communities":[],"generatedTs":"2026-01-02T00:00:00Z"}"#;

    // Half (a): the uppercase-keyed row is served.
    {
        let store = StatsStore::new(":memory:").expect("in-memory stats store must open");
        store.open().expect("store.open must succeed");
        let registry = aria_mcp::estate_registry::EstateRegistry::new_inmemory();
        let uppercase = Uuid::from_bytes(registry.default.handle.estate_uuid).to_string().to_uppercase();
        store
            .write_topology_snapshot(&uppercase, 1_735_776_000.0, payload, None)
            .expect("write_topology_snapshot must succeed");

        let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
        let (status, body) = round_trip_get_with_stats_store("/api/graph", dispatcher, Some(&store));
        assert_eq!(status, 200);
        let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            v["structurePending"].as_bool(),
            Some(false),
            "an uppercase-keyed row must be served, so structurePending must be false"
        );
        assert_eq!(v["nodes"][0]["id"].as_str(), Some("canonical-node"));
        assert_eq!(v["generatedTs"].as_str(), Some("2026-01-02T00:00:00Z"));
    }

    // Half (b): only the lowercase-keyed row exists, so the response stays pending.
    {
        let store = StatsStore::new(":memory:").expect("in-memory stats store must open");
        store.open().expect("store.open must succeed");
        let registry = aria_mcp::estate_registry::EstateRegistry::new_inmemory();
        let lowercase = Uuid::from_bytes(registry.default.handle.estate_uuid).to_string();
        assert_ne!(lowercase, lowercase.to_uppercase(), "the estate id must carry a hex letter for the case to matter");
        store
            .write_topology_snapshot(&lowercase, 1_735_776_000.0, payload, None)
            .expect("write_topology_snapshot must succeed");

        let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
        let (status, body) = round_trip_get_with_stats_store("/api/graph", dispatcher, Some(&store));
        assert_eq!(status, 200);
        let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            v["structurePending"].as_bool(),
            Some(true),
            "a lowercase-keyed row must not be served"
        );
    }
}
