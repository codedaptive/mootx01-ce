//! The double-id requests that both `mcp_number_tokens_tests` halves send, the
//! unit one and the integration one.

/// Requests whose JSON-RPC id is a double: the server echoes the id, so the
/// reply carries a double written by the shipping writer itself.
pub const DOUBLE_IDS: [(&str, &str); 3] = [("0.1", "0.10000000000000001"), ("1.0", "1"), ("1e-5", "1.0000000000000001e-05")];
