// brain/scheduler/api/signal_route_outcome.rs — the outcome of routing one emission.

/// Outcome of routing one `SignalEmission`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignalRouteOutcome {
    Routed { verb: String },
    RoutedButVerbStubbed { verb: String },
    DiagnosticRecorded,
    RouteFailed { verb: String, reason: String },
}
