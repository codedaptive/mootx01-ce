//! TopologyAnalysis — the estate topology snapshot. Surfaces
//! SubstrateML's gated Louvain `CommunityDetection` and `EigenvalueCentrality`
//! over a WEIGHTED graph assembled from drawer/tunnel/KGFact descriptors,
//! then shapes the result for the /api/graph wire. Owns no math (I-17);
//! pure and total (I-18) — no store access, no clocks.
//!
//! Analysis lives in NeuronKit rather than the composition layer. Callers
//! perform the estate reads and hand plain descriptors here.
//!
//! Unlike Keystones/Constellation (unit-weight per SPEC § 7.1), topology
//! assembles a weighted graph: tunnel 1.0 (explicit structural link),
//! kgFact 0.3 (derived shared-subject bond — weaker evidence class),
//! lattice 0.2 (derived classification overlay — drawers sharing a real,
//! non-"000" udc_code bonded in a star from the earliest-filed member).
//! Lattice overlays are emitted on the wire but do not feed centrality or
//! Louvain; default topology clusters on explicit/semantic structure.
//
// Over 150 lines only because the inline test module stays in the root so test IDs hold (S-540); the code above the tests is 47 lines.

mod topology_max_passes;
mod topology_max_levels;
mod topology_resolution;
mod kgfact_clique_cap;
mod topology_drawer_input;
mod topology_tunnel_input;
mod topology_fact_input;
mod graph_topology_node;
mod graph_topology_edge;
mod graph_topology_community;
mod graph_topology_type;
mod epoch_to_iso8601;
mod graph_topology;

pub use topology_max_passes::TOPOLOGY_MAX_PASSES;
pub use topology_max_levels::TOPOLOGY_MAX_LEVELS;
pub use topology_resolution::TOPOLOGY_RESOLUTION;
pub use kgfact_clique_cap::KGFACT_CLIQUE_CAP;
pub use topology_drawer_input::TopologyDrawerInput;
pub use topology_tunnel_input::TopologyTunnelInput;
pub use topology_fact_input::TopologyFactInput;
pub use graph_topology_node::GraphTopologyNode;
pub use graph_topology_edge::GraphTopologyEdge;
pub use graph_topology_community::GraphTopologyCommunity;
pub use graph_topology_type::GraphTopology;
pub use epoch_to_iso8601::epoch_to_iso8601;
pub use graph_topology::graph_topology;

#[cfg(test)]
use std::collections::BTreeMap;

#[cfg(test)]
mod tests {
    use super::*;

    const T0: i64 = 1_700_000_000;

    fn drawer(id: &str, udc: &str) -> TopologyDrawerInput {
        TopologyDrawerInput {
            id: id.to_string(),
            udc_code: udc.to_string(),
            filed_at: T0,
            event_time: T0,
            tombstoned: false,
            tombstoned_at: None,
            sensitivity: None,
        }
    }

    fn dead_drawer(id: &str, at: Option<i64>) -> TopologyDrawerInput {
        TopologyDrawerInput {
            id: id.to_string(),
            udc_code: String::new(),
            filed_at: T0,
            event_time: T0,
            tombstoned: true,
            tombstoned_at: at,
            sensitivity: None,
        }
    }

    fn tunnel(src: &str, tgt: &str) -> TopologyTunnelInput {
        TopologyTunnelInput {
            source_drawer_id: Some(src.to_string()),
            target_drawer_id: Some(tgt.to_string()),
            filed_at: T0,
            tombstoned_at: None,
            kind: None,
            lifecycle: None,
            strength: None,
            contested: false,
            retired: false,
            endorsed: false,
            sensitivity: None,
        }
    }

    fn dead_tunnel(src: &str, tgt: &str, at: i64) -> TopologyTunnelInput {
        TopologyTunnelInput { tombstoned_at: Some(at), ..tunnel(src, tgt) }
    }

