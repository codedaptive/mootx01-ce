import Foundation

public typealias FactCoverageResolver = @Sendable (FactQuery) async throws -> FactCoverage
