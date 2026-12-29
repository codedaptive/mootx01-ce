import Foundation

public struct CommunityCaptureRequest: Sendable, Equatable {
    public let requestID: UUID
    public let subject: String
    public let body: String
    public let policy: CommunityCapturePolicy

    public init(
        requestID: UUID,
        subject: String,
        body: String,
        policy: CommunityCapturePolicy
    ) {
        self.requestID = requestID
        self.subject = subject
        self.body = body
        self.policy = policy
    }
}
