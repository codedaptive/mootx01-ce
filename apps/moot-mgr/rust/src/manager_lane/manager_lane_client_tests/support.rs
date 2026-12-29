// The fakes and scripted replies the `manager_lane_client_tests` pieces share.

pub(super) use std::sync::{Arc, Mutex};
pub(super) use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
pub(super) use crate::manager_lane::manager_lane_client::ManagerLaneClient;
pub(super) use crate::manager_lane::manager_lane_error::ManagerLaneError;
use crate::manager_lane::manager_lane_http_request::ManagerLaneHttpRequest;
use crate::manager_lane::manager_lane_http_response::ManagerLaneHttpResponse;
pub(super) use crate::manager_lane::manager_lane_outcome::ManagerLaneOutcome;
use crate::manager_lane::manager_lane_transport::ManagerLaneTransport;
pub(super) use crate::manager_lane::manager_lane_transport_error::ManagerLaneTransportError;

struct FakeLane {
    paths: Arc<Mutex<Vec<String>>>,
    status: u16,
    body: &'static [u8],
    too_large: bool,
}
impl ManagerLaneTransport for FakeLane {
    fn send(&self, request: &ManagerLaneHttpRequest) -> Result<ManagerLaneHttpResponse, ManagerLaneTransportError> {
        self.paths.lock().unwrap().push(request.path.clone());
        if self.too_large { return Err(ManagerLaneTransportError::TooLarge); }
        Ok(ManagerLaneHttpResponse { status: self.status, headers: vec![], body: self.body.to_vec() })
    }
}
pub(super) fn client(paths: Arc<Mutex<Vec<String>>>, reads: Arc<AtomicUsize>, derives: Arc<AtomicUsize>, status: u16, body: &'static [u8], too_large: bool, port: Option<u16>) -> ManagerLaneClient {
    ManagerLaneClient::new(
        Box::new(move || { reads.fetch_add(1, Ordering::SeqCst); port }),
        Box::new(FakeLane { paths, status, body, too_large }),
        Box::new(move |_, _, _| { derives.fetch_add(1, Ordering::SeqCst); Some([42; 32]) }),
        Box::new(|count| vec![7; count]),
    )
}

pub(super) type Requests = Arc<Mutex<Vec<(String, Vec<(String, String)>, Vec<u8>)>>>;
pub(super) struct ScriptedLane {
    pub(super) requests: Requests,
    pub(super) replies: Arc<Mutex<std::collections::VecDeque<Result<ManagerLaneHttpResponse, ManagerLaneTransportError>>>>,
}
impl ManagerLaneTransport for ScriptedLane {
    fn send(&self, request: &ManagerLaneHttpRequest) -> Result<ManagerLaneHttpResponse, ManagerLaneTransportError> {
        self.requests.lock().unwrap().push((request.path.clone(), request.headers.clone(), request.body.clone()));
        self.replies.lock().unwrap().pop_front().unwrap()
    }
}
pub(super) fn scripted_response(status: u16, body: &'static [u8], retry: Option<&str>) -> Result<ManagerLaneHttpResponse, ManagerLaneTransportError> {
    Ok(ManagerLaneHttpResponse { status, body: body.to_vec(), headers: retry.map(|s| vec![("Retry-After".into(), s.into())]).unwrap_or_default() })
}
pub(super) fn start() -> Result<ManagerLaneHttpResponse, ManagerLaneTransportError> {
    scripted_response(200, br#"{"exchange":"exchange-1","serverFirst":"r=BwcHBwcHBwcHBwcHBwcHBwcHserver,s=BwcHBwcHBwcHBwcHBwcHBw==,i=600000"}"#, None)
}
pub(super) fn finish() -> Result<ManagerLaneHttpResponse, ManagerLaneTransportError> {
    scripted_response(200, br#"{"serverFinal":"v=tM7tjmAxDTZJ8ioX/i3WC6WXYCxAXg+F75ro9FsKH1E=","token":"session-1"}"#, None)
}
pub(super) fn finish_second() -> Result<ManagerLaneHttpResponse, ManagerLaneTransportError> {
    scripted_response(200, br#"{"serverFinal":"v=tM7tjmAxDTZJ8ioX/i3WC6WXYCxAXg+F75ro9FsKH1E=","token":"session-2"}"#, None)
}
pub(super) fn ping() -> Result<ManagerLaneHttpResponse, ManagerLaneTransportError> {
    scripted_response(200, br#"{"jsonrpc":"2.0","id":1,"result":{}}"#, None)
}
pub(super) fn scripted_client(replies: Vec<Result<ManagerLaneHttpResponse, ManagerLaneTransportError>>, requests: Requests) -> ManagerLaneClient {
    ManagerLaneClient::new(Box::new(|| Some(12345)), Box::new(ScriptedLane { requests, replies: Arc::new(Mutex::new(replies.into())) }), Box::new(|_, _, _| Some([42; 32])), Box::new(|n| vec![7; n]))
}
