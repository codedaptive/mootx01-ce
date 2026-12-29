import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    // MARK: - Kind mapping

    /// Maps the Brain layer's `GeniusLocusKit.ProposalKind` (routing-queue
    /// labels used by standing signals and NeuronKit) to the substrate's
    /// `LocusKit.ProposalKind` (cookbook §2.4 bitmap axis). The two
    /// vocabularies operate at different altitudes; this function is the
    /// single translation point between them.
    ///
    /// Mapping rules (Brain label → substrate axis):
    ///   - byReferenceDrift     → .newTunnel (closest structural analogue)
    ///   - tournamentUpdate     → .mutateDrawer
    ///   - miningPattern        → .miningPatternAdjustment
    ///   - disciplineViolation  → .recordObservation
    ///   - mutateCandidate      → .mutateDrawer
    ///   - amend                → .mutateDrawer
    ///   - testPropose          → .newTunnel (test scaffold)
    ///   - other                → .newTunnel (safe fallback)
    internal static func mapBrainKindToSubstrate(
        _ brainKind: ProposalKind
    ) -> LocusKit.ProposalKind {
        switch brainKind {
        case .byReferenceDrift:    return .newTunnel
        case .tournamentUpdate:    return .mutateDrawer
        case .miningPattern:       return .miningPatternAdjustment
        case .disciplineViolation: return .recordObservation
        case .mutateCandidate:     return .mutateDrawer
        // Enrichment / Q-ID assignment mutates the target drawer's anchor,
        // so it maps to the substrate's drawer-mutation axis.
        case .enrichment:          return .mutateDrawer
        case .amend:               return .mutateDrawer
        case .testPropose:         return .newTunnel
        case .other:               return .newTunnel
        }
    }
}
