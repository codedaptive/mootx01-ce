use std::io::Write;

use serving_lib::{dispatch_json_rpc, JSONRPCResponse};

use crate::dispatcher::Dispatcher;
use crate::dispatcher_jsonrpc_handler::DispatcherJSONRPCHandler;

pub(crate) fn handle_frame<W: Write>(frame: &[u8], writer: &mut W, dispatcher: &Dispatcher) {
    if let Some(response) = dispatch_json_rpc(frame, &DispatcherJSONRPCHandler(dispatcher)) {
        write_response(&response, writer);
    }
}

fn write_response<W: Write>(response: &JSONRPCResponse, writer: &mut W) {
    let mut bytes = response.encoded();
    bytes.push(b'\n');
    if let Err(e) = writer.write_all(&bytes) {
        eprintln!("aria-mcp: write error: {e}");
    }
}
