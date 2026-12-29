use crate::frames::proxy_is_jsonrpc_response;
use super::ProxyDisposition;

pub fn proxy_disposition(status: Option<u16>, body: &[u8], is_request: bool) -> ProxyDisposition {
    let Some(status) = status else {
        return ProxyDisposition::Error("proxy: non-HTTP response".to_string());
    };
    if status == 202 && !is_request {
        return ProxyDisposition::Silent;
    }
    if body.is_empty() {
        return ProxyDisposition::Error(format!("proxy: empty response (HTTP {status})"));
    }
    if (200..300).contains(&status) || (is_request && status != 0 && proxy_is_jsonrpc_response(body)) {
        return ProxyDisposition::Relay;
    }
    ProxyDisposition::Error(format!("proxy: HTTP {status}"))
}
