// codechi:test rit
//! `moot_recall_shaped`'s optional `room` argument.
//!
//! A room name narrows the recall to that room of `wing`. Room names repeat
//! across wings, so `room` without `wing` is refused. The fixture puts the
//! query's words in two rooms of one wing and in a same-named room of another
//! wing, and links an in-room hit to an other-room drawer by a `responds_to`
//! tunnel, so the lexical (BM25), dense and graph lanes each have an
//! other-room drawer to propose. The wing-only recall shows each lane does
//! propose one; the room-scoped call must return only the room's drawers.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::test_support;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::{JSONRPCErrorCode, JsonValue};
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, GLKSubSpanScoring, RecallEvidencePath,
    RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use test_support::SelectedV2Session;

macro_rules! args {
    ( $( $k:expr => $v:expr ),* $(,)? ) => {{
        let mut values = BTreeMap::new();
        $( values.insert($k.to_owned(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )*
        values
    }};
}

/// The other-room drawers the lanes can reach: `betaLexical` shares the
/// query's words (lexical and dense lanes), `betaTunnel` shares none and is
/// reached only through the `responds_to` tunnel from `alphaHead`;
/// `archiveAlpha` sits in a room named `alpha` of another wing.
const NOT_IN_ROOM: [&str; 3] = ["betaLexical", "betaTunnel", "archiveAlpha"];
const QUERY: &str = "heron migration counts";

/// Files the fixture and returns the session and the drawer id by name.
fn fixture() -> (SelectedV2Session, HashMap<String, String>) {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_with(aria_mcp::estate_registry::EstateOpening::TRANSIENT));
    let records = [
        ("alphaHead", "Projects", "alpha", "heron migration counts along the alpha marsh survey"),
        ("alphaSecond", "Projects", "alpha", "heron nesting survey notes from the alpha marsh"),
        ("betaLexical", "Projects", "beta", "heron migration counts along the beta marsh survey"),
        ("betaTunnel", "Projects", "beta", "quarterly invoice ledger totals reconciled"),
        ("archiveAlpha", "Archive", "alpha", "heron migration counts along the archive marsh survey"),
    ];
    let mut ids = HashMap::new();
    for (name, wing, room, content) in records {
        let result = session
            .call("moot_file_memory", &args![
                "content" => content, "subject" => content, "wing" => wing,
                "location" => room, "impatient" => true,
            ])
            .expect("moot_file_memory must dispatch");
        assert_ne!(result["isError"], serde_json::json!(true), "{result:?}");
        let id = result["structuredContent"]["data"]["memory_id"]
            .as_str()
            .expect("moot_file_memory must return memory_id")
            .to_lowercase();
        ids.insert(name.to_owned(), id);
    }
    let link = session
        .call("moot_link_memories", &args![
            "from_id" => ids["alphaHead"].as_str(), "to_id" => ids["betaTunnel"].as_str(),
            "relationship" => "responds_to",
        ])
        .expect("moot_link_memories must dispatch");
    assert_ne!(link["isError"], serde_json::json!(true), "{link:?}");
    (session, ids)
}

/// The balanced unionBest request `shaped_recall::run` issues, over `filter`.
fn balanced(filter: Filter) -> GLKRecallRequest {
    GLKRecallRequest {
        frame: RecallFrame {
            filter_chain: vec![filter], hydration_level: HydrationLevel::Full,
            limit: Some(20), ordering: Ordering::ByEventTimeDesc, as_of: None, trace_limit: None,
        },
        mode: GLKRecallMode::UnionBest, scoring: GLKRecallScoring::MatrixAware, limit: 20,
        fallback: RecallFallbackPolicy::AllowDegraded, query_text: Some(QUERY.to_owned()),
        trace_limit: None, origin: RecallOrigin::Internal, recall_shape: None,
        door: Some("recall_shaped".to_owned()), composition: None, frontier_k: None,
        anomalous_filter: None, chest_diversity: None, sub_span_scoring: GLKSubSpanScoring::Off,
        rerank_directive: None,
    }
}

fn returned_ids(result: &serde_json::Value) -> Vec<String> {
    result["structuredContent"]["data"]["results"]
        .as_array()
        .map(|rows| rows.iter().filter_map(|r| r["id"].as_str().map(str::to_lowercase)).collect())
        .unwrap_or_default()
}

#[test]
fn recall_shaped_schema_advertises_room_as_a_string() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let request = serving_lib::JSONRPCRequest::decode(
        &serving_lib::JsonValue::try_from(serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap())
        .expect("tools/list request must decode");
    let serving_lib::ResponsePayload::Result(list) = session.dispatcher.handle(&request).payload else {
        panic!("tools/list must succeed");
    };
    let list = serving_lib::to_sj(list);
    let tool = list["tools"].as_array().expect("tools array").iter()
        .find(|t| t["name"] == "moot_recall_shaped").expect("moot_recall_shaped listed").clone();
    assert_eq!(tool["inputSchema"]["properties"]["room"], serde_json::json!({"type": "string"}));
    assert_eq!(tool["inputSchema"]["properties"]["wing"], serde_json::json!({"type": "string"}));
}

#[test]
fn room_requires_wing_and_must_not_be_empty() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let accepted = session
        .call("moot_recall_shaped", &args![
            "query" => QUERY, "filter" => "unconfirmed", "wing" => "Projects", "room" => "alpha",
        ])
        .expect("room with wing must dispatch");
    assert_ne!(accepted["isError"], serde_json::json!(true), "{accepted:?}");

    let refused = session
        .call("moot_recall_shaped", &args!["query" => QUERY, "room" => "alpha"])
        .expect_err("room without wing must be refused");
    assert_eq!(refused.code, JSONRPCErrorCode::INVALID_PARAMS);
    let data = refused.data.clone().expect("refusal carries data");
    assert_eq!(data["path"], serde_json::json!("$.room"), "{refused:?}");
    assert_eq!(data["message"], serde_json::json!("Argument 'room' requires 'wing': room names repeat across wings."),
        "{refused:?}");

    let empty = session
        .call("moot_recall_shaped", &args!["query" => QUERY, "wing" => "Projects", "room" => "  "])
        .expect_err("an empty room must be refused");
    assert_eq!(empty.code, JSONRPCErrorCode::INVALID_PARAMS);

    // `room` belongs to moot_recall_shaped alone.
    let other = session
        .call("moot_recall_precise", &args!["query" => QUERY, "wing" => "Projects", "room" => "alpha"])
        .expect_err("moot_recall_precise takes no room");
    assert_eq!(other.code, JSONRPCErrorCode::INVALID_PARAMS);
}

