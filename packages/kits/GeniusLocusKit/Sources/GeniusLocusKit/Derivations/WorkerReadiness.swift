import Foundation

public enum WorkerReadiness: String, Codable, Sendable, Equatable { case ready, lazyReady, sleeping, unavailable }
