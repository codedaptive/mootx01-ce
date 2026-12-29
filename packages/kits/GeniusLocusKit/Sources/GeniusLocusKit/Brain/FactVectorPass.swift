import Foundation
import MootProductIdentity
import CorpusKit
import LocusKit
import OSLog
import SubstrateKernel
import SubstrateTypes
import SynapseKit

/// One detached import-tail fact pass (`GeniusLocusKit.factVectorPasses`,
/// started by Intake/GeniusLocusKit+payOwedFactVectorsDetached.swift `payOwedFactVectorsDetached`).
struct FactVectorPass: Sendable {
    /// Names this run; a finishing run touches its entry only while the
    /// entry still carries this serial.
    let serial: UInt64
    /// The derived-rebuild span the pass opened, closed when it finishes.
    let span: DerivedRebuildSpanToken
    /// The detached task; awaiting its `value` waits for the run to finish.
    let task: Task<Void, Never>
    /// Another import tail asked for a pass while this one ran: walk the
    /// debt once more before finishing.
    var rerun: Bool
}
