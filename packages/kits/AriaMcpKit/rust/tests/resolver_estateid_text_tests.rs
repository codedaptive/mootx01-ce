// codechi:test rit
use crate::test_support;

use std::collections::BTreeMap;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::{JSONRPCError, JsonValue};
use test_support::SelectedV2Session;

// Baseline PASS CHARACTERIZATION: the Rust resolver already has the contracted text.
#[test]
fn wrong_typed_estate_id_uses_resolver_text() {
    let registry = EstateRegistry::new_inmemory_bare();
    let session = SelectedV2Session::new_with_memory_enabled(EstateRegistry::new_inmemory_bare());
    let vectors = [
        JsonValue::Integer(42),
        JsonValue::Bool(true),
        JsonValue::Object(BTreeMap::new()),
        JsonValue::Array(Vec::new()),
        JsonValue::Null,
    ];

    for value in vectors {
        let args = BTreeMap::from([
            ("command".to_owned(), JsonValue::String("view".to_owned())),
            ("path".to_owned(), JsonValue::String("/memories".to_owned())),
            ("estateID".to_owned(), value.clone()),
        ]);
        let assert_refusal = |error: JSONRPCError, route: &str| {
            assert_eq!(error.code, -32602, "{route}: {value:?}");
            assert_eq!(
                error.message,
                "estateID must be a UUID string; omit it to use the default estate",
                "{route}: {value:?}",
            );
            assert!(error.data.is_none(), "{route}: {value:?}: unexpected error data");
        };

        // Shipped tools/call admission, with the memory adapter explicitly enabled.
        assert_refusal(
            session.call("memory", &args).expect_err("memory must refuse a present non-string estateID"),
            "shipped memory dispatcher",
        );
        // Independent resolver guards, not substitutes for the shipped call above.
        assert_refusal(
            registry.resolve_direct(&args).err().expect("direct resolver must refuse"),
            "direct resolver",
        );
        assert_refusal(
            registry.resolve(&args, "estateID").err().expect("any-registered resolver must refuse"),
            "any-registered resolver",
        );
    }
}
