import GeniusLocusKit

public struct GLKAdmittedEstate: Sendable {
    public let format: EstateFormatVersion
    let admission: StampAdmission

    init(admission: StampAdmission) {
        self.admission = admission
        self.format = switch admission {
        case .current: .current
        case .historical(let found): found
        }
    }
}
