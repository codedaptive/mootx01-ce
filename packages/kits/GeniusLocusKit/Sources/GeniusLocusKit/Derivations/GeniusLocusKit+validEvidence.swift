import ConvergenceKit
import FactExtractionKit
import Foundation
import LatticeLib
import LocusKit
import os
import PersistenceKit
import QueueKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// A transferred fact is grounded in the source and declared by the
    /// result: its evidence bytes are the quote, its Unicode-scalar offsets name
    /// the same span, and it carries an extraction schema and the extractor
    /// model and version the result's package names (`model@version`). These
    /// are fields an identity refresh writes onto a row this device holds, so
    /// none is taken unchecked.
    nonisolated static func validEvidence(_ fact: KGFact, source: DerivationSourceSnapshot,
                                          result: DerivationResult) -> Bool {
        let bytes = Array(source.text.utf8)
        guard fact.sourceDrawerID == source.revision.sourceID,
              fact.sourceDigest == source.revision.contentDigest,
              !fact.extractionSchemaVersion.isEmpty,
              "\(fact.extractorModelID)@\(fact.extractorModelVersion)" == result.packageID,
              fact.evidenceStartUTF8Byte >= 0,
              fact.evidenceEndUTF8Byte > fact.evidenceStartUTF8Byte,
              fact.evidenceEndUTF8Byte <= bytes.count,
              Data(bytes[fact.evidenceStartUTF8Byte..<fact.evidenceEndUTF8Byte]) == Data(fact.evidenceQuote.utf8) else {
            return false
        }
        // The quote is valid UTF-8, so both byte offsets sit on scalar boundaries.
        let start = String(decoding: bytes[..<fact.evidenceStartUTF8Byte], as: UTF8.self).unicodeScalars.count
        return fact.evidenceStart == start
            && fact.evidenceEnd == start + fact.evidenceQuote.unicodeScalars.count
    }
}