    /// Three drawers tunnel-linked into a triangle. Phase-1 Louvain cannot
    /// merge an isolated pair (modularity gain 0), and even a lone triangle
    /// needs a bridge for positive gain — fixtures use the bridged pair.
    fn triangle(
        tag: &str,
        udcs: [&str; 3],
    ) -> (
        Vec<TopologyDrawerInput>,
        Vec<TopologyTunnelInput>,
        Vec<String>,
    ) {
        let ids: Vec<String> = (0..3).map(|i| format!("{tag}-{i}")).collect();
        let drawers = ids.iter().zip(udcs).map(|(id, u)| drawer(id, u)).collect();
        let tunnels = vec![
            tunnel(&ids[0], &ids[1]),
            tunnel(&ids[0], &ids[2]),
            tunnel(&ids[1], &ids[2]),
        ];
        (drawers, tunnels, ids)
    }

    // Known vectors for the civil-from-days formatter, including pre-1970
    // Euclidean splits, century non-leap (1900) and 400-year leap (2000).
    #[test]
    fn epoch_to_iso8601_known_vectors() {
        // Inputs are epoch MILLISECONDS; ×1000 the seconds vectors.
        assert_eq!(epoch_to_iso8601(0), "1970-01-01T00:00:00Z");
        assert_eq!(epoch_to_iso8601(86_399_000), "1970-01-01T23:59:59Z");
        assert_eq!(epoch_to_iso8601(951_782_400_000), "2000-02-29T00:00:00Z");
        assert_eq!(epoch_to_iso8601(1_717_200_000_000), "2024-06-01T00:00:00Z");
        assert_eq!(epoch_to_iso8601(-1_000), "1969-12-31T23:59:59Z");
        assert_eq!(epoch_to_iso8601(-2_208_988_800_000), "1900-01-01T00:00:00Z");
    }

    #[test]
    fn nodes_carry_created_ts_from_filed_at() {
        let topo = graph_topology(&[drawer("a", "510")], &[], &[], "", 0.0);
        assert_eq!(
            topo.nodes[0].created_ts.as_deref(),
            Some(epoch_to_iso8601(T0).as_str())
        );
        assert_eq!(
            topo.nodes[0].last_active_ts.as_deref(),
            Some(epoch_to_iso8601(T0).as_str())
        );
        assert_eq!(topo.nodes[0].tombstoned_ts, None);
    }

    #[test]
    fn tunnel_edges_carry_created_ts() {
        let topo = graph_topology(
            &[drawer("a", ""), drawer("b", "")],
            &[tunnel("a", "b")],
            &[],
            "",
            0.0,
        );
        let e = topo.edges.iter().find(|e| e.edge_type == "tunnel").unwrap();
        assert!(e.created_ts.is_some());
        assert_eq!(e.tombstoned_ts, None);
    }

    #[test]
    fn kg_fact_bonds_weight_03_nil_timestamps() {
        let facts = vec![
            TopologyFactInput {
                subject: "s".into(),
                source_drawer_id: "a".into(),
            },
            TopologyFactInput {
                subject: "s".into(),
                source_drawer_id: "b".into(),
            },
        ];
        // estate/ts: explicit sentinels — unit tests have no estate context.
        let topo = graph_topology(&[drawer("a", ""), drawer("b", "")], &[], &facts, "", 0.0);
        let kg = topo.edges.iter().find(|e| e.edge_type == "kgFact").unwrap();
        assert_eq!(kg.weight, 0.3);
        assert_eq!(kg.created_ts, None);
        assert_eq!(kg.tombstoned_ts, None);
    }

