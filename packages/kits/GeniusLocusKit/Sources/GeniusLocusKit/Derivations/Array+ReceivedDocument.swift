import FactExtractionKit
import LocusKit

/// The `facts-v1` artifact.
extension Array: ReceivedDocument where Element == KGFact {
    static var receivedDocument: ReceivedJSON.Document { .facts }
}
