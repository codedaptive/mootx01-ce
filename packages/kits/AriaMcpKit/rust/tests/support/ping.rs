//! The JSON-RPC `ping` request with a given id, which both
//! `mcp_number_tokens_tests` halves send with each of the `DOUBLE_IDS`.

pub fn ping(id: &str) -> String { format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"ping"}}"#) }
