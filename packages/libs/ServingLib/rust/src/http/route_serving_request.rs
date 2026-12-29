use std::collections::HashMap;

use loopback_http::{HTTPRequest, HTTPResponse};

use crate::{
    dispatch_json_rpc, json_rpc_http_response, pre_routing_refusal, JSONRPCHandler, ServingHostRoutes, ServingProfile,
};

pub fn route_serving_request(
    request: &HTTPRequest,
    profile: &ServingProfile,
    handler: &dyn JSONRPCHandler,
    host_routes: &dyn ServingHostRoutes,
) -> HTTPResponse {
    if let Some(refusal) = pre_routing_refusal(request, profile) {
        return refusal;
    }
    match request.method.as_str() {
        "GET" => host_routes.get(request).unwrap_or_else(HTTPResponse::not_found),
        "POST" => host_routes
            .post(request)
            .unwrap_or_else(|| json_rpc_http_response(dispatch_json_rpc(&request.body, handler).as_ref())),
        _ => method_not_allowed(),
    }
}

fn method_not_allowed() -> HTTPResponse {
    HTTPResponse::new(
        405,
        HashMap::from([
            ("Content-Type".into(), "application/json".into()),
            ("Allow".into(), "POST".into()),
        ]),
        br#"{"error":"method_not_allowed"}"#.to_vec(),
    )
}
