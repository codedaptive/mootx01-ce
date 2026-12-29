use crate::{JSONRPCRequest, JSONRPCResponse};

pub trait JSONRPCHandler: Send + Sync {
    fn handle(&self, request: &JSONRPCRequest) -> Option<JSONRPCResponse>;
}
