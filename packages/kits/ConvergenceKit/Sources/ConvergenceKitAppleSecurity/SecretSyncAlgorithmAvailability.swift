/// The local provider's availability for the one exact SecretSync suite.
///
/// Availability never selects an alternative suite. Callers must reject
/// `.unavailable` instead of negotiating or falling back.
public enum SecretSyncAlgorithmAvailability: Sendable, Equatable {
    case available
    case unavailable
}
