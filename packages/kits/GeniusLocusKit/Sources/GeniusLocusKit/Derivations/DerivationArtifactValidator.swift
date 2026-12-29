import Foundation

/// Local immutable result staging and accepted projection. Continuation remains
/// in QueueKit; this store never schedules work or invokes a model.
public typealias DerivationArtifactValidator = @Sendable (
    DerivationResult, [String: Data], DerivationSourceSnapshot
) throws -> Bool
