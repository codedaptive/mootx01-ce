// U5ExactSignatureVerifier: admits only the fixtures' exact signature bytes.
@testable import ConvergenceKitCloudKitTestSupport
import CloudKit
@testable import ConvergenceKit
import Foundation
import Testing
@testable import ConvergenceKitCloudKit

struct U5ExactSignatureVerifier: SecretSignatureVerifying {
    func verify(
        signature: Data,
        canonicalBytes: Data,
        signingPublicKey: SigningPublicKeyDescriptor
    ) throws -> Bool {
        signature == Data([0xA1])
            && canonicalBytes.starts(with: Data([0x53, 0x53, 0x43, 0x50]))
            && signingPublicKey.algorithmIdentifier == "P256"
            && signingPublicKey.keyIdentifier == Data([0x21])
    }
}
