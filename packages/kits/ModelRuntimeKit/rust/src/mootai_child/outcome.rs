use crate::protocol::WorkerResponse;

pub(super) enum Outcome {
    Answered(WorkerResponse),
    Died(String, Option<bool>),
    ProtocolFault(String),
}
