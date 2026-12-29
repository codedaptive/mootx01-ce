use loopback_http::{HTTPRequest, HTTPResponse};

use crate::{host_guard_response, is_first_party_target, origin_guard_response, ServingProfile};

pub fn pre_routing_refusal(request: &HTTPRequest, profile: &ServingProfile) -> Option<HTTPResponse> {
    host_guard_response(request)
        .or_else(|| origin_guard_response(request))
        .or_else(|| is_first_party_target(&request.path, profile).then(HTTPResponse::not_found))
}
