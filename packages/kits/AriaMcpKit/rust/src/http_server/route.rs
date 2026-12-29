use super::aria_host_routes::AriaHostRoutes;
use crate::dispatcher_jsonrpc_handler::DispatcherJSONRPCHandler;
use crate::dispatcher::Dispatcher;
use crate::mootx01_serving_profile::mootx01_serving_profile;
use loopback_http::HTTPRequest;
use observer_sink::StatsStore;
use serving_lib::route_serving_request;

pub fn route(request: &HTTPRequest, dispatcher: &Dispatcher, stats_store: Option<&StatsStore>) -> (u16, Vec<u8>) {
    let response = route_serving_request(
        request,
        &mootx01_serving_profile(),
        &DispatcherJSONRPCHandler(dispatcher),
        &AriaHostRoutes { dispatcher, stats_store },
    );
    (response.status, response.body)
}
