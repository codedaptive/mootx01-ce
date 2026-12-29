import Foundation

public enum ProviderUpgradeState: String, Codable, Sendable { case pending, accepted, rejected, stale }
