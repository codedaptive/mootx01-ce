#if os(macOS)
import GeniusLocusKit
import Testing
@testable import mootx01

@Suite("RequestedPosture mounts")
struct RequestedPostureMountsTests {

    @Test("a mount's skip reason carries the posture refusal", arguments: [
        (EstateOpenPosture.PostureMismatch.plaintextRequestedOnNonPlaintextFile,
         "estate encryption posture unavailable: the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture."),
        (EstateOpenPosture.PostureMismatch.encryptedRequestedOnPlaintextFile,
         "estate encryption posture unavailable: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade."),
    ])
    func postureReason(mismatch: EstateOpenPosture.PostureMismatch, expected: String) {
        #expect(ServeMounts.postureReason(error: mismatch) == expected)
    }
}
#endif
