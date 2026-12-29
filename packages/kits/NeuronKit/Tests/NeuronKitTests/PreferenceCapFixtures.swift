import Foundation
import LocusKit
@testable import NeuronKit

enum PreferenceCapFixtures {
    static func overCapTraces() -> [RecallTraceItem] {
        let epoch = Date(timeIntervalSince1970: 1_700_000_000)
        var traces = (0...200).map { i in
            RecallTraceItem(
                id: "dis-\(i)", target: String(format: "drawer-%03d", i),
                recalledAt: epoch.addingTimeInterval(Double(i)),
                operationalBitmap: 0)
        }
        traces.append(RecallTraceItem(
            id: "end-200", target: "drawer-200",
            recalledAt: epoch.addingTimeInterval(201),
            operationalBitmap: RecallTraceItem.flagUsed))
        return traces
    }

    static func fit(_ records: [PreferenceOutcomes.Record]) throws -> [PreferenceStrength] {
        try NeuronKit.learnedPreference(records: records.map {
            (label: $0.label, endorsements: $0.endorsements, dismissals: $0.dismissals)
        }, now: Date(timeIntervalSince1970: 1_000_000))
    }
}
