use crate::common::ScratchDir;
use crate::persistencekit_program_support::run;
use serde_json::json;

#[test]
fn persistencekit_program_transact_values() {
    let scratch = ScratchDir::new("pk_program_values");
    let path = scratch.file("store.sqlite");
    persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default()).unwrap().unwrap().execute_batch(
        "CREATE TABLE items (id INTEGER PRIMARY KEY, amount REAL, label TEXT, optional TEXT, data BLOB)"
    ).unwrap();
    let (code, answer) = run(json!({"op":"transact","path":path,"statements":[
        {"sql":"INSERT INTO items VALUES (?1,?2,?3,?4,?5)","params":[1,1.5,"first",null,{"blob":"00ABff"}]},
        {"sql":"INSERT INTO items VALUES (?1,?2,?3,?4,?5)","params":[2,2.25,"second",null,{"blob":"10"}]},
        {"sql":"SELECT * FROM items ORDER BY id"}
    ]}));
    assert_eq!(code, 0, "{answer}");
    assert_eq!(answer, json!({"result":{"statements":[{"changes":1},{"changes":1},{"rows":[
        {"id":1,"amount":1.5,"label":"first","optional":null,"data":{"blob":"00abff"}},
        {"id":2,"amount":2.25,"label":"second","optional":null,"data":{"blob":"10"}}
    ]}]}}));
}

#[test]
fn persistencekit_program_transact_rolls_back() {
    let scratch = ScratchDir::new("pk_program_rollback");
    let path = scratch.file("store.sqlite");
    persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default()).unwrap().unwrap().execute_batch("CREATE TABLE items (id INTEGER UNIQUE)").unwrap();
    let (code, answer) = run(json!({"op":"transact","path":path,"statements":[
        {"sql":"INSERT INTO items VALUES (?)","params":[1]},
        {"sql":"INSERT INTO items VALUES (?)","params":[1]}
    ]}));
    assert_eq!(code, 1);
    assert_eq!(answer["error"]["case"], "DuplicateKey");
    let (code, answer) = run(json!({"op":"transact","path":path,"statements":[{"sql":"SELECT id FROM items"}]}));
    assert_eq!(code, 0);
    assert_eq!(answer, json!({"result":{"statements":[{"rows":[]}]}}));
}

#[test]
fn persistencekit_program_transact_refuses_boolean_param() {
    let scratch = ScratchDir::new("pk_program_bool");
    let (code, answer) = run(json!({"op":"transact","path":scratch.file("store.sqlite"),"statements":[
        {"sql":"SELECT ?","params":[true]}
    ]}));
    assert_eq!(code, 1);
    assert_eq!(answer["error"]["case"], "InvalidQuery");
}

#[test]
fn persistencekit_program_transact_refuses_unencodable_result() {
    let scratch = ScratchDir::new("pk_program_unencodable");
    let path = scratch.file("store.sqlite");
    persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default()).unwrap().unwrap().execute_batch("CREATE TABLE items (id INTEGER)").unwrap();
    let duplicate = "transact: result column \"a\" appears more than once";
    let cases = [
        (json!([{"sql":"SELECT 1 AS a, 2 AS a"}]), duplicate),
        (json!([{"sql":"SELECT 1e999 AS x"}]), "transact: result column \"x\" holds a non-finite REAL"),
        (json!([{"sql":"INSERT INTO items VALUES (?)","params":[1]}, {"sql":"SELECT 1 AS a, 2 AS a"}]), duplicate),
    ];
    for (statements, detail) in cases {
        let (code, answer) = run(json!({"op":"transact","path":path,"statements":statements}));
        assert_eq!(code, 1, "{statements}: {answer}");
        assert_eq!(answer["error"]["case"], "InvalidQuery", "{statements}: {answer}");
        assert!(answer["error"]["message"].as_str().unwrap().contains(detail), "{statements}: {answer}");
    }
    let (code, answer) = run(json!({"op":"transact","path":path,"statements":[{"sql":"SELECT id FROM items"}]}));
    assert_eq!(code, 0);
    assert_eq!(answer, json!({"result":{"statements":[{"rows":[]}]}}));
}
