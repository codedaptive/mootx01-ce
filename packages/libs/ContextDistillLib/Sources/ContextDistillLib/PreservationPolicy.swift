// What learned compression keeps when it fails.

import Foundation

public enum PreservationPolicy: String, Sendable, Codable { case bounded, completeSourceOnFailure }
