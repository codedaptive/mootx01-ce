import Foundation

/// Values sampled by the application at a model boundary. These describe
/// permission to run locally, not provider qualification or estate debt.
public enum LocalThermalState: String, Codable, Sendable { case nominal, fair, serious, critical, unknown }
