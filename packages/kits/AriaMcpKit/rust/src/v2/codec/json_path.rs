/// The wire form of an argument-error path: JSONPath, as
/// ARIA_MCP_INTERFACE.md § 16.1 (Error boundary) sets for both ports. A site may name
/// the argument bare (`now`, `signal.scope`, `entries[0].tags`) or already as
/// JSONPath; this renders it once (it gives `|`, a leading `$` and
/// `arguments` meaning, so a caller-named member is rendered first by
/// [`json_path_member`](fn@super::json_path_member)): `$` for the arguments object (`arguments`
/// or empty), `$.<path>` otherwise, and a mutually exclusive group (`a|b`) as
/// the RFC 9535 union `$['a','b']`. A path with a leading `$` is kept, so the
/// function is idempotent.
pub fn json_path(path: &str) -> String {
    if path.is_empty() || path == "arguments" {
        return "$".to_owned();
    }
    if path.starts_with('$') {
        return path.to_owned();
    }
    if path.contains('|') {
        let members: Vec<String> = path.split('|').map(|member| format!("'{member}'")).collect();
        return format!("$[{}]", members.join(","));
    }
    format!("$.{path}")
}
