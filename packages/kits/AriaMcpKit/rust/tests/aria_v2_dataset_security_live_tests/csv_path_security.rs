// codechi:test rit
use std::{collections::BTreeMap, fs};

use crate::scratch::ScratchDir;
use crate::test_support::SelectedV2Session;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;

use super::support::args;

fn call_csv(session: &SelectedV2Session, path: &str) -> serde_json::Value {
    session.call("moot_file_dataset", &args![
        "name" => "path-security",
        "location" => "lab/path-security",
        "csv_path" => path,
    ]).expect("selected-v2 file_dataset must return an envelope")
}

#[test]
fn selected_dataset_refuses_a_real_file_outside_the_import_root() {
    let csv = std::path::Path::new("/etc/hosts");
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let before = session.coord.lock().unwrap().all_drawers(&session.default.handle)
        .expect("baseline drawers").len();

    let result = call_csv(&session, csv.to_str().unwrap());
    assert_eq!(result["isError"], serde_json::json!(true),
        "outside-root file must be refused by the public v2 door: {result:?}");
    assert_eq!(result["structuredContent"]["error"]["code"], "mobility_unavailable",
        "outside-root refusal must use the selected-v2 mobility error: {result:?}");
    let after = session.coord.lock().unwrap().all_drawers(&session.default.handle)
        .expect("post-refusal drawers").len();
    assert_eq!(after, before,
        "outside-root file refusal must create zero dataset-handle writes: {result:?}");
}

#[test]
fn selected_dataset_discloses_only_the_csv_basename() {
    // The import root is std::env::home_dir() (dataset_tools.rs, resolve_csv_path).
    // The scratch folder is made under the same call, so it is inside the import
    // root on every platform, including a Unix run with HOME unset.
    let root = std::env::home_dir().expect("the platform home directory defines the dataset import root");
    fs::create_dir_all(&root).expect("authorized test scratch root");
    let folder = ScratchDir::new_in(&root, "aria-v2-basename");
    let csv = folder.join("fruits.csv");
    fs::write(&csv, b"name,score\napple,1\nbanana,2\n").unwrap();
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());

    let result = call_csv(&session, csv.to_str().unwrap());
    assert_eq!(result["isError"], serde_json::json!(false), "valid in-root CSV must file: {result:?}");
    // The write reply names no source (R-370); the stored handle records the
    // source as the basename only.
    assert!(result["structuredContent"]["data"].get("source").is_none(), "{result:?}");
    let handle_id = result["structuredContent"]["data"]["handle_memory_id"].as_str()
        .expect("the reply names the minted handle").to_lowercase();
    let handle = session.coord.lock().unwrap().all_drawers(&session.default.handle)
        .expect("stored drawers").into_iter()
        .find(|drawer| drawer.id.to_lowercase() == handle_id)
        .expect("the dataset handle is stored");
    let stored = locus_kit::dataset_handle::DatasetHandleContent::decode(&handle.content)
        .expect("the handle content decodes");
    assert_eq!(stored.source_description, "csv:fruits.csv");
    let canonical = fs::canonicalize(&csv).expect("the filed CSV resolves");
    let text = result.to_string();
    for path in [csv.as_path(), canonical.as_path()] {
        // Match the path as JSON writes it: on Windows each separator is escaped.
        let written = serde_json::Value::from(path.to_str().unwrap()).to_string();
        assert!(!text.contains(written.trim_matches('"')),
            "the public result must not disclose the filesystem path {path:?}: {result:?}");
    }
}
