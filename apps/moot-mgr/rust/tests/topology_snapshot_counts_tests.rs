// codechi:test zit
// topology_snapshot_counts_tests.rs — TopologySnapshotCounts::read, from the contract:
// drawers are nodes with nounType 0; wings, rooms and communities are their arrays' lengths
// (0 when absent);
// edges count by edgeType ("tunnel", "kgFact", "nmf_bond" as lattice; any other type or
// none is not counted); generatedTs as written; None when undecodable or structurePending.

use moot_mgr::topology_edge_counts::TopologyEdgeCounts;
use moot_mgr::topology_snapshot_counts::TopologySnapshotCounts;

fn counts(drawers: usize, containers: (usize, usize), communities: usize, edges: (usize, usize, usize), ts: Option<&str>) -> Option<TopologySnapshotCounts> {
    Some(TopologySnapshotCounts {
        drawer_count: drawers,
        wing_count: containers.0,
        room_count: containers.1,
        community_count: communities,
        edge_counts: TopologyEdgeCounts { tunnel: edges.0, kg_fact: edges.1, lattice: edges.2 },
        generated_ts: ts.map(str::to_string),
    })
}

#[test]
fn topology_snapshot_counts_read() {
    let rows: [(&str, Option<TopologySnapshotCounts>); 14] = [
        (
            r#"{"nodes":[{"nounType":0},{"nounType":0},{"nounType":0},{"nounType":1}],"wings":[{},{}],"rooms":[{},{},{}],"communities":[{},{}],"edges":[{"edgeType":"tunnel"},{"edgeType":"tunnel"},{"edgeType":"kgFact"},{"edgeType":"nmf_bond"},{"edgeType":"association"},{}],"structurePending":false,"generatedTs":"2023-11-14T22:13:20.000Z"}"#,
            counts(3, (2, 3), 2, (2, 1, 1), Some("2023-11-14T22:13:20.000Z")),
        ),
        (r#"{"nodes":[{"nounType":0}],"edges":[],"structurePending":false}"#, counts(1, (0, 0), 0, (0, 0, 0), None)),
        (r#"{"nodes":[],"wings":null,"rooms":[{"id":"r"}],"edges":[]}"#, counts(0, (0, 1), 0, (0, 0, 0), None)),
        (r#"{"nodes":[{"nounType":0},{"nounType":0}],"edges":[{"edgeType":"tunnel"}]}"#, counts(2, (0, 0), 0, (1, 0, 0), None)),
        (r#"{"nodes":[{"nounType":0}],"edges":[{"edgeType":"kgFact"}],"structurePending":null}"#, counts(1, (0, 0), 0, (0, 1, 0), None)),
        (r#"{"edges":[],"structurePending":false}"#, None),
        (r#"{"nodes":[],"structurePending":false}"#, None),
        (r#"{"nodes":[],"edges":[{"edgeType":7}],"structurePending":false}"#, None),
        (r#"{"nodes":[{"nounType":2},{"id":"x"}],"communities":null,"edges":[{"edgeType":"TUNNEL"}],"structurePending":false}"#, counts(0, (0, 0), 0, (0, 0, 0), None)),
        (r#"{"nodes":[],"communities":[{"id":1},{"id":2},{"id":3}],"edges":[{"edgeType":"nmf_bond"},{"edgeType":"nmf_bond"}],"structurePending":false,"generatedTs":"2024-01-01T00:00:00.000Z"}"#, counts(0, (0, 0), 3, (0, 0, 2), Some("2024-01-01T00:00:00.000Z"))),
        (r#"{"structurePending":true,"nodes":[{"nounType":0}],"communities":[{}],"edges":[],"generatedTs":"2023-11-14T22:13:20.000Z"}"#, None),
        ("not json", None),
        ("", None),
        (r#"{"nodes":"many","edges":[],"structurePending":false}"#, None),
    ];
    for (data, expected) in rows {
        assert_eq!(TopologySnapshotCounts::read(data.as_bytes()), expected, "{data}");
    }
}
