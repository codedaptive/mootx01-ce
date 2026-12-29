// telemetry.rs — Per-estate rollup telemetry for GeniusLocusKit.
//
// DESIGN: OFF-PATH IS FREE
// All emit calls use the `report!` macro from intellectus_lib, which expands to:
//   if Intellectus::is_enabled() { Intellectus::report_sample(expr) }
// When monitoring is disabled (the default), the argument expression is NEVER
// evaluated — cost is a single AtomicBool::load(Acquire) + branch (~1 ns,
// lock-free). Results are byte-identical whether monitoring is on or off.
//
// METRIC NAMESPACE
// All metrics are under `geniuslocus.estate.*` to distinguish these per-estate
// rollups from per-kit metrics emitted by LocusKit, SynapseKit, and CorpusKit.
//
// TIMESTAMPS
// Rust is synchronous; timestamps are produced via
// `std::time::SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs_f64()`.
// It is evaluated only when monitoring is enabled, inside the `report!` argument.

/// Canonical metric names for the `geniuslocus.estate.*` namespace.
/// Adding a new metric here is the only place the name is authored — prevents drift across files.
pub mod metric_names;
mod now_secs;

pub use now_secs::now_secs;

/// Emit a `geniuslocus.estate.*` metric through `Intellectus`.
///
/// This is a convenience wrapper around the `report!` macro. The `tags`
/// parameter is built at the call site so it is NOT inside the macro argument
/// — which is fine because HashMap allocation only happens when monitoring is
/// enabled (the macro guard fires first). Callers that want zero allocation on
/// the disabled path should inline `report!` with a HashMap constructed inside
/// the macro argument.
///
/// All current call sites use this convenience form.
#[macro_export]
macro_rules! glk_emit {
    ($name:expr, $value:expr, $tags:expr) => {
        intellectus_lib::report!({
            intellectus_lib::StatSample::metric(
                $name.to_string(),
                $value,
                $tags,
                $crate::telemetry::now_secs(),
            )
        })
    };
}
