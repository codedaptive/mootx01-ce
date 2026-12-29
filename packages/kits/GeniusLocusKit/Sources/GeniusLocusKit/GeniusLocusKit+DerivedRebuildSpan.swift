// GeniusLocusKit+DerivedRebuildSpan.swift
//
// Derived-rebuild spans: their generations, open, close and the active flag.
// Part of the GeniusLocusKit actor; its stored state is in GeniusLocusKit.swift.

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

extension GeniusLocusKit {

    /// True while any derived-state rebuild span is open for `handle`.
    public func derivedRebuildActive(for handle: EstateHandle) -> Bool {
        (derivedRebuildDepth[handle] ?? 0) > 0
    }

    /// Assign `handle` a fresh span generation. Called by `open` once the
    /// estate is registered, so a generation from before the open (a span
    /// opened by a run that outlived the last close) never matches a token
    /// the new open issues.
    package func assignDerivedRebuildGeneration(_ handle: EstateHandle) {
        derivedRebuildGenerationSerial &+= 1
        derivedRebuildGenerations[handle] = derivedRebuildGenerationSerial
    }

    /// Open a derived-rebuild span (internal; called by the reindexMissing
    /// and reindexCorpus entry points and the import-tail fact pass). Returns
    /// the token its close must present: it carries the estate's span
    /// generation, assigned by `open` and dropped by `close`, so every span
    /// opened during one open of the estate carries the same generation and
    /// a span opened after a reopen carries a new one. On a handle that is
    /// not open (a run that reached here after `close`) no span opens and no
    /// generation is created: the token carries generation 0, which no open
    /// assigns, so no later close can match it.
    internal func openDerivedRebuildSpan(_ handle: EstateHandle) -> DerivedRebuildSpanToken {
        guard let generation = derivedRebuildGenerations[handle] else {
            return DerivedRebuildSpanToken(generation: 0)
        }
        derivedRebuildDepth[handle, default: 0] += 1
        return DerivedRebuildSpanToken(generation: generation)
    }

    /// Close a derived-rebuild span opened by `openDerivedRebuildSpan`. A
    /// token from an earlier open of the estate is ignored: `close` drops the
    /// depth and the generation, so a background run that outlives a close
    /// (the drawer backfill of `reindexMissingDeferred`) presents a token
    /// the estate no longer honours, and after a reopen it cannot take a
    /// count from the span of the new open's run. The depth saturates at 0
    /// so a token closed twice cannot hide the next open. Closing the last
    /// span clears the progress report.
    internal func closeDerivedRebuildSpan(_ handle: EstateHandle, _ token: DerivedRebuildSpanToken) {
        guard derivedRebuildGenerations[handle] == token.generation else { return }
        let depth = max(0, (derivedRebuildDepth[handle] ?? 0) - 1)
        if depth == 0 {
            derivedRebuildDepth[handle] = nil
            rebuildProgressBoxes[handle]?.clearLatest()
        } else {
            derivedRebuildDepth[handle] = depth
        }
    }
}
