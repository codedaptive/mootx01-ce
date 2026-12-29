
use persistence_kit::schema::{
    ColumnDeclaration, IndexDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration,
};
use persistence_kit::TypedValue;

pub(super) const KIT: &str = "NilStartKit";
pub(super) const TABLE: &str = "records";
const LABEL_INDEX: &str = "records_label_idx";
const FAILING_POSTGRES: &str = "INSERT INTO \"records\" (\"no_such_column\") VALUES (1)";

fn records_table() -> TableDeclaration {
    TableDeclaration::new(
        TABLE,
        vec![
            ColumnDeclaration::uuid("id"),
            ColumnDeclaration::text("label"),
            ColumnDeclaration::text("note").nullable(),
            ColumnDeclaration::int("score").with_default(TypedValue::Int(0)),
            ColumnDeclaration::text("tag"),
        ],
        vec!["id".to_string()],
    )
}

pub(super) fn label_index() -> IndexDeclaration {
    IndexDeclaration::new(LABEL_INDEX, TABLE, vec!["label".to_string()])
}

fn add_note() -> SchemaOperation {
    SchemaOperation::AddColumn {
        table: TABLE.to_string(),
        column: ColumnDeclaration::text("note").nullable(),
    }
}

fn add_score() -> SchemaOperation {
    SchemaOperation::AddColumn {
        table: TABLE.to_string(),
        column: ColumnDeclaration::int("score").with_default(TypedValue::Int(0)),
    }
}

fn add_tag() -> SchemaOperation {
    SchemaOperation::AddColumn {
        table: TABLE.to_string(),
        column: ColumnDeclaration::text("tag"),
    }
}

fn hop_one_to_two() -> Migration {
    Migration { from_version: 1, to_version: 2, operations: vec![add_note()] }
}

fn hop_two_to_three() -> Migration {
    Migration { from_version: 2, to_version: 3, operations: vec![add_score(), add_tag()] }
}

fn failing_hop_two_to_three() -> Migration {
    Migration {
        from_version: 2,
        to_version: 3,
        operations: vec![
            add_score(),
            add_tag(),
            SchemaOperation::Custom { sqlite: None, postgresql: Some(FAILING_POSTGRES.to_string()) },
        ],
    }
}

pub(super) fn successful_ladder() -> Vec<Migration> {
    vec![hop_one_to_two(), hop_two_to_three()]
}

pub(super) fn failing_ladder() -> Vec<Migration> {
    vec![hop_one_to_two(), failing_hop_two_to_three()]
}

pub(super) fn version_one() -> SchemaDeclaration {
    SchemaDeclaration::new(
        KIT,
        1,
        vec![TableDeclaration::new(
            TABLE,
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("label")],
            vec!["id".to_string()],
        )],
    )
}

fn target(migrations: Vec<Migration>) -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, 3, vec![records_table()])
        .with_indices(vec![label_index()])
        .with_migrations(migrations)
}

pub(super) fn successful_target() -> SchemaDeclaration {
    target(successful_ladder())
}

pub(super) fn failing_target() -> SchemaDeclaration {
    target(failing_ladder())
}
