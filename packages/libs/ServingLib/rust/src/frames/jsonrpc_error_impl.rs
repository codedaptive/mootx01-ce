use super::jsonrpc_error::JSONRPCError;

impl JSONRPCError {
    pub fn new(code: i64, message: impl Into<String>) -> Self {
        JSONRPCError { code, message: message.into(), data: None }
    }
}
