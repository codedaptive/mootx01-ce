// The compression strategy a request asks for.

import Foundation

public enum CompressionStrategy: String, Sendable, Codable { case deterministic, learnedPreferred = "learned_preferred", learnedRequired = "learned_required" }
