import Foundation

public struct WingLexiconDocument: Sendable, Equatable {
    public let id: String
    public let revision: Int64
    public let digest: String
    public let text: String
    public let rawState: Int64
    public let rawSensitivity: Int64
    public init(id: String, revision: Int64, digest: String, text: String,
                rawState: Int64, rawSensitivity: Int64) {
        self.id = id; self.revision = revision; self.digest = digest; self.text = text
        self.rawState = rawState; self.rawSensitivity = rawSensitivity
    }
}
