//! Graph-centrality PRODUCER support.
//!
//! ─────────────────────────────────────────────────────────────────
//! DO NOT REIMPLEMENT SUBSTRATE MATH.
//!
//! Eigenvalue centrality is a conformance-gated SubstrateML primitive,
//! surfaced through NeuronKit's `keystones` lens. This module is a CADENCE
//! WRAPPER over that oracle: it shapes the estate's structure graph into
//! (node_ids, edges), and the governor duty calls `neuron_kit::keystones`
//! and caches the per-drawer scores. It owns no math.
//! ─────────────────────────────────────────────────────────────────
//!
//! The cache and adjacency builder must compute an identical graph and scores
//! in every port, so a registered cache reads the same `graph` column.

mod graph_centrality_cache;
mod graph_centrality_cache_impl;
mod graph_cache_for_graph_centrality_cache;
mod kg_fact_group_cap;
mod centrality_graph;
mod build_centrality_graph;
mod compute_centrality_scores;

pub use graph_centrality_cache::GraphCentralityCache;
pub use kg_fact_group_cap::KG_FACT_GROUP_CAP;
pub use centrality_graph::CentralityGraph;
pub use build_centrality_graph::build_centrality_graph;
pub use compute_centrality_scores::compute_centrality_scores;
