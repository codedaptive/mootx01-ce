// DerivedRebuildSpanToken.swift
//
// The receipt of one open derived-rebuild span.

import ConvergenceKit
import CorpusKit
import CorpusKitProviders
import FactExtractionKit
import LatticeLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateML
import SubstrateTypes
import SynapseKit

/// The receipt of one open derived-rebuild span
/// (`GeniusLocusKit.openDerivedRebuildSpan`), presented to close it. It
/// carries the estate's span generation, so a close from a run that outlived
/// an estate close is ignored rather than taking a count from a span opened
/// after the reopen.
struct DerivedRebuildSpanToken: Sendable, Equatable {
    /// The estate's span generation when the span opened.
    let generation: UInt64
}
