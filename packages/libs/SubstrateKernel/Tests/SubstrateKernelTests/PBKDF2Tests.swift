import Foundation
import Testing
@testable import SubstrateKernel

@Suite("PBKDF2-HMAC-SHA256 RFC 8018 conformance")
struct PBKDF2Tests {
    private func hex(_ bytes: [UInt8]) -> String {
        bytes.map { String(format: "%02x", $0) }.joined()
    }

    @Test
    func rfc7914_vector1_passwd_salt_c1_dk64() {
        let key = PBKDF2.deriveKey(
            password: Array("passwd".utf8), salt: Array("salt".utf8),
            iterations: 1, outputByteCount: 64
        )
        #expect(key.map { hex($0) } == "55ac046e56e3089fec1691c22544b605f94185216dde0465e68b9d57c20dacbc49ca9cccf179b645991664b39d77ef317c71b845b1e30bd509112041d3a19783")
    }

    // RFC 7914 vector 2 (c=80000): Tests/Integration/SubstrateKernelIntegrationTests/PBKDF2Vector2Tests.swift

    @Test
    func password_salt_c1_dk32() {
        let key = PBKDF2.deriveKey(
            password: Array("password".utf8), salt: Array("salt".utf8),
            iterations: 1, outputByteCount: 32
        )
        #expect(key.map { hex($0) } == "120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b")
    }

    @Test
    func password_salt_c2_dk32() {
        let key = PBKDF2.deriveKey(
            password: Array("password".utf8), salt: Array("salt".utf8),
            iterations: 2, outputByteCount: 32
        )
        #expect(key.map { hex($0) } == "ae4d0c95af6b46d32d0adff928f06dd02a303f8ef3c251dfd6e2d85a95474c43")
    }

    @Test
    func password_salt_c4096_dk32() {
        let key = PBKDF2.deriveKey(
            password: Array("password".utf8), salt: Array("salt".utf8),
            iterations: 4096, outputByteCount: 32
        )
        #expect(key.map { hex($0) } == "c5e478d59288c841aa530db6845c4c8d962893a001ce4e11a4963873aa98134a")
    }

    @Test
    func long_password_salt_c4096_dk40() {
        let key = PBKDF2.deriveKey(
            password: Array("passwordPASSWORDpassword".utf8),
            salt: Array("saltSALTsaltSALTsaltSALTsaltSALTsalt".utf8),
            iterations: 4096, outputByteCount: 40
        )
        #expect(key.map { hex($0) } == "348c89dbcbd32b2f32d814b8116e84cf2b17347ebc1800181c4e2a1fb8dd53e1c635518c7dac47e9")
    }

    @Test
    func zero_iterations_is_rejected() {
        #expect(PBKDF2.deriveKey(
            password: Array("password".utf8), salt: Array("salt".utf8),
            iterations: 0, outputByteCount: 32
        ) == nil)
    }

    @Test
    func zero_output_length_is_rejected() {
        #expect(PBKDF2.deriveKey(
            password: Array("password".utf8), salt: Array("salt".utf8),
            iterations: 1, outputByteCount: 0
        ) == nil)
    }

    @Test
    func output_length_over_rfc_limit_is_rejected() {
        #expect(PBKDF2.deriveKey(
            password: Array("password".utf8), salt: Array("salt".utf8),
            iterations: 1, outputByteCount: 137438953441
        ) == nil)
    }

    @Test
    func negative_output_length_is_rejected() {
        #expect(PBKDF2.deriveKey(
            password: Array("password".utf8), salt: Array("salt".utf8),
            iterations: 1, outputByteCount: -1
        ) == nil)
    }
}