    #[test]
    fn bridged_triangles_merge_into_one_community_at_lens_resolution() {
        // At gamma 0.05 the
        // full-weight tunnel bridge merges the condensed triangle
        // supernodes (gain = 1.0/7.8 - 0.05*7.8*15.6/(2*7.8^2) = +0.078).
        // Correct lens behavior: the bridge is an EXPLICIT tunnel — the
        // strongest evidence class — and the absorption bound
        // w/k = 1.0/7.8 ~= 0.128 sits above gamma.
        let (md, mt, mids) = triangle("math", ["510", "510", "510"]);
        let (ad, at, aids) = triangle("art", ["700", "700", "700"]);
        let mut tunnels = [mt, at].concat();
        tunnels.push(tunnel(&mids[0], &aids[0]));
        let topo = graph_topology(&[md, ad].concat(), &tunnels, &[], "", 0.0);
        assert_eq!(topo.communities.len(), 1);
        assert_eq!(topo.communities[0].size, 6);
        // 510 and 700 tie at 3 members each; ascending tie-break -> "510".
        assert_eq!(topo.communities[0].dominant_udc_code, "510");
        // Community id matches every member node's assignment.
        for id in mids.iter().chain(aids.iter()) {
            let n = topo.nodes.iter().find(|n| &n.id == id).unwrap();
            assert_eq!(n.community_id, topo.communities[0].id);
        }
    }

    #[test]
    fn dominant_ties_break_lexicographically_ascending() {
        // DISJOINT triangles — a full-weight bridge would merge them at
        // gamma 0.05 (see the bridged-triangles test) and destroy the
        // per-community tie this test exercises. Disjoint components can
        // never merge: there is no candidate edge for any gamma.
        let (ld, lt, _lids) = triangle("tie", ["700", "510", ""]);
        let (rd, rt, _rids) = triangle("uni", ["900", "900", "900"]);
        let tunnels = [lt, rt].concat();
        let topo = graph_topology(&[ld, rd].concat(), &tunnels, &[], "", 0.0);
        let tied = topo
            .communities
            .iter()
            .find(|c| c.dominant_udc_code != "900")
            .unwrap();
        assert_eq!(tied.size, 3);
        assert_eq!(tied.dominant_udc_code, "510");
    }

    #[test]
    fn star_of_pairs_lattice_overlay_does_not_merge() {
        // 8 drawers = 4 tunnel-bonded pairs (w 1.0) sharing udcCode "652";
        // lattice bonding stars every drawer to the earliest-filed hub at
        // w 0.2. The overlay ships on the wire, but Louvain sees only explicit
        // tunnels and therefore keeps four pair communities.
        let mut drawers = Vec::new();
        let mut tunnels = Vec::new();
        for p in 0..4i64 {
            let a = format!("p{}a", p);
            let b = format!("p{}b", p);
            // Distinct filed_at per drawer keeps hub selection deterministic.
            drawers.push(TopologyDrawerInput {
                id: a.clone(),
                udc_code: "652".into(),
                filed_at: T0 + p * 2,
                event_time: T0,
                tombstoned: false,
                tombstoned_at: None,
                sensitivity: None,
            });
            drawers.push(TopologyDrawerInput {
                id: b.clone(),
                udc_code: "652".into(),
                filed_at: T0 + p * 2 + 1,
                event_time: T0,
                tombstoned: false,
                tombstoned_at: None,
                sensitivity: None,
            });
            tunnels.push(tunnel(&a, &b));
        }
        let topo = graph_topology(&drawers, &tunnels, &[], "", 0.0);
        assert_eq!(
            topo.edges
                .iter()
                .filter(|e| e.edge_type == "lattice")
                .count(),
            7
        );
        assert_eq!(topo.community_count, 4);
        assert_eq!(
            topo.communities.iter().map(|c| c.size).collect::<Vec<_>>(),
            vec![2, 2, 2, 2]
        );
        assert!(topo
            .communities
            .iter()
            .all(|c| c.dominant_udc_code == "652"));
    }

    #[test]
    fn dead_drawer_carries_sentinels_and_instant_and_skips_communities() {
        let died = T0 + 999;
        let (ld, lt, _) = triangle("live", ["510", "510", "510"]);
        let mut drawers = ld;
        drawers.push(dead_drawer("dead", Some(died)));
        let topo = graph_topology(&drawers, &lt, &[], "", 0.0);
        let dead = topo.nodes.iter().find(|n| n.id == "dead").unwrap();
        assert_eq!(dead.community_id, -1);
        assert_eq!(dead.centrality, 0.0);
        assert_eq!(
            dead.tombstoned_ts.as_deref(),
            Some(epoch_to_iso8601(died).as_str())
        );
        assert_eq!(topo.communities.iter().map(|c| c.size).sum::<usize>(), 3);
    }

