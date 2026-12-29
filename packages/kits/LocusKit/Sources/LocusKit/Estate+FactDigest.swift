import Foundation
import CryptoKit
import PersistenceKit
import SubstrateTypes

extension Estate {
    static func factDigest(_ data: Data) -> String {
        SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
    }
    static func factDigest(_ text: String) -> String { factDigest(Data(text.utf8)) }
}
