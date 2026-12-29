import Foundation
import MootProductIdentity
import OSLog
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import LocusKit

internal struct MutationKindPayload: Sendable, Codable {
    let tag: String
    let sensitivity: String?
    let trust: String?
    // Exportability axis. Encodes the AdjectiveExportability
    // associated value as a string for JSON round-trip through the Brain scheduler.
    let exportability: String?
    // Subject text for the setSubject mutation (progressive recall, SPEC § 14).
    // Carried verbatim — unlike the axis cases above there is no enum to
    // re-materialise, the string IS the payload. Optional so envelopes
    // written before this field existed decode with nil (wire compatibility).
    let subject: String?

    // Memberwise convenience so the axis case arms stay four-argument; the
    // setSubject arm passes subject explicitly.
    init(tag: String, sensitivity: String?, trust: String?, exportability: String?,
         subject: String? = nil) {
        self.tag = tag
        self.sensitivity = sensitivity
        self.trust = trust
        self.exportability = exportability
        self.subject = subject
    }

    static func encode(_ kind: MutationKind) -> MutationKindPayload {
        switch kind {
        case .confirm:
            return MutationKindPayload(tag: "confirm", sensitivity: nil, trust: nil, exportability: nil)
        case .reject:
            return MutationKindPayload(tag: "reject", sensitivity: nil, trust: nil, exportability: nil)
        case .contest:
            return MutationKindPayload(tag: "contest", sensitivity: nil, trust: nil, exportability: nil)
        case .resolve:
            return MutationKindPayload(tag: "resolve", sensitivity: nil, trust: nil, exportability: nil)
        case .supersede:
            return MutationKindPayload(tag: "supersede", sensitivity: nil, trust: nil, exportability: nil)
        case .revive:
            return MutationKindPayload(tag: "revive", sensitivity: nil, trust: nil, exportability: nil)
        case .accept:
            return MutationKindPayload(tag: "accept", sensitivity: nil, trust: nil, exportability: nil)
        case .correctSensitivity(let s):
            return MutationKindPayload(
                tag: "correct_sensitivity",
                sensitivity: "\(s)", trust: nil, exportability: nil)
        case .correctExportability(let e):
            return MutationKindPayload(
                tag: "correct_exportability",
                sensitivity: nil, trust: nil, exportability: "\(e)")
        case .correctTrust(let t):
            return MutationKindPayload(
                tag: "correct_trust",
                sensitivity: nil, trust: "\(t)", exportability: nil)
        case .setSubject(let subject):
            return MutationKindPayload(
                tag: "set_subject",
                sensitivity: nil, trust: nil, exportability: nil,
                subject: subject)
        }
    }

    /// Reconstruct a `MutationKind` from the wire shape. For the associated-value
    /// cases the wire-decoded form rebuilds a default value because the Brain
    /// scheduler does not forward live substrate calls.
    func materialise() -> MutationKind {
        switch tag {
        case "confirm": return .confirm
        case "reject": return .reject
        case "contest": return .contest
        case "resolve": return .resolve
        case "supersede": return .supersede
        case "revive": return .revive
        case "accept": return .accept
        case "correct_sensitivity":
            return .correctSensitivity(.normal)
        case "correct_exportability":
            // Reconstruct from the stored string; default to .private_ (safe
            // fallback) when the wire value is absent or unrecognised.
            let exp = exportability.flatMap { s -> AdjectiveExportability? in
                switch s {
                case "public_": return .public_
                case "private_": return .private_
                default: return nil
                }
            } ?? .private_
            return .correctExportability(exp)
        case "correct_trust":
            return .correctTrust(.proposed)
        case "set_subject":
            // The wire carries the subject verbatim; an absent string
            // (malformed envelope) materialises as empty, which the store's
            // 1–120-char contract rejects downstream rather than silently
            // writing a blank subject.
            return .setSubject(subject ?? "")
        default:
            return .confirm
        }
    }
}
