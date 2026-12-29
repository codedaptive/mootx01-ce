import FactExtractionKit
import Foundation
import LocusKit

/// The `canonical-facts-v1` artifact as a receiver reads it. A received type:
/// a field added here, or to `CanonicalFactValue` or its nested types, is
/// classified in `ReceivedJSON` (`dictionaryPositions`, `identifierPositions`,
/// `integerPositions`, `textPositions`, `numberPositions`).
struct ReceivedCanonicalFacts: ReceivedDocument {
    static var receivedDocument: ReceivedJSON.Document { .canonicalFacts }
    let facts: [KGFact]
    let canonicalValues: [String: CanonicalFactValue]
}
