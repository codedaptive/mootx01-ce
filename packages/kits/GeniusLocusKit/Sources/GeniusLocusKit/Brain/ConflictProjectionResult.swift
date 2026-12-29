import Foundation
import LocusKit
import SubstrateML

/// One pass's output: the projected signatures plus the exclusion counts.
public struct ConflictProjectionResult: Sendable {
    public let signatures: [ConflictSignature]
    public let diagnostics: ConflictProjectionDiagnostics
}
