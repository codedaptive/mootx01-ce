use crate::frames::wire_json_to_string;

pub(crate) fn proxy_error_frame_with_id(id: &str, message: &str) -> Vec<u8> {
    let message = wire_json_to_string(&serde_json::Value::String(message.replace('"', "'")));
    format!("{{\"jsonrpc\":\"2.0\",\"id\":{id},\"error\":{{\"code\":-32603,\"message\":{message}}}}}").into_bytes()
}
