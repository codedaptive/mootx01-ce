use persistence_kit::schema::{ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration};
use persistence_kit::{AuditEvent, BackendConfiguration, EstateConfiguration, PostgresStorage};
use substrate_types::hlc::HLC;
use uuid::Uuid;

pub(super) const AUDIT_LAYOUT_KIT_ID: &str = "persistence-kit-audit";

pub(super) fn audit_layout_ladder() -> SchemaDeclaration {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Tests/Conformance/postgres_audit_layout_conversion.sql");
    let fixture = std::fs::read_to_string(path).expect("shared fixture");
    let conversion = fixture.strip_suffix('\n').unwrap_or(&fixture).to_string();
    SchemaDeclaration::new(AUDIT_LAYOUT_KIT_ID, 1, Vec::new()).with_migrations(vec![Migration {
        from_version: 0,
        to_version: 1,
        operations: vec![SchemaOperation::Custom { sqlite: None, postgresql: Some(conversion) }],
    }])
}

pub(super) fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "PostgresAuditLayout",
        1,
        vec![TableDeclaration::new(
            "audit_layout_items",
            vec![ColumnDeclaration::text("label")],
            vec!["label".to_string()],
        )],
    )
}

pub(super) fn storage(url: &str) -> PostgresStorage {
    PostgresStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 2,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("construct postgres storage")
}

pub(super) fn raw(url: &str) -> postgres::Client {
    postgres::Client::connect(url, postgres::NoTls).expect("raw client")
}

pub(super) fn audit_columns(client: &mut postgres::Client) -> Vec<(String, String)> {
    client
        .query(
            "SELECT column_name, data_type FROM information_schema.columns \
             WHERE table_schema = 'moot' AND table_name = '_storagekit_audit' ORDER BY column_name",
            &[],
        )
        .unwrap()
        .iter()
        .map(|r| (r.get(0), r.get(1)))
        .collect()
}

pub(super) fn audit_column_definitions(client: &mut postgres::Client) -> Vec<String> {
    client
        .query(
            "SELECT column_name || ' ' || data_type || ' ' || is_nullable || ' ' || coalesce(column_default, '-') \
             FROM information_schema.columns \
             WHERE table_schema = 'moot' AND table_name = '_storagekit_audit' ORDER BY column_name",
            &[],
        )
        .unwrap()
        .iter()
        .map(|r| r.get(0))
        .collect()
}

pub(super) fn audit_index_definitions(client: &mut postgres::Client) -> Vec<String> {
    client
        .query(
            "SELECT indexdef FROM pg_indexes WHERE schemaname = 'moot' AND tablename = '_storagekit_audit' ORDER BY indexname",
            &[],
        )
        .unwrap()
        .iter()
        .map(|r| r.get(0))
        .collect()
}

pub(super) fn audit_indexes(client: &mut postgres::Client) -> Vec<String> {
    client
        .query(
            "SELECT indexname FROM pg_indexes WHERE schemaname = 'moot' AND tablename = '_storagekit_audit' ORDER BY indexname",
            &[],
        )
        .unwrap()
        .iter()
        .map(|r| r.get(0))
        .collect()
}

pub(crate) fn legacy_event() -> AuditEvent {
    AuditEvent {
        event_id: Uuid::new_v4(),
        estate_uuid: Uuid::new_v4(),
        row_id: Uuid::new_v4(),
        hlc: HLC { physical_time: 1_000_000_000_123, logical_count: 7, node_id: -3 },
        verb: "store".into(),
        before_adjective: Some(1),
        before_operational: Some(2),
        before_provenance: Some(3),
        after_adjective: 4,
        after_operational: 5,
        after_provenance: 6,
        before_lattice_anchor: Some(70),
        after_lattice_anchor: 80,
        before_lattice_qid: Some(71),
        after_lattice_qid: 81,
        actor: "packed-layout-row".into(),
        reason: Some("legacy".into()),
    }
}

pub(super) fn fields(events: &[AuditEvent]) -> Vec<String> {
    events.iter().map(|e| format!("{e:?}")).collect()
}
