use loopback_http::{HTTPRequest, HTTPResponse};
use serving_lib::ServingHostRoutes;

use super::aria_host_routes::AriaHostRoutes;
use super::control_grants::control_grants;
use super::control_lock::control_lock;
use super::control_unlock::control_unlock;
use super::get_graph_snapshot::get_graph_snapshot;

impl ServingHostRoutes for AriaHostRoutes<'_> {
    fn get(&self, request: &HTTPRequest) -> Option<HTTPResponse> {
        let (status, body) = match request.path.as_str() {
            "/api/graph" => get_graph_snapshot(&self.dispatcher.registry, self.stats_store),
            "/api/lattice" => {
                let snapshot = self.dispatcher.lattice_snapshot();
                (snapshot.status, snapshot.body)
            }
            "/api/admin/estates" => {
                let snapshot = self.dispatcher.admin_estates_snapshot();
                (snapshot.status, snapshot.body)
            }
            "/api/control/grants" => control_grants(self.dispatcher),
            _ => return None,
        };
        Some(HTTPResponse::json(status, body))
    }

    fn post(&self, request: &HTTPRequest) -> Option<HTTPResponse> {
        let (status, body) = match request.path.as_str() {
            "/api/control/unlock" => control_unlock(&request.body, self.dispatcher),
            "/api/control/lock" => control_lock(self.dispatcher),
            _ => return None,
        };
        Some(HTTPResponse::json(status, body))
    }
}
