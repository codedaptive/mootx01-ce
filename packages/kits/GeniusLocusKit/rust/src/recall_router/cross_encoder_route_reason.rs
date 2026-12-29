// CROSS_ENCODER_ROUTE_REASON: the diagnostic code Route 1 writes into its directive.

/// Diagnostic code Route 1 writes into its directive; the stage echoes it in
/// the recall report so a reader can tell a routed rerank from one an operation
/// asked for.
pub const CROSS_ENCODER_ROUTE_REASON: &str = "route:cross_encoder_routing";
