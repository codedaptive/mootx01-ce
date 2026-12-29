/// Durable progress of normal public engine initialization. Disabling an engine
/// does not retract the fact that its side schema and resumable queue exist.
public enum CorpusSyncEngineInitializationState: String, Sendable, Equatable {
    case initializationIntent
    case initialized
}
