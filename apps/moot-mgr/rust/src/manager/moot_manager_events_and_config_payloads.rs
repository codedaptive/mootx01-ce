use crate::api_payloads::{ConfigPayload, EventsPayload};

use super::tail_reversed::tail_reversed;
use super::{project_event, ManagerError, MootManager};

impl MootManager {
    /// Build the GET /api/events payload: the most-recent events, newest first.
    pub fn events_payload(&self, limit: usize) -> Result<EventsPayload, ManagerError> {
        let store = self.require_store()?;
        let events = store.query_events(None)?;
        let recent = tail_reversed(events, limit);
        Ok(EventsPayload {
            events: recent.iter().map(project_event).collect(),
        })
    }

    /// Build the GET /api/config payload.
    pub fn config_payload(&self) -> Result<ConfigPayload, ManagerError> {
        let store = self.require_store()?;
        let monitoring_enabled = store.is_monitoring_enabled()?;
        Ok(ConfigPayload {
            monitoring_enabled,
            retention_seconds: self.effective_retention_window_secs(),
            retention_cutoff: persistence_kit::timestamp::format_iso8601_epoch_seconds(self.last_retention_cutoff_epoch),
            topology_default_view: self.topology_default_view.to_string(),
        })
    }
}
