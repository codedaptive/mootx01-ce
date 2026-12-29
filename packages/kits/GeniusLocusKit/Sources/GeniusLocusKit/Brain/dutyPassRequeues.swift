import Foundation

func dutyPassRequeues(kind: DutyKind, jobsRun: Int, advanced: Bool, remaining: Int, yielding: Bool, gaveWay: Bool) -> Bool {
    jobsRun > 0 && kind != .retrainBasis && ((gaveWay && (kind == .spanEncode || advanced)) || (!yielding && advanced && remaining > 0))
}
