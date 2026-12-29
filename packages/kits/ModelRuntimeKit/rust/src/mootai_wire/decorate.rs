use crate::protocol::WorkerResponse;
use crate::{ModelHost, ModelPlacements};

/// `response` with the placements recorded since the last answer, the free
/// slots and every model's load state. Swift twin: `MootAIWire.decorate`.
pub fn decorate(response: WorkerResponse, host: &ModelHost) -> WorkerResponse {
    let mut decorated = response.carrying_placements(ModelPlacements::shared());
    decorated.slots = Some(host.lanes.free());
    decorated.load_state = Some(host.load_states());
    decorated
}
