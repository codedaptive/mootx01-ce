// codechi:test zit
use serving_lib::FirstPartyAuthProtocol as P;

use super::support::provider_examples::jsonrpc_example_bytes;

#[test]
fn provider_jsonrpc_examples_key_order() {
    let examples = jsonrpc_example_bytes();
    assert_eq!(examples.len(), 3);
    for body in &examples {
        let name = String::from_utf8_lossy(body);
        assert_eq!(
            P::top_level_json_keys(body),
            Some(vec!["jsonrpc".into(), "id".into(), "method".into(), "params".into()]),
            "{name}"
        );
    }
}
