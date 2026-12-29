import Foundation
import LocusKit

extension PreferenceOutcomes {
    public static func fitterRecords(traces: [RecallTraceItem]) -> [Record] {
        cappedRecords(build(traces: Array(traces.suffix(AutonomicGovernor.preferenceTracesWindowLimit))))
    }
}