    #[test]
    fn dead_drawer_with_unresolved_instant_keeps_sentinel() {
        let topo = graph_topology(&[dead_drawer("dead", None)], &[], &[], "", 0.0);
        assert_eq!(topo.nodes[0].community_id, -1);
        assert_eq!(topo.nodes[0].tombstoned_ts, None);
    }

    #[test]
    fn partition_invariant_under_unrelated_tombstone() {
        let (md, mt, mids) = triangle("math", ["510", "510", "510"]);
        let (ad, at, aids) = triangle("art", ["700", "700", "700"]);
        let mut tunnels = [mt, at].concat();
        tunnels.push(tunnel(&mids[0], &aids[0]));

        let partition = |extra: &[TopologyDrawerInput]| -> std::collections::BTreeSet<Vec<String>> {
            let drawers = [md.clone(), ad.clone(), extra.to_vec()].concat();
            let topo = graph_topology(&drawers, &tunnels, &[], "", 0.0);
            let mut by_comm: BTreeMap<i64, Vec<String>> = BTreeMap::new();
            for n in topo.nodes.iter().filter(|n| n.community_id >= 0) {
                by_comm
                    .entry(n.community_id)
                    .or_default()
                    .push(n.id.clone());
            }
            by_comm
                .into_values()
                .map(|mut v| {
                    v.sort();
                    v
                })
                .collect()
        };

        assert_eq!(
            partition(&[]),
            partition(&[dead_drawer("unrelated", Some(T0 + 1))])
        );
    }

    #[test]
    fn dead_tunnel_ships_but_never_bonds() {
        let died = T0 + 2000;
        let (md, mt, mids) = triangle("math", ["510", "510", "510"]);
        let (ad, at, aids) = triangle("art", ["700", "700", "700"]);
        let mut tunnels = [mt, at].concat();
        // The ONLY bridge is dead — partition must keep the triangles apart,
        // while the edge still ships for playback.
        tunnels.push(dead_tunnel(&mids[0], &aids[0], died));
        let topo = graph_topology(&[md, ad].concat(), &tunnels, &[], "", 0.0);
        assert_eq!(topo.communities.len(), 2);
        let dead_edge = topo
            .edges
            .iter()
            .find(|e| e.tombstoned_ts.is_some())
            .unwrap();
        assert_eq!(dead_edge.source, mids[0]);
        assert_eq!(dead_edge.target, aids[0]);
    }

    #[test]
    fn empty_inputs_produce_empty_topology() {
        let topo = graph_topology(&[], &[], &[], "", 0.0);
        assert!(topo.nodes.is_empty());
        assert!(topo.edges.is_empty());
        assert!(topo.communities.is_empty());
        assert_eq!(topo.community_count, 0);
    }

    // --- lattice bond contracts (L-series) ---

    fn drawer_at(id: &str, udc: &str, filed_at: i64) -> TopologyDrawerInput {
        TopologyDrawerInput {
            id: id.to_string(),
            udc_code: udc.to_string(),
            filed_at,
            event_time: T0,
            tombstoned: false,
            tombstoned_at: None,
            sensitivity: None,
        }
    }

