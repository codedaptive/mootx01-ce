import Foundation

public enum WorkerExecution: String, Codable, Sendable { case local, deferred, disabled, unavailable, waitingResource }
