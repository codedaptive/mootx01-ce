//! `Dispatcher::hosted_estates_listing`: the GET /api/admin/estates listing as
//! a JSON value.

use super::Dispatcher;

impl Dispatcher {
    /// `{"hosted": [...]}`, built from the same entries as
    /// `admin_estates_snapshot`, so its `serde_json::to_vec` is that snapshot's
    /// body. Each duty state is read from the roster at the moment of the call.
    pub fn hosted_estates_listing(&self) -> serde_json::Value {
        serde_json::json!({
            "hosted": crate::read_snapshot::admin_estate_entries::admin_estate_entries(
                &self.registry,
                &self.estate_hosts,
            )
        })
    }
}
