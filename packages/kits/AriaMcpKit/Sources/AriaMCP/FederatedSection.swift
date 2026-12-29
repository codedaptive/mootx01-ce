import AriaMCPWire
import Foundation

// MARK: - Federated Estate Section

/// One per-estate section for federated recall (§11.2).
public struct FederatedSection: Sendable {
    public let estateName: String
    public let estateID: String
    public let rows: [CandidateRowData]
    public let control: ControlSignals

    public init(estateName: String, estateID: String,
                rows: [CandidateRowData], control: ControlSignals = ControlSignals()) {
        self.estateName = estateName; self.estateID = estateID
        self.rows = rows; self.control = control
    }
}
