use std::collections::BTreeMap;

use crate::frames::JsonValue;

use super::mcp_tool_host::McpToolHost;
use super::supported_protocol_versions::SUPPORTED_PROTOCOL_VERSIONS;

pub fn initialize(host: &dyn McpToolHost, params: Option<&JsonValue>) -> JsonValue {
    let negotiated = params
        .and_then(JsonValue::as_object)
        .and_then(|object| object.get("protocolVersion"))
        .and_then(JsonValue::as_str)
        .filter(|requested| SUPPORTED_PROTOCOL_VERSIONS.contains(requested))
        .unwrap_or(SUPPORTED_PROTOCOL_VERSIONS[0]);
    let mut server_info = BTreeMap::from([
        ("name".to_owned(), JsonValue::String(host.server_name().to_owned())),
        ("version".to_owned(), JsonValue::String(host.server_version().to_owned())),
    ]);
    server_info.extend(host.extra_server_info());
    let mut capabilities = BTreeMap::from([
        ("tools".to_owned(), object([])),
        ("resources".to_owned(), object([("subscribe", false), ("listChanged", false)])),
        ("prompts".to_owned(), object([("listChanged", false)])),
        ("logging".to_owned(), object([])),
    ]);
    capabilities.extend(host.extra_capabilities());
    JsonValue::Object(BTreeMap::from([
        ("protocolVersion".to_owned(), JsonValue::String(negotiated.to_owned())),
        ("capabilities".to_owned(), JsonValue::Object(capabilities)),
        ("serverInfo".to_owned(), JsonValue::Object(server_info)),
    ]))
}

fn object<const N: usize>(flags: [(&str, bool); N]) -> JsonValue {
    JsonValue::Object(flags.into_iter().map(|(key, flag)| (key.to_owned(), JsonValue::Bool(flag))).collect())
}
