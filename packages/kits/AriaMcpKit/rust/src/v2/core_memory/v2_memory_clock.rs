/// Request time is injected.  The operation must not substitute wall time for
/// an estate/authorization/ledger decision made during the same request.
pub trait V2MemoryClock: Send + Sync {
    fn now_millis(&self) -> i64;
}
