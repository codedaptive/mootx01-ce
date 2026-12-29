use std::io::Write;
use std::process::{Command, Stdio};
use serde_json::{json, Value};

pub(crate) fn run_raw(request: &str) -> (i32, Value) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_persistencekit"))
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(request.as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    (output.status.code().unwrap(), serde_json::from_slice(&output.stdout).unwrap())
}

pub(crate) fn run(request: Value) -> (i32, Value) {
    run_raw(&request.to_string())
}

pub(crate) fn ladder(fail: bool) -> Value {
    let table = json!({"name":"items", "columns":[{"name":"id","type":"int"}], "primary_key":["id"]});
    let second = if fail {
        json!({"op":"custom", "sqlite":"INSERT INTO missing_table VALUES (1)"})
    } else {
        json!({"op":"add_column", "table":"items", "column":{"name":"label","type":"text","nullable":1}})
    };
    json!({"kit_id":"TestKit", "version":2, "migrations":[
        {"from_version":0,"to_version":1,"operations":[{"op":"create_table","table":table}]},
        {"from_version":1,"to_version":2,"operations":[second]}
    ]})
}

pub(crate) fn ledger(path: &str) -> i64 {
    persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default()).unwrap().unwrap().query_row(
        "SELECT version FROM _storagekit_migrations WHERE kit_id = 'TestKit'", [], |row| row.get(0)
    ).unwrap()
}
