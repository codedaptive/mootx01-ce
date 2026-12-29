use super::lane_http_response::LaneHttpResponse;
use super::manager_lane_router::ManagerLaneRouter;
use super::manager_lane_scope::ManagerLaneScope;
use serde_json::Value;
use serving_lib::{JSONRPCRequest, JsonValue};

impl ManagerLaneRouter {
    pub(super) fn rpc(&self, body: &[u8]) -> LaneHttpResponse {
        let Some(request) = serde_json::from_slice::<Value>(body)
            .ok()
            .filter(|value| JsonValue::try_from(value.clone()).is_ok_and(|v| JSONRPCRequest::decode(&v).is_some()))
        else {
            return LaneHttpResponse::error(400, "bad_request");
        };
        if !ManagerLaneScope::admits(&request, |name| self.backend.is_community_tool(name)) {
            return LaneHttpResponse::error(403, "not_in_scope");
        }
        let Some(response) = self.backend.handle(request) else { return LaneHttpResponse::empty(202) };
        LaneHttpResponse::json(200, response.encoded())
    }
}
