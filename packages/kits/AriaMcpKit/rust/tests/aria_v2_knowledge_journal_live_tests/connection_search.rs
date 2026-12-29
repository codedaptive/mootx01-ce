// codechi:test rit
use std::collections::BTreeMap;

use serving_lib::JsonValue;
use aria_mcp::v2::knowledge_journal::{
    V2ConnectionDirection, V2ConnectionSearchRequest, V2KnowledgeJournalResult,
};
use locus_kit::tunnel_operational::TunnelKind;
use uuid::Uuid;

use super::support::{args, file_memory, hide, live_service, plant_tunnel, session};

#[test]
fn connection_search_dispatch_rows_include_active_lifecycle() {
    let session = session();
    let source = file_memory(&session, "active connection source");
    plant_tunnel(&session, "70000000-0000-4000-8000-000000000000", source, source, TunnelKind::References);
    let result = session.call("moot_connection_search", &args!["memory_id" => source.to_string()]).unwrap();
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(result["structuredContent"]["data"]["edges"].as_array().unwrap().len(), 1);
    assert_eq!(result["structuredContent"]["data"]["edges"][0]["lifecycle"], "active");
}

/// Connection search drops a tunnel whose endpoint is missing or hidden,
/// returns the rest in tunnel-id order, and applies the limit after that
/// filter. The dropped tunnels sort first and every tunnel is inserted in
/// reverse id order, so a limit applied before the filter, or an
/// insertion-order result, fails.
#[test]
fn connection_search_omits_hidden_endpoints_orders_by_tunnel_id_and_limits_after_filtering() {
    let session = session();
    let service = live_service(&session);
    let memory = file_memory(&session, "connection search hub");
    let hidden = file_memory(&session, "connection search hidden endpoint");
    let first = file_memory(&session, "connection search first visible endpoint");
    let second = file_memory(&session, "connection search second visible endpoint");
    let third = file_memory(&session, "connection search third visible endpoint");
    let missing = Uuid::new_v4();
    hide(&session, hidden);

    const MISSING_TUNNEL: &str = "10000000-0000-4000-8000-000000000000";
    const HIDDEN_TUNNEL: &str = "20000000-0000-4000-8000-000000000000";
    const FIRST_TUNNEL: &str = "30000000-0000-4000-8000-000000000000";
    const SECOND_TUNNEL: &str = "40000000-0000-4000-8000-000000000000";
    const THIRD_TUNNEL: &str = "50000000-0000-4000-8000-000000000000";
    plant_tunnel(&session, THIRD_TUNNEL, memory, third, TunnelKind::References);
    plant_tunnel(&session, SECOND_TUNNEL, second, memory, TunnelKind::References);
    plant_tunnel(&session, FIRST_TUNNEL, memory, first, TunnelKind::References);
    plant_tunnel(&session, HIDDEN_TUNNEL, memory, hidden, TunnelKind::References);
    plant_tunnel(&session, MISSING_TUNNEL, memory, missing, TunnelKind::References);

    let search = |limit: usize| -> Vec<Uuid> {
        match service.connection_search(V2ConnectionSearchRequest {
            memory_id: memory, relationship: None, direction: V2ConnectionDirection::Both, limit, estate_id: None,
        }) {
            Ok(V2KnowledgeJournalResult::Tunnels(edges)) => edges.into_iter().map(|edge| edge.tunnel_id).collect(),
            other => panic!("connection_search must answer: {other:?}"),
        }
    };
    let id = |text: &str| Uuid::parse_str(text).expect("fixture tunnel id");

    assert_eq!(search(50), vec![id(FIRST_TUNNEL), id(SECOND_TUNNEL), id(THIRD_TUNNEL)],
        "the missing and hidden endpoints are omitted and the rest come in tunnel-id order");
    assert_eq!(search(2), vec![id(FIRST_TUNNEL), id(SECOND_TUNNEL)],
        "the limit applies after the filter");
}
