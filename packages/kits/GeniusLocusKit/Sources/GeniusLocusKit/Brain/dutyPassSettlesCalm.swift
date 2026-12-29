import Foundation

func dutyPassSettlesCalm(jobsRun: Int, unitsPaid: Int, yielding: Bool, gaveWay: Bool) -> Bool {
    jobsRun > 0 && !gaveWay && (unitsPaid > 0 || !yielding)
}
