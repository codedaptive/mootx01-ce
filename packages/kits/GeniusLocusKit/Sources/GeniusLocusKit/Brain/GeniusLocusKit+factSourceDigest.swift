import CryptoKit
import FactExtractionKit
import Foundation
import LocusKit
import SubstrateKernel

public extension GeniusLocusKit {
    static func factSourceDigest(_ source: String) -> String {
        SHA256.hash(data: Data(source.utf8))
            .map { String(format: "%02x", $0) }.joined()
    }
}
