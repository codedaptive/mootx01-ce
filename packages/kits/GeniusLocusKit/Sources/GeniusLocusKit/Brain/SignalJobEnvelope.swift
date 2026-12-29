import Foundation
import MootProductIdentity
import OSLog
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import LocusKit

/// On-wire shape of a queued emission. Encoded into the QueueKit
/// `Job.payload` so the drainer can recover the original
/// `SignalEmission` and the signal that produced it. Codable for the payload.
internal struct SignalJobEnvelope: Sendable, Codable {
    let signalID: SignalID
    let classTag: String
    let propose: ProposalFrame?
    let associate: AssociationFrame?
    let mutateCandidate: MutateCandidatePayload?
    let diagnostic: DiagnosticReport?

    var emission: SignalEmission {
        switch classTag {
        case "propose":
            if let f = propose { return .propose(f) }
        case "associate":
            if let f = associate { return .associate(f) }
        case "mutate_candidate":
            if let mc = mutateCandidate {
                return .mutateCandidate(rowID: mc.rowID, kind: mc.kind.materialise())
            }
        case "diagnostic":
            if let d = diagnostic { return .diagnostic(d) }
        default: break
        }
        // Default to a diagnostic with the malformed tag so the
        // drainer still observes a routable emission rather than
        // crashing. The error is surfaced via the signal's
        // diagnostics list.
        return .diagnostic(DiagnosticReport(
            title: "scheduler.envelope.invalid",
            detail: "Unknown class tag \(classTag)",
            observedAt: Date(timeIntervalSince1970: 0)))
    }

    init(signalID: SignalID, emission: SignalEmission) {
        self.signalID = signalID
        self.classTag = emission.classTag
        switch emission {
        case .propose(let f):
            self.propose = f
            self.associate = nil
            self.mutateCandidate = nil
            self.diagnostic = nil
        case .associate(let f):
            self.propose = nil
            self.associate = f
            self.mutateCandidate = nil
            self.diagnostic = nil
        case .mutateCandidate(let row, let kind):
            self.propose = nil
            self.associate = nil
            self.mutateCandidate = MutateCandidatePayload(
                rowID: row, kind: MutationKindPayload.encode(kind))
            self.diagnostic = nil
        case .diagnostic(let d):
            self.propose = nil
            self.associate = nil
            self.mutateCandidate = nil
            self.diagnostic = d
        }
    }

    func encode() throws -> Data {
        try WireFormat.encoder.encode(self)
    }

    static func decode(from data: Data) throws -> SignalJobEnvelope {
        try WireFormat.decoder.decode(SignalJobEnvelope.self, from: data)
    }
}
