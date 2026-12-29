/// Registration state of one mechanism.
public enum RegistrationObservation: String, Sendable, Equatable {
    case none
    /// SMAppService requires user approval (bundled mechanism only).
    case awaitingApproval = "awaiting-approval"
    case registered
}
