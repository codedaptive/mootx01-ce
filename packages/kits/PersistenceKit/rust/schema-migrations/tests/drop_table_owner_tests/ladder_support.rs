use super::*;

pub(super) fn raw(sql: String) -> SchemaOperation {
    SchemaOperation::Custom { sqlite: Some(sql), postgresql: None }
}

pub(super) fn failing_hop() -> Migration {
    Migration {
        from_version: 2,
        to_version: 3,
        operations: vec![raw(FAILING_SQLITE.to_string())],
    }
}

pub(super) fn shared_notes() -> TableDeclaration {
    TableDeclaration::new(
        TABLE,
        vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("note")],
        vec!["id".to_string()],
    )
}

pub(super) fn owner_layout() -> SchemaDeclaration {
    SchemaDeclaration::new(OWNER_KIT, 1, vec![shared_notes()])
}

pub(super) fn dropping_then_failing_ladder() -> SchemaDeclaration {
    SchemaDeclaration::new(DROPPING_KIT, 3, vec![]).with_migrations(vec![
        Migration { from_version: 0, to_version: 1, operations: vec![] },
        Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![
                SchemaOperation::DropTable { name: TABLE.to_string() },
                raw(CREATE_SQLITE.to_string()),
                raw(seed_sqlite()),
            ],
        },
        failing_hop(),
    ])
}

pub(super) fn dropping_kit_with_historical_drop() -> SchemaDeclaration {
    SchemaDeclaration::new(DROPPING_KIT, 2, vec![]).with_migrations(vec![
        Migration { from_version: 0, to_version: 1, operations: vec![] },
        Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![SchemaOperation::DropTable { name: TABLE.to_string() }],
        },
    ])
}

pub(super) fn owner_drops_its_table() -> SchemaDeclaration {
    SchemaDeclaration::new(OWNER_KIT, 2, vec![]).with_migrations(vec![
        Migration { from_version: 0, to_version: 1, operations: vec![] },
        Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![SchemaOperation::DropTable { name: TABLE.to_string() }],
        },
    ])
}

pub(super) fn owner_drops_and_recreates_its_table() -> SchemaDeclaration {
    SchemaDeclaration::new(OWNER_KIT, 2, vec![shared_notes()]).with_migrations(vec![
        Migration { from_version: 0, to_version: 1, operations: vec![] },
        Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![
                SchemaOperation::DropTable { name: TABLE.to_string() },
                SchemaOperation::CreateTable(shared_notes()),
                raw(seed_sqlite()),
            ],
        },
    ])
}

pub(super) fn owner_recreates_then_fails() -> SchemaDeclaration {
    SchemaDeclaration::new(OWNER_KIT, 3, vec![shared_notes()]).with_migrations(vec![
        Migration { from_version: 0, to_version: 1, operations: vec![] },
        Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![
                SchemaOperation::DropTable { name: TABLE.to_string() },
                SchemaOperation::CreateTable(shared_notes()),
                raw(seed_sqlite()),
            ],
        },
        failing_hop(),
    ])
}
