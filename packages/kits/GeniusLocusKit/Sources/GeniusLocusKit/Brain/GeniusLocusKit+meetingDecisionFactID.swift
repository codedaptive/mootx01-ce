import CryptoKit
import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {

    /// Deterministic KGFact id for an extracted decision (replay-safe).
    static func meetingDecisionFactID(
        sourceDrawerID: String, subject: String,
        predicate: String, object: String
    ) -> String {
        let input = "\(meetingDecisionExtractorID)|\(sourceDrawerID)|\(subject)|\(predicate)|\(object)"
        return SHA256.hash(data: Data(input.utf8))
            .map { String(format: "%02x", $0) }.joined()
    }
}
