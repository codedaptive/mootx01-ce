use std::sync::Arc;

/// Seconds on a clock that never runs backwards (the breaker's clock). Swift
/// twin: `MootAIChild`'s `uptime`.
pub type MootAIUptime = Arc<dyn Fn() -> f64 + Send + Sync>;
