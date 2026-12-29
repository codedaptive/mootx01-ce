import Foundation
import CryptoKit
import PersistenceKit

/// Data the existing source-guarded transaction passes to the GLK writer: the
/// source drawer row as read inside that transaction. The access fields
/// (`adjectiveBitmap`, `provenance`) let the writer refuse a source whose
/// access policy changed since inference, so a fact is never published under
/// a stale one.
public struct FactDerivationSourceGuard: Sendable {
    public let sourceID: String
    public let content: String
    public let contentKind: Int
    public let adjectiveBitmap: Int64
    /// The drawer's provenance bitmap (source, channel, confirmation, ...).
    public let provenance: Int64
    public init(sourceID: String, content: String, contentKind: Int, adjectiveBitmap: Int64, provenance: Int64) {
        self.sourceID = sourceID; self.content = content; self.contentKind = contentKind
        self.adjectiveBitmap = adjectiveBitmap; self.provenance = provenance
    }
}
