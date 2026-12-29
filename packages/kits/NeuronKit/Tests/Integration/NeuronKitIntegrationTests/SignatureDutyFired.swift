@testable import NeuronKit

func signatureDutyFired(_ report: AutonomicGovernor.GovernorReport, _ duty: SignatureDuty) -> Bool {
    switch duty {
    case .analytics: report.graphAnalyticsFired
    case .centrality: report.graphCentralityFired
    case .topology: report.topologySnapshotFired
    }
}
