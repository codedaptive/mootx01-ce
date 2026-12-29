// codechi:test rit
use locus_kit::adjectives::AdjectiveSensitivity;
use serde_json::{json, Map};
use crate::community_handler::{FirstPartyRecallExportability, FirstPartyRecallPolicy};
use super::{core_memory::run, super::call_test_support::{with_call, with_call_under}};

#[test]
fn file_memory_requires_content_before_execution() {
    with_call("moot_file_memory", |call| {
        assert_eq!(run(call, &Map::new()), Err("Missing required argument 'content'.".to_owned()));
    });
}

macro_rules! file_memory_records_provider_as_adder {
    ($( $case:ident: $setup:ident ( $( $policy:expr, )* ); )+) => {
        $(#[test]
        fn $case() {
            $setup($( $policy, )* "moot_file_memory", |call| {
                let arguments = json!({"content": "a filed memory", "subject": "filed memory", "location": "field notes"});
                let result = run(call, arguments.as_object().unwrap()).unwrap();
                assert_eq!(result["isError"], false, "{result}");
                let id = result["structuredContent"]["data"]["memory_id"].as_str().unwrap();
                let drawer = call.host.registry.default.store.get_drawer(id).unwrap().unwrap();
                assert_eq!(drawer.added_by, "FirstPartyProvider");
            });
        })+
    };
}

file_memory_records_provider_as_adder! {
    file_memory_records_provider_as_adder_no_grant: with_call();
    file_memory_records_provider_as_adder_narrowed: with_call_under(FirstPartyRecallPolicy::new(AdjectiveSensitivity::Elevated, FirstPartyRecallExportability::ExportableOnly),);
}
