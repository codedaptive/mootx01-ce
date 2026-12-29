//! Shared setup for the knowledge and journal live pieces: the session
//! authority, the live service over the real lower, the `args!` builder, and
//! the drawer and tunnel fixtures written below the surface.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::test_support::SelectedV2Session;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use aria_mcp::v2::knowledge_journal::{
    CoordinatorKnowledgeJournalLower, V2KnowledgeJournalAdmission, V2KnowledgeJournalAuthority,
    V2KnowledgeJournalError, V2KnowledgeJournalOperation, V2KnowledgeJournalService,
};
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle};
use persistence_kit::types::TypedValue;
use persistence_kit::{Column, StoragePredicate};
use uuid::Uuid;

/// The admission instant, in epoch milliseconds.
const NOW_MILLIS: i64 = 1_791_220_960_000;
/// The caller-supplied fact event time, in epoch milliseconds.
pub(super) const FACT_EVENT_MILLIS: i64 = 1_791_220_950_000;

macro_rules! args {
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut m: BTreeMap<String, JsonValue> = BTreeMap::new();
        $( m.insert($k.to_string(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )+
        m
    }};
}
pub(super) use args;

/// Admits the session's default estate as the selected surface does with no
/// grant live: ceiling `Elevated`, not exportable-only.
pub(super) struct SessionAuthority {
    admission: V2KnowledgeJournalAdmission,
}

impl V2KnowledgeJournalAuthority for SessionAuthority {
    fn admit(&self, _operation: V2KnowledgeJournalOperation) -> Result<V2KnowledgeJournalAdmission, V2KnowledgeJournalError> {
        Ok(self.admission.clone())
    }
}

pub(super) type LiveService = V2KnowledgeJournalService<SessionAuthority, CoordinatorKnowledgeJournalLower>;

pub(super) fn session() -> SelectedV2Session {
    SelectedV2Session::new(EstateRegistry::new_inmemory_bare())
}

/// The real lower over the session's coordinator.
pub(super) fn live_service(session: &SelectedV2Session) -> LiveService {
    V2KnowledgeJournalService::new(
        SessionAuthority {
            admission: V2KnowledgeJournalAdmission {
                estate_id: session.default.estate_id,
                estate_handle: session.default.handle.clone(),
                caller_binding: "knowledge-journal-live-test".to_owned(),
                maximum_sensitivity: AdjectiveSensitivity::Elevated,
                exportable_only: false,
                now_millis: NOW_MILLIS,
                live_grant_id: None,
            },
        },
        CoordinatorKnowledgeJournalLower::new(Arc::clone(&session.coord)),
    )
}

/// Files one memory through the wire and returns its id.
pub(super) fn file_memory(session: &SelectedV2Session, content: &str) -> Uuid {
    let result = session
        .call("moot_file_memory", &args![
            "content" => content, "subject" => content, "location" => "Lab", "impatient" => true,
        ])
        .expect("file_memory must dispatch");
    assert_eq!(result["isError"], false, "file_memory must succeed: {result}");
    let id = result["structuredContent"]["data"]["memory_id"].as_str().expect("memory_id");
    Uuid::parse_str(id).expect("memory_id is a UUID")
}

pub(super) fn stored_drawer(session: &SelectedV2Session, id: Uuid) -> locus_kit::drawer::Drawer {
    session.default.store.get_drawer(&id.to_string()).expect("read drawer").expect("drawer exists")
}

/// Writes a drawer's adjective bitmap below the surface.
pub(super) fn set_bitmap(session: &SelectedV2Session, id: Uuid, bitmap: i64) {
    let storage = session.coord.lock().expect("coordinator lock")
        .migration_storage(&session.default.handle).expect("live estate storage");
    storage.row_store().update("drawers", BTreeMap::from([
        ("adjectiveBitmap".to_owned(), TypedValue::Bitmap(bitmap)),
    ]), &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.to_string())))
        .expect("set drawer bitmap below the surface");
}

/// Raises a drawer above the `Elevated` ceiling (bits 6-11).
pub(super) fn hide(session: &SelectedV2Session, id: Uuid) {
    let drawer = stored_drawer(session, id);
    set_bitmap(session, id, (drawer.adjective_bitmap & !(63 << 6)) | (AdjectiveSensitivity::Restricted.raw_value() << 6));
}

/// Inserts an active tunnel with the given id and endpoints.
pub(super) fn plant_tunnel(session: &SelectedV2Session, tunnel_id: &str, source: Uuid, target: Uuid, kind: TunnelKind) {
    let mut tunnel = Tunnel::new(
        tunnel_id.to_owned(), "Lab".to_owned(), "source".to_owned(),
        "Lab".to_owned(), "target".to_owned(), "references".to_owned(),
        "test".to_owned(), FACT_EVENT_MILLIS,
    ).with_lifecycle(TunnelLifecycle::Active);
    tunnel.kind = kind;
    tunnel.source_drawer_id = Some(source.to_string());
    tunnel.target_drawer_id = Some(target.to_string());
    session.default.store.add_tunnel(&tunnel).expect("add_tunnel must succeed");
}
