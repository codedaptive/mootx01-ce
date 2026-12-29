// Checks PBKDF2-HMAC-SHA256 against RFC 7914 vector 2 (c=80000, dkLen=64).
// In the integration group because its 80000 iterations take seconds in a Swift Debug build;
// the Rust twin in rust/tests/pbkdf2_vectors.rs stays in the unit group.
import Foundation
import Testing
import SubstrateKernel

@Suite("PBKDF2-HMAC-SHA256 RFC 7914 vector 2 (integration group)")
struct PBKDF2Vector2Tests {
    private func hex(_ bytes: [UInt8]) -> String {
        bytes.map { String(format: "%02x", $0) }.joined()
    }

    @Test
    func rfc7914_vector2_password_nacl_c80000_dk64() {
        let key = PBKDF2.deriveKey(
            password: Array("Password".utf8), salt: Array("NaCl".utf8),
            iterations: 80000, outputByteCount: 64
        )
        #expect(key.map { hex($0) } == "4ddcd8f60b98be21830cee5ef22701f9641a4418d04c0414aeff08876b34ab56a1d425a1225833549adb841b51c9b3176a272bdebba1d078478f62b397f33c8d")
    }
}
