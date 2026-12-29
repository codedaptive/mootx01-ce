import Foundation
import LocusKit
import SubstrateML

/// Why a scanned KGFact did not become a ConflictSignature. Counted per
/// pass and surfaced through the report's `coverage: <projected>/<scanned>`
/// and `unknown_or_invalid: N` lines (M0 §7) — never silently dropped.
public struct ConflictProjectionDiagnostics: Sendable, Equatable {
    /// Facts examined this pass.
    public var scanned: Int = 0
    /// Facts that produced a signature.
    public var projected: Int = 0
    /// Facts whose adjective state is not `.active` (withdrawn, rejected,
    /// superseded, tombstoned, pending, contested). Excluded before
    /// evaluation per M0 §1 — only active standing can prove.
    public var inactive: Int = 0
    /// Facts whose predicate resolves to no registered dimension. These
    /// stay in the lexical hunter's domain (UnknownRule never proves);
    /// they are NOT signatures in v0.1.
    public var unregistered: Int = 0
    /// Facts on a registered dimension whose object failed the rule's
    /// normalizer (ambiguous date, out-of-set enum token, malformed
    /// number). The typed lane refuses to guess: these count toward the
    /// report's `unknown_or_invalid` line.
    public var unparsed: Int = 0

    public init() {}
}
