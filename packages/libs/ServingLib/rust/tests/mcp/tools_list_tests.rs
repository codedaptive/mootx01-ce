// codechi:test zit
use serde_json::json;
use serving_lib::tools_list;

use super::support::{jv, wire, StandInHost};

#[test]
fn tools_list_wraps_the_host_tools() {
    let rows = [
        (vec![], r#"{"tools":[]}"#),
        (
            vec![jv(json!({"name": "a", "description": "d", "inputSchema": {"type": "object"}})), jv(json!({"name": "b"}))],
            r#"{"tools":[{"description":"d","inputSchema":{"type":"object"},"name":"a"},{"name":"b"}]}"#,
        ),
    ];
    for (tools, expected) in rows {
        let mut host = StandInHost::plain();
        host.tools = tools;
        assert_eq!(wire(tools_list(&host)), expected);
    }
}
