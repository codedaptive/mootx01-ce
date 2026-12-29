// codechi:test rit
use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;

use aria_mcp::v2::knowledge_journal::{
    V2ConnectionProposalsRequest, V2KnowledgeJournalError, V2KnowledgeJournalResult,
};
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle};
use uuid::Uuid;

use super::support::{file_memory, hide, live_service, session, FACT_EVENT_MILLIS};

fn proposal_fixture(session: &SelectedV2Session, id: &str, source: Uuid, target: Uuid, kind: TunnelKind, lifecycle: TunnelLifecycle, restricted: bool, tombstoned: bool) {
    let mut tunnel = Tunnel::new(id.to_owned(), "Lab".into(), "source".into(), "Lab".into(), "target".into(), "references".into(), "test".into(), FACT_EVENT_MILLIS).with_lifecycle(lifecycle);
    tunnel.source_drawer_id = Some(source.to_string());
    tunnel.target_drawer_id = Some(target.to_string());
    tunnel.kind = kind;
    if restricted { tunnel.adjective_bitmap = (tunnel.adjective_bitmap & !(63 << 6)) | (AdjectiveSensitivity::Restricted.raw_value() << 6); }
    if tombstoned { tunnel.tombstoned_at = Some(FACT_EVENT_MILLIS); }
    session.default.store.add_tunnel(&tunnel).expect("insert fixture tunnel");
}

#[test]
fn connection_proposals_filter_lifecycle_visibility_and_order_before_limit() {
    let session = session();
    let service = live_service(&session);
    let source = file_memory(&session, "proposal source");
    let hidden = file_memory(&session, "hidden proposal endpoint");
    let cases = [
        ("90000000-0000-4000-8000-000000000000", source, TunnelKind::Blocks, TunnelLifecycle::Proposed, false, false),
        ("80000000-0000-4000-8000-000000000000", source, TunnelKind::References, TunnelLifecycle::Proposed, false, false),
        ("70000000-0000-4000-8000-000000000000", source, TunnelKind::References, TunnelLifecycle::Proposed, false, false),
        ("60000000-0000-4000-8000-000000000000", source, TunnelKind::References, TunnelLifecycle::Active, false, false),
        ("50000000-0000-4000-8000-000000000000", source, TunnelKind::References, TunnelLifecycle::Withdrawn, false, false),
        ("40000000-0000-4000-8000-000000000000", source, TunnelKind::References, TunnelLifecycle::Superseded, false, false),
        ("30000000-0000-4000-8000-000000000000", source, TunnelKind::References, TunnelLifecycle::Proposed, false, true),
        ("20000000-0000-4000-8000-000000000000", source, TunnelKind::References, TunnelLifecycle::Proposed, true, false),
        ("10000000-0000-4000-8000-000000000000", hidden, TunnelKind::References, TunnelLifecycle::Proposed, false, false),
    ];
    for (id, target, kind, lifecycle, restricted, tombstoned) in cases {
        proposal_fixture(&session, id, source, target, kind, lifecycle, restricted, tombstoned);
    }
    hide(&session, hidden);
    let read = |limit| match service.connection_proposals(V2ConnectionProposalsRequest { limit, estate_id: None }).unwrap() {
        V2KnowledgeJournalResult::Tunnels(rows) => rows,
        other => panic!("expected tunnels: {other:?}"),
    };
    let rows = read(50);
    assert_eq!(rows.iter().map(|r| r.tunnel_id.to_string()).collect::<Vec<_>>(), vec!["70000000-0000-4000-8000-000000000000", "80000000-0000-4000-8000-000000000000", "90000000-0000-4000-8000-000000000000"]);
    assert_eq!(rows.iter().map(|r| r.lifecycle.as_str()).collect::<Vec<_>>(), vec!["proposed", "proposed", "proposed"]);
    assert_eq!(rows.iter().map(|r| r.kind.as_str()).collect::<Vec<_>>(), vec!["references", "references", "blocks"]);
    assert_eq!(read(2).iter().map(|r| r.tunnel_id.to_string()).collect::<Vec<_>>(), vec!["70000000-0000-4000-8000-000000000000", "80000000-0000-4000-8000-000000000000"]);
}

#[test]
fn connection_proposals_includes_every_tunnel_kind() {
    let session = session();
    let source = file_memory(&session, "all proposal kinds source");
    let kinds = [
        TunnelKind::Supersedes, TunnelKind::References, TunnelKind::Blocks,
        TunnelKind::Validates, TunnelKind::Contradicts, TunnelKind::DerivesFrom,
        TunnelKind::Covers, TunnelKind::Elaborates, TunnelKind::RespondsTo, TunnelKind::Parent,
    ];
    for (index, kind) in kinds.into_iter().enumerate() {
        let id = format!("00000000-0000-4000-8000-{:012}", index + 1);
        proposal_fixture(&session, &id, source, source, kind, TunnelLifecycle::Proposed, false, false);
    }
    let rows = match live_service(&session).connection_proposals(V2ConnectionProposalsRequest { limit: 50, estate_id: None }).unwrap() {
        V2KnowledgeJournalResult::Tunnels(rows) => rows,
        other => panic!("expected tunnels: {other:?}"),
    };
    assert_eq!(rows.iter().map(|row| row.kind.as_str()).collect::<Vec<_>>(), vec![
        "supersedes", "references", "blocks", "validates", "contradicts",
        "derivesFrom", "covers", "elaborates", "respondsTo", "parent",
    ]);
}

#[test]
fn connection_proposals_refuses_foreign_estate() {
    let session = session();
    let result = live_service(&session).connection_proposals(V2ConnectionProposalsRequest { limit: 50, estate_id: Some(Uuid::parse_str("11111111-1111-4111-8111-111111111111").unwrap()) }).unwrap_err();
    assert_eq!(result, V2KnowledgeJournalError::InvalidArgument { code: "invalid_argument".into(), path: "estate_id".into(), message: "The requested estate is not available to this caller.".into() });
}

#[test]
fn connection_proposals_dispatch_returns_count_text_and_edges() {
    let session = session();
    let source = file_memory(&session, "proposed connection source");
    let empty = session.call("moot_connection_proposals", &BTreeMap::new()).unwrap();
    assert_eq!(empty["content"][0]["text"], "Found 0 proposed connections.");
    assert_eq!(empty["structuredContent"]["data"]["edges"], serde_json::json!([]));
    proposal_fixture(&session, "70000000-0000-4000-8000-000000000000", source, source, TunnelKind::References, TunnelLifecycle::Proposed, false, false);
    let one = session.call("moot_connection_proposals", &BTreeMap::new()).unwrap();
    assert_eq!(one["isError"], false, "{one}");
    assert_eq!(one["content"][0]["text"], "Found 1 proposed connections.");
    assert_eq!(one["structuredContent"]["data"]["edges"].as_array().unwrap().len(), 1);
    assert_eq!(one["structuredContent"]["data"]["edges"][0]["lifecycle"], "proposed");
    assert_eq!(one["structuredContent"]["meta"]["effect"], "read");
    assert_eq!(one["structuredContent"]["meta"]["completeness"], "incomplete");
}
