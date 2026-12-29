use serving_lib::{JSONRPCHandler, JSONRPCRequest, JSONRPCResponse};

use crate::dispatcher_jsonrpc_handler::DispatcherJSONRPCHandler;

impl JSONRPCHandler for DispatcherJSONRPCHandler<'_> {
    fn handle(&self, request: &JSONRPCRequest) -> Option<JSONRPCResponse> {
        if request.is_notification() {
            eprintln!("aria-mcp: notification: {}", request.method);
            return None;
        }
        Some(self.0.handle(request))
    }
}
