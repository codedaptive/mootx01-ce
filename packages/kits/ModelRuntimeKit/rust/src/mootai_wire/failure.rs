use crate::protocol::WorkerResponse;
use crate::{ModelHost, ModelHostError};
use super::code::code;

pub fn failure(id: u64, model: &str, error: &ModelHostError, host: &ModelHost) -> WorkerResponse {
    let error_code = if host.is_dead(model) { Some("dead".into()) } else { code(model, host) };
    WorkerResponse { error_code, ..WorkerResponse::failure(id, error.to_string()) }
}
