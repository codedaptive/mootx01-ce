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

extension GeniusLocusKit {
    /// Gate the experimental custody modes at the verb boundary. Modes 1
    /// and 2 pass through. Mode 3 (decay-derived) requires confirmed IP
    /// clearance (`experimentalIPClearanceConfirmed: true`) and raises
    /// `experimentalModeNotActivated` without it; with clearance it passes
    /// through — the Lagrange key mechanics are implemented. Mode 4
    /// (time-aging) is a shippable software policy with no IP-clearance gate;
    /// it passes through and its decay is enforced on the recall path.
    /// Maximum supported share count for mode-3 (decay-derived) custody.
    /// Bounds the Lagrange interpolation domain to a practical maximum;
    /// larger share sets are rejected at issuance so the vault never
    /// allocates an unbounded polynomial evaluation.
    private static let maxDecayShares = 255

    internal static func gateCustody(_ mode: CustodyMode) throws {
        switch mode {
        case .mediated, .handedOver, .timeAging:
            return
        case .decayDerived(let threshold, let totalShares, _, let confirmed):
            guard confirmed else { throw GrantError.experimentalModeNotActivated }
            // Validate Lagrange parameters before any key or storage work.
            // threshold=0 or totalShares<threshold causes reconstruct() to
            // interpolate an empty point set, producing DecayFieldElement.zero
            // — a constant anyone can precompute, breaking the custody model.
            guard threshold > 0,
                  totalShares >= threshold,
                  totalShares <= maxDecayShares
            else { throw GrantError.invalidCustodyParameters }
            // Clearance confirmed, parameters valid: permit issuance.
            // The decay-derived key is reconstructed in the vault's issue path.
            return
        }
    }
}
