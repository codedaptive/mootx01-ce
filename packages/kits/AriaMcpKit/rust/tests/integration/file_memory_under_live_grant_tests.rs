// codechi:test rit
use std::collections::BTreeMap;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use locus_kit::adjectives::AdjectiveSensitivity;

use crate::test_support::SelectedV2Session;

#[test]
fn file_memory_under_live_grant() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    session.unlock("secret");
    let mut failures = Vec::new();
    for (marker, sensitivity, expected) in [
        ("grant-omitted-marker", None, AdjectiveSensitivity::Normal),
        ("grant-normal-marker", Some("normal"), AdjectiveSensitivity::Normal),
        ("grant-elevated-marker", Some("elevated"), AdjectiveSensitivity::Elevated),
    ] {
        let mut args = BTreeMap::from([
            ("content".to_owned(), JsonValue::String(marker.to_owned())),
            ("subject".to_owned(), JsonValue::String(marker.to_owned())),
            ("location".to_owned(), JsonValue::String("session/ceiling-tests/checkpoint-30".to_owned())),
        ]);
        if let Some(tier) = sensitivity {
            args.insert("sensitivity".to_owned(), JsonValue::String(tier.to_owned()));
        }
        let reply = session.call("moot_file_memory", &args).expect("filing returns a tool result");
        let data = &reply["structuredContent"]["data"];
        let id = data["memory_id"].as_str().expect("minted memory id");
        assert_eq!(reply["content"][0]["text"], format!("filed memory {id}"), "{marker}");
        assert!(data.get("fetch").is_none(), "{marker}");
        assert!(data["placement"].get("room").is_none(), "{marker}");
        assert_eq!(data.get("sensitivity").and_then(|v| v.as_str()), if sensitivity.is_none() { Some("normal") } else { None }, "{marker}");
        let coord = session.coord.lock().expect("coordinator lock");
        let drawers = coord.all_drawers(&session.default.handle).expect("all drawers");
        let tier = drawers.iter().find(|d| d.content.contains(marker)).map(|d| d.adjective_sensitivity());
        if reply["isError"] != false || tier != Some(expected) {
            failures.push(format!("{marker}: isError={}, stored tier={tier:?}, expected isError=false and {expected:?}; reply={reply}", reply["isError"]));
        }
    }
    assert!(failures.is_empty(), "filing cases failed:\n{}", failures.join("\n"));
}
