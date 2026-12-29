//! `HttpReadApi::route`: a gated request to its route's reply.

use super::http_request::HttpRequest;
use super::not_found::not_found;
use super::query_value::query_value;
use super::server::HttpReadApi;
use super::unix_now_secs::unix_now_secs;
use super::{err_string, merge_admin_sections};
use crate::api_payloads::EstatesPayload;

impl HttpReadApi {
    /// Route a parsed request to a (status, content-type, body). Called only for
    /// requests that passed `request_gate`.
    pub(super) fn route(&self, request: &HttpRequest) -> (u16, String, Vec<u8>) {
        // Read-plane payloads are stamped with `wall_now`, the Unix time read here
        // at the HTTP boundary. `uptime` is that time minus the host's start
        // instant, floored at zero. Engines take an explicit `now`; this projection
        // is where the read plane reads the wall clock.
        let wall_now = unix_now_secs();
        let uptime = (wall_now - self.start_instant_epoch).max(0.0) as i64;

        match (request.method.as_str(), request.path.as_str()) {
            ("GET", "/api/server") => self.json_response(|m| {
                m.server_payload(wall_now, uptime).map_err(err_string)
            }),
            ("GET", "/api/estates") => {
                // Keep event-derived rollups and union local and daemon admin rows.
                // Local order is retained, then daemon-only rows follow in daemon
                // order. Whole daemon entries win ASCII-case-insensitive UUID
                // collisions so live mount, backend and duty states reach the view.
                let base = self.manager.lock().unwrap().estates_payload();
                match base {
                    Ok(base) => {
                        let admin_section = self.admin.lock().unwrap().payload();
                        let merged = EstatesPayload {
                            estates: base.estates,
                            admin: merge_admin_sections(Some(&admin_section), base.admin.as_ref()),
                        };
                        self.encode_ok(&merged)
                    }
                    Err(e) => self.internal_error(&err_string(e)),
                }
            }
            ("GET", "/api/config") => {
                self.json_response(|m| m.config_payload().map_err(err_string))
            }
            ("GET", "/api/topology/estates") => self.topology_estates_response(),
            ("GET", "/api/graph") => {
                let estate = query_value("estate", &request.query);
                match query_value("level", &request.query).as_deref() {
                    None | Some("full") => self.json_response(|m| {
                        m.graph_payload(wall_now, estate.as_deref()).map_err(err_string)
                    }),
                    Some(level) => self.topology_level_response(
                        level, query_value("focus", &request.query).as_deref(), estate.as_deref()),
                }
            }
            ("GET", "/api/events") => {
                self.json_response(|m| m.events_payload(100).map_err(err_string))
            }
            // GET /api/lexicon — ARIA grammar vocabulary + LatticeLib metadata.
            // Built from aria-lexicon-lib compile-time enums and lattice-lib runtime
            // state; infallible (no store I/O).
            ("GET", "/api/lexicon") => {
                let payload = self.manager.lock().unwrap().lexicon_payload();
                self.encode_ok(&payload)
            }
            // GET /api/lattice — lattice address snapshot.
            // Delegates to MootManager::lattice_payload, which proxies the daemon's
            // /api/lattice endpoint and returns live addresses with pending:false on
            // success. The degraded state (pending:true, addresses:[]) is the fallback
            // on connection, HTTP, or decode failure.
            ("GET", "/api/lattice") => {
                let payload = self.manager.lock().unwrap().lattice_payload();
                self.encode_ok(&payload)
            }
            ("POST", path) if path.starts_with("/api/control/") => self.handle_control(request),
            ("GET", "/api/lane") => self.lane_connection_response(),
            ("GET", path) => {
                // Static-asset allow-list (fixed map — no directory traversal).
                match crate::static_assets::asset_for(path) {
                    Some(asset) => (200, asset.content_type.to_string(), asset.body.into_bytes()),
                    None => not_found(),
                }
            }
            _ => not_found(),
        }
    }
}