#[test]
fn room_scope_holds_for_every_lane() {
    let (session, ids) = fixture();
    let name: HashMap<String, String> = ids.iter().map(|(k, v)| (v.clone(), k.clone())).collect();
    let name_of = |id: &str| name.get(&id.to_lowercase()).cloned().unwrap_or_else(|| id.to_owned());
    let now = aria_mcp::dispatch::wall_now();

    // Witness: under the wing alone, the lexical, dense and graph lanes each
    // propose a beta drawer, so the room scope below has something to hold
    // back in every lane.
    let (wing_only, roomed) = {
        let coord = session.coord.lock().unwrap();
        let handle = &session.default.handle;
        let wing_only = coord
            .recall_scored(handle, balanced(Filter::All(vec![
                Filter::Unconfirmed, Filter::InWing("Projects".to_owned()),
            ])), now)
            .expect("wing-only recall");
        let roomed = coord
            .recall_scored(handle, balanced(Filter::All(vec![
                Filter::Unconfirmed, Filter::InWing("Projects".to_owned()), Filter::InRoom("alpha".to_owned()),
            ])), now)
            .expect("room-scoped recall");
        (wing_only, roomed)
    };
    let mut lane_reached_beta: HashMap<RecallEvidencePath, HashSet<String>> = HashMap::new();
    for hit in &wing_only.hits {
        let n = name_of(&hit.id);
        if n.starts_with("beta") {
            for source in &hit.sources { lane_reached_beta.entry(*source).or_default().insert(n.clone()); }
        }
    }
    assert!(lane_reached_beta.get(&RecallEvidencePath::CorpusBm25).is_some_and(|s| s.contains("betaLexical")),
        "the BM25 lane must propose the beta lexical twin under the wing; lanes: {lane_reached_beta:?}");
    assert!(lane_reached_beta.get(&RecallEvidencePath::VectorDense).is_some_and(|s| !s.is_empty()),
        "the dense lane must propose a beta drawer under the wing; lanes: {lane_reached_beta:?}");
    assert!(lane_reached_beta.get(&RecallEvidencePath::LocusGraph).is_some_and(|s| s.contains("betaTunnel")),
        "the graph lane must reach the tunnel's beta far end under the wing; lanes: {lane_reached_beta:?}");

    // The same recall with the room: no lane's hit is outside alpha.
    for hit in &roomed.hits {
        let n = name_of(&hit.id);
        assert!(!NOT_IN_ROOM.contains(&n.as_str()), "{n} leaked through lanes {:?}", hit.sources);
    }

    // The ARIA call: balanced and the lane-steering presets return only the
    // alpha drawers of Projects, and do return them.
    for preset in ["balanced", "lexical", "not_lexical", "connection"] {
        let result = session
            .call("moot_recall_shaped", &args![
                "query" => QUERY, "preset" => preset, "filter" => "unconfirmed",
                "wing" => "Projects", "room" => "alpha", "limit" => 10,
            ])
            .expect("room-scoped recall must dispatch");
        assert_ne!(result["isError"], serde_json::json!(true), "{preset}: {result:?}");
        let returned: Vec<String> = returned_ids(&result).iter().map(|id| name_of(id)).collect();
        assert!(returned.iter().all(|n| n == "alphaHead" || n == "alphaSecond"), "{preset} returned {returned:?}");
        assert!(returned.iter().any(|n| n == "alphaHead"), "{preset} must return the room's lexical match; got {returned:?}");
    }

    // The wing without the room still returns the beta lexical twin.
    let wide = session
        .call("moot_recall_shaped", &args![
            "query" => QUERY, "filter" => "unconfirmed", "wing" => "Projects", "limit" => 10,
        ])
        .expect("wing-only recall must dispatch");
    assert!(returned_ids(&wide).iter().any(|id| name_of(id) == "betaLexical"), "{wide:?}");
}
