use super::proxy_error_frame_with_id::proxy_error_frame_with_id;
use super::{proxy_disposition, proxy_request_id, FramePort, FrameSink, ProxyDisposition};

pub fn forward_frame(port: &dyn FramePort, frame: &[u8], sink: &dyn FrameSink) {
    let id = proxy_request_id(frame);
    let message = match port.post_frame(frame) {
        Ok(reply) => match proxy_disposition(reply.status, &reply.body, id.is_some()) {
            ProxyDisposition::Silent => return,
            ProxyDisposition::Relay => {
                sink.write_frame(reply.body.strip_suffix(b"\n").unwrap_or(&reply.body));
                return;
            }
            ProxyDisposition::Error(message) => message,
        },
        Err(error) => format!("proxy: {error}"),
    };
    if let Some(id) = id {
        sink.write_frame(&proxy_error_frame_with_id(&id, &message));
    }
}
