import FactExtractionKit
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit

/// What one re-projection pass did. Every stored fact whose canonical value
/// carries a template payload is counted exactly once.
public struct TemplateFactReprojectionReport: Sendable, Equatable {
    /// Canonical rows carrying a template payload.
    public var examined = 0
    /// Facts whose triple, search projection or canonical value changed.
    public var rewritten = 0
    /// Rewritten facts whose stored payload fields were v3 names, converted
    /// to v4 fields in the same rewrite (a subset of `rewritten`).
    public var converted = 0
    /// Facts already carrying the installed library's projection.
    public var unchanged = 0
    /// Facts whose template the installed library does not have; left unchanged.
    public var missingTemplate = 0
    /// Facts whose stored fields project to no subject or object under the
    /// installed library; left unchanged.
    public var unprojectable = 0
    /// Canonical rows whose `kg_facts` row is gone; left unchanged.
    public var missingFact = 0
    /// Facts whose derivation result is not accepted in this estate (rows a
    /// peer synced ahead of their result); left unchanged until it is.
    public var awaitingAcceptance = 0
    public init() {}
}