    /// L1: Three drawers sharing a non-empty udc_code with no tunnels produce
    /// 2 lattice star edges from the earliest hub; weight 0.2; nil timestamps.
    /// A pure 3-star remains three singleton communities because lattice
    /// overlays are not Louvain input.
    #[test]
    fn lattice_star_edges_weight_and_nil_timestamps() {
        let hub = drawer_at("hub", "510", T0);
        let m1 = drawer_at("m1", "510", T0 + 100);
        let m2 = drawer_at("m2", "510", T0 + 200);
        let topo = graph_topology(&[hub, m1, m2], &[], &[], "", 0.0);
        let lat: Vec<_> = topo
            .edges
            .iter()
            .filter(|e| e.edge_type == "lattice")
            .collect();
        assert_eq!(lat.len(), 2);
        assert!(lat.iter().all(|e| e.source == "hub"));
        assert!(lat.iter().all(|e| (e.weight - 0.2).abs() < 1e-9));
        // Derived bond — no single ingest instant; live-only.
        assert!(lat.iter().all(|e| e.created_ts.is_none()));
        assert!(lat.iter().all(|e| e.tombstoned_ts.is_none()));
        assert_eq!(topo.community_count, 3);
        assert_eq!(
            topo.communities.iter().map(|c| c.size).collect::<Vec<_>>(),
            vec![1, 1, 1]
        );
    }

    /// L2: Hub selection is deterministic under permuted input order.
    /// Earliest filed_at wins; ties break by id ascending.
    #[test]
    fn lattice_hub_determinism_filed_at_then_id() {
        let t_early = T0;
        let t_late = T0 + 1000;
        // Code 300: "cc" earliest → hub. Code 400: "aaa" < "bbb" on tie → hub.
        let drawers_fwd = vec![
            drawer_at("aa", "300", t_late),
            drawer_at("bb", "300", t_late),
            drawer_at("cc", "300", t_early),
            drawer_at("aaa", "400", t_late),
            drawer_at("bbb", "400", t_late),
        ];
        let drawers_rev = vec![
            drawer_at("cc", "300", t_early),
            drawer_at("bb", "300", t_late),
            drawer_at("aa", "300", t_late),
            drawer_at("bbb", "400", t_late),
            drawer_at("aaa", "400", t_late),
        ];
        for drawers in [drawers_fwd, drawers_rev] {
            let topo = graph_topology(&drawers, &[], &[], "", 0.0);
            let lat300: Vec<_> = topo
                .edges
                .iter()
                .filter(|e| {
                    e.edge_type == "lattice" && ["aa", "bb", "cc"].contains(&e.source.as_str())
                })
                .collect();
            assert!(
                lat300.iter().all(|e| e.source == "cc"),
                "hub for code 300 must be cc (earliest filed_at)"
            );
            let lat400: Vec<_> = topo
                .edges
                .iter()
                .filter(|e| e.edge_type == "lattice" && ["aaa", "bbb"].contains(&e.source.as_str()))
                .collect();
            assert!(
                lat400.iter().all(|e| e.source == "aaa"),
                "hub for code 400 must be aaa (id tie-break ascending)"
            );
        }
    }

    /// L3: Centrality uses tunnel+kgFact adjacency only.
    /// A node with 2 tunnel connections outranks a lattice hub of 5 members.
    #[test]
    fn centrality_split_tunnel_outranks_lattice_hub() {
        let mut drawers: Vec<TopologyDrawerInput> = vec![drawer_at("lat-hub", "510", T0)];
        for i in 1..=5 {
            drawers.push(drawer_at(&format!("lat-m{i}"), "510", T0 + i));
        }
        drawers.push(drawer("tunnel-node", ""));
        drawers.push(drawer("t-peer-1", ""));
        drawers.push(drawer("t-peer-2", ""));
        let tunnels = vec![
            tunnel("tunnel-node", "t-peer-1"),
            tunnel("tunnel-node", "t-peer-2"),
        ];
        let topo = graph_topology(&drawers, &tunnels, &[], "", 0.0);
        let lat_hub_c = topo
            .nodes
            .iter()
            .find(|n| n.id == "lat-hub")
            .unwrap()
            .centrality;
        let tunnel_c = topo
            .nodes
            .iter()
            .find(|n| n.id == "tunnel-node")
            .unwrap()
            .centrality;
        assert!(
            tunnel_c > lat_hub_c,
            "tunnel-connected node must outrank lattice hub in centrality"
        );
    }

