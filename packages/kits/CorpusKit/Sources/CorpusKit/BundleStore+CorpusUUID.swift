import Foundation
import IntellectusLib
import SubstrateTypes
import SubstrateLib
import SubstrateKernel
import PersistenceKit

extension BundleStore {

    /// Fixed UUID representing the corpus-level root node (grandparent
    /// in the chunk → corpus → root containment chain). Deterministic
    /// across Swift and Rust — SHA-256 of a fixed seed, first 16 bytes.
    static let corpusRootUUID: UUID = {
        let digest = SHA256.hash(Array("CorpusKit.corpusRoot".utf8))
        return UUID(uuid: (digest[0], digest[1], digest[2], digest[3],
                           digest[4], digest[5], digest[6], digest[7],
                           digest[8], digest[9], digest[10], digest[11],
                           digest[12], digest[13], digest[14], digest[15]))
    }()

    /// Derives a deterministic UUID for a corpus from its source_id.
    /// SHA-256 of a fixed namespace prefix + source_id, first 16 bytes.
    /// Both Swift and Rust ports use identical derivation for
    /// byte-identical Merkle containment chains.
    static func corpusUUID(for sourceID: String) -> UUID {
        var input = Array("CorpusKit.corpusNamespace:".utf8)
        input.append(contentsOf: Array(sourceID.utf8))
        let digest = SHA256.hash(input)
        return UUID(uuid: (digest[0], digest[1], digest[2], digest[3],
                           digest[4], digest[5], digest[6], digest[7],
                           digest[8], digest[9], digest[10], digest[11],
                           digest[12], digest[13], digest[14], digest[15]))
    }
}
