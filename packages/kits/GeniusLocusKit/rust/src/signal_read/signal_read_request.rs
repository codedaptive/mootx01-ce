// signal_read/signal_read_request.rs — SignalReadRequest, one stored-signal read.

use super::SignalSelector;
use locus_kit::filter::Filter;

#[derive(Debug, Clone)]
pub struct SignalReadRequest {
    pub query: String, pub signal: SignalSelector, pub mode: String,
    pub filter: Filter, pub limit: usize, pub budget: Option<usize>,
}