    /// L4: Empty/000 udc_code drawers and singleton groups produce zero lattice edges.
    #[test]
    fn lattice_empty_code_and_singletons_produce_no_edges() {
        let topo = graph_topology(
            &[
                drawer("a", ""),
                drawer("b", ""),
                drawer("u0", "000"),
                drawer("u1", "000"),
                drawer("c", "999"), // singleton — only one drawer with this code
            ],
            &[],
            &[],
            "",
            0.0,
        );
        assert!(topo.edges.iter().all(|e| e.edge_type != "lattice"));
    }

    #[test]
    fn dominant_code_skips_unclassified_sentinel() {
        let topo = graph_topology(
            &[drawer("a", "000"), drawer("b", "000"), drawer("c", "510")],
            &[tunnel("a", "b"), tunnel("b", "c"), tunnel("a", "c")],
            &[],
            "",
            0.0,
        );
        assert_eq!(topo.communities.len(), 1);
        assert_eq!(topo.communities[0].size, 3);
        assert_eq!(topo.communities[0].dominant_udc_code, "510");
    }

    /// L5: A tombstoned drawer in a udc_code group is excluded from the star.
    #[test]
    fn lattice_tombstoned_drawer_excluded() {
        let live1 = drawer_at("live-1", "700", T0);
        let live2 = drawer_at("live-2", "700", T0 + 1);
        let dead = TopologyDrawerInput {
            id: "dead".to_string(),
            udc_code: "700".to_string(),
            filed_at: T0 + 2,
            event_time: T0,
            tombstoned: true,
            tombstoned_at: Some(T0 + 100),
            sensitivity: None,
        };
        let topo = graph_topology(&[live1, live2, dead], &[], &[], "", 0.0);
        let lat: Vec<_> = topo
            .edges
            .iter()
            .filter(|e| e.edge_type == "lattice")
            .collect();
        assert_eq!(lat.len(), 1, "only the 2 live drawers bond");
        assert_eq!(lat[0].source, "live-1");
        assert_eq!(lat[0].target, "live-2");
        assert!(!lat.iter().any(|e| e.source == "dead" || e.target == "dead"));
    }

    // ── udc_code carry-through ──────────────────────────────────────

    /// Non-empty udc_code propagates from input to GraphTopologyNode on both
    /// live and dead nodes.
    #[test]
    fn udc_code_carry_through_live_and_dead() {
        let live = TopologyDrawerInput {
            id: "anchor".to_string(), udc_code: "615.85".to_string(),
            filed_at: T0, event_time: T0, tombstoned: false, tombstoned_at: None,
            sensitivity: None,
        };
        let dead = TopologyDrawerInput {
            id: "gone".to_string(), udc_code: "657".to_string(),
            filed_at: T0, event_time: T0, tombstoned: true, tombstoned_at: Some(T0 + 60),
            sensitivity: None,
        };
        let topo = graph_topology(&[live, dead], &[], &[], "", 0.0);

        let live_node = topo.nodes.iter().find(|n| n.id == "anchor").unwrap();
        assert_eq!(live_node.udc_code.as_deref(), Some("615.85"),
            "non-empty udc_code must be carried through on live node");

        let dead_node = topo.nodes.iter().find(|n| n.id == "gone").unwrap();
        assert_eq!(dead_node.udc_code.as_deref(), Some("657"),
            "dead nodes retain their udc_code");
    }

    /// Empty-string udc_code (unanchored sentinel) normalises to None at the
    /// GraphTopologyNode boundary — empty strings never cross it.
    #[test]
    fn udc_code_empty_string_normalises_to_none() {
        let unanchored = TopologyDrawerInput {
            id: "x".to_string(), udc_code: String::new(),
            filed_at: T0, event_time: T0, tombstoned: false, tombstoned_at: None,
            sensitivity: None,
        };
        let topo = graph_topology(&[unanchored], &[], &[], "", 0.0);
        assert_eq!(topo.nodes[0].udc_code, None,
            "empty-string udc_code must normalise to None at GraphTopologyNode boundary");
    }
}
