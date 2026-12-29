import AriaMCPWire
import LocusKit
import ServingLib

extension AriaV2ContradictionsService {
    /// One filed candidate's public result: its tunnel when created or existing, else status `settled`.
    /// The row's position in `candidate_ids` order names the candidate, so the id is not in it.
    static func filedResult(outcome: FiledConflictProposalOutcome) -> JSONValue {
        switch outcome {
        case .created(let tunnel):
            return tunnelResult(status: "created", tunnel: tunnel)
        case .existing(let tunnel):
            return tunnelResult(status: "existing", tunnel: tunnel)
        case .settled:
            return .object(["status": .string("settled")])
        }
    }
}
