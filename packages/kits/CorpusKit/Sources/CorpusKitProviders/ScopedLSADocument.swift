import Foundation

/// One live, admitted source in a wing cohort. The caller owns node membership
/// and sensitivity admission; no source text is persisted by this type.
public struct ScopedLSADocument: Sendable, Equatable {
    public let id: String
    public let revision: Int64
    public let digest: String
    public let text: String
    public init(id: String, revision: Int64, digest: String, text: String) {
        self.id = id; self.revision = revision; self.digest = digest; self.text = text
    }
}
