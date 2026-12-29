use super::*;

pub(super) const OWNER_KIT: &str = "NotesOwnerKit";
pub(super) const DROPPING_KIT: &str = "NotesDroppingKit";
pub(super) const TABLE: &str = "shared_notes";

pub(super) const CREATE_SQLITE: &str =
    "CREATE TABLE \"shared_notes\" (\"id\" TEXT NOT NULL, \"note\" TEXT NOT NULL, PRIMARY KEY (\"id\"))";

pub(super) const FAILING_SQLITE: &str = "INSERT INTO \"shared_notes\" (\"no_such_column\") VALUES ('x')";


#[derive(Debug, PartialEq)]
pub(super) struct Registered {
    pub(super) tables: Vec<String>,
    pub(super) owners: BTreeMap<String, String>,
}

pub(super) fn registered(storage: &SqliteStorage) -> Registered {
    let (schema, owners) = storage.registered_schema_for_test();
    Registered {
        tables: schema.as_ref().map_or_else(Vec::new, |s| {
            s.tables.iter().map(|t| format!("{t:?}")).collect()
        }),
        owners,
    }
}

pub(super) fn shared_notes() -> TableDeclaration {
    TableDeclaration::new(
        TABLE,
        vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("note")],
        vec!["id".to_string()],
    )
}

fn shared_notes_text() -> String {
    format!("{:?}", shared_notes())
}

pub(super) fn owner_state() -> Registered {
    Registered {
        tables: vec![shared_notes_text()],
        owners: BTreeMap::from([(TABLE.to_string(), OWNER_KIT.to_string())]),
    }
}

pub(super) fn fresh_storage(tag: &str) -> Scratched<SqliteStorage> {
    let dir = ScratchDir::new(tag);
    let path = dir.file("estate.sqlite");
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
    ))
    .expect("sqlite storage");
    Scratched::new(storage, dir)
}
