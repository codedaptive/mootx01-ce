import Foundation

public enum LocalLifecycleState: String, Codable, Sendable { case foreground, background, inactive, service }
