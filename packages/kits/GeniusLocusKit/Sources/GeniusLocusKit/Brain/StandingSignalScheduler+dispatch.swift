import Foundation
import MootProductIdentity
import OSLog
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import LocusKit

extension StandingSignalScheduler {
    /// `now` is the drain's instant, forwarded to the dispatcher.
    internal func dispatchPropose(frame: ProposalFrame, now: Date) async -> SignalRouteOutcome {
        // Both ProposalFrame (Brain layer) and ProposeFrame (verb surface)
        // carry the typed ProposalKind; the scheduler passes the kind
        // through unchanged so the substrate boundary sees the same typed
        // vocabulary the Brain layer emits.
        let substrateFrame = ProposeFrame(
            target: frame.target,
            kind: frame.kind,
            justification: frame.justification)
        do {
            try await dispatcher.dispatchPropose(handle: handle, frame: substrateFrame, now: now)
            return .routed(verb: "propose")
        } catch let verbError as VerbError {
            if case .notSupportedByEstate = verbError {
                return .routedButVerbStubbed(verb: "propose")
            }
            return .routeFailed(verb: "propose", reason: "\(verbError)")
        } catch {
            return .routeFailed(verb: "propose", reason: "\(error)")
        }
    }

    /// `now` is the drain's instant, forwarded to the dispatcher.
    internal func dispatchAssociate(frame: AssociationFrame, now: Date) async -> SignalRouteOutcome {
        let substrateFrame = AssociateFrame(a: frame.a, b: frame.b, weight: frame.weight)
        do {
            try await dispatcher.dispatchAssociate(handle: handle, frame: substrateFrame, now: now)
            return .routed(verb: "associate")
        } catch let verbError as VerbError {
            if case .notSupportedByEstate = verbError {
                return .routedButVerbStubbed(verb: "associate")
            }
            return .routeFailed(verb: "associate", reason: "\(verbError)")
        } catch {
            return .routeFailed(verb: "associate", reason: "\(error)")
        }
    }
}
