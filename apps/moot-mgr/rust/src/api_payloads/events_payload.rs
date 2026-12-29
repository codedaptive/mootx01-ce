//! `EventsPayload`: the non-streaming GET /api/events envelope.

use serde::{Deserialize, Serialize};

use super::event_payload::EventPayload;

/// Envelope for the non-streaming GET /api/events response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventsPayload {
    pub events: Vec<EventPayload>,
}
