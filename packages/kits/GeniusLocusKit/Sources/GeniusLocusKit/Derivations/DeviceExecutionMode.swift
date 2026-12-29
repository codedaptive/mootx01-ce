import Foundation

public enum DeviceExecutionMode: String, Codable, Sendable, Equatable { case auto, local, deferToPartner = "defer" }
