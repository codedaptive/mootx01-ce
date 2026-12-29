use crate::common::ScratchDir;
use crate::persistencekit_program_support::{ladder, ledger, run};
use serde_json::json;

#[test]
fn persistencekit_program_migrate_ladder() {
    for (name, fail, seed, version) in [
        ("new-store", false, false, 2),
        ("new-store-failing-hop", true, false, 2),
        ("left-at-one", true, true, 1),
    ] {
        let scratch = ScratchDir::new("pk_program_migrate");
        let path = scratch.file("store.sqlite");
        if seed {
            let schema = json!({"kit_id":"TestKit","version":1,"migrations":[ladder(false)["migrations"][0].clone()]});
            let (code, answer) = run(json!({"op":"migrate","path":path,"schema":schema}));
            assert_eq!(code, 0, "{name}: {answer}");
            assert_eq!(answer, json!({"result":{"kit_id":"TestKit","version":1}}), "{name}");
        }
        let (code, answer) = run(json!({"op":"migrate","path":path,"schema":ladder(fail)}));
        if seed {
            assert_eq!(code, 1, "{name}: {answer}");
            assert_eq!(answer["error"]["case"], "FrozenSchemaRequiresMigration", "{name}");
            assert_eq!(answer["error"]["version"], 1, "{name}");
        } else {
            assert_eq!(code, 0, "{name}: {answer}");
            assert_eq!(answer, json!({"result":{"kit_id":"TestKit","version":2}}), "{name}");
        }
        assert_eq!(ledger(&path), version, "{name}");
    }
}

#[test]
fn persistencekit_program_migrate_decodes_schema() {
    let scratch = ScratchDir::new("pk_program_schema");
    let path = scratch.file("store.sqlite");
    let table = json!({
        "name":"events", "columns":[
            {"name":"id","type":"int"},
            {"name":"flags","type":"bitmap","default":{"bitmap":0}},
            {"name":"created","type":"hlc","role":"created_hlc"},
            {"name":"label","type":"text"}
        ], "primary_key":["id"], "append_only":1,
        "generated_columns":[{"name":"low_bit","type":"int","expression":{"bit_and":[{"column":"flags"},{"literal":1}]}}]
    });
    let schema = json!({"kit_id":"TestKit", "version":1, "tables":[table],
        "indices":[{"name":"events_label","table":"events","columns":["label"],"unique":1,"collation":"byte_order"}]});
    let (code, answer) = run(json!({"op":"migrate","path":path,"schema":schema}));
    assert_eq!(code, 0, "{answer}");
    assert_eq!(answer, json!({"result":{"kit_id":"TestKit","version":1}}));
    let db = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default()).unwrap().unwrap();
    let count: i64 = db.query_row("SELECT count(*) FROM pragma_table_xinfo('events') WHERE name = 'low_bit' AND hidden != 0", [], |r| r.get(0)).unwrap();
    assert_eq!(count, 1);
    let unique: i64 = db.query_row("SELECT \"unique\" FROM pragma_index_list('events') WHERE name = 'events_label'", [], |r| r.get(0)).unwrap();
    assert_eq!(unique, 1);
}

#[test]
fn persistencekit_program_migrate_refuses_boolean_flag() {
    let scratch = ScratchDir::new("pk_program_flag");
    let path = scratch.file("store.sqlite");
    let schema = json!({"kit_id":"TestKit","version":1,"tables":[{
        "name":"events","columns":[{"name":"id","type":"int"}],"primary_key":["id"],"append_only":true
    }]});
    let (code, answer) = run(json!({"op":"migrate","path":path,"schema":schema}));
    assert_eq!(code, 1);
    assert_eq!(answer["error"]["case"], "InvalidQuery");
}
