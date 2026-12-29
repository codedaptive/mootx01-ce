use super::*;
use super::support::{shared_notes, CREATE_SQLITE, DROPPING_KIT, FAILING_SQLITE, OWNER_KIT, TABLE};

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
                SchemaOperation::Custom { sqlite: Some(CREATE_SQLITE.to_string()), postgresql: None },
            ],
        },
        Migration {
            from_version: 2,
            to_version: 3,
            operations: vec![SchemaOperation::Custom {
                sqlite: Some(FAILING_SQLITE.to_string()),
                postgresql: None,
            }],
        },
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
            ],
        },
        Migration {
            from_version: 2,
            to_version: 3,
            operations: vec![SchemaOperation::Custom {
                sqlite: Some(FAILING_SQLITE.to_string()),
                postgresql: None,
            }],
        },
    ])
}
