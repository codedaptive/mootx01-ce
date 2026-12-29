// An empty estate file (zero length, no -wal or -journal) holds no data and
// opens as a new estate (MOOTX01_CLI_SPEC § 5.16). These tests pin how the CLI reports it and
// what `mootx01 upgrade` records in the manifest for it.

import Testing
import GeniusLocusKit
@testable import mootx01

@Suite("empty estate file (R-38)")
struct EmptyEstateFileStateTests {
    @Test("upgrade records declared creation posture or the existing file header", arguments: [
        (EstateOpenPosture.FileState.absent, EstateManifest.Encryption?.none, EstateManifest.Encryption.encrypted),
        (.absent, .plaintext, .plaintext),
        (.absent, .off, .off),
        (.empty, nil, .encrypted),
        (.empty, .plaintext, .plaintext),
        (.empty, .off, .off),
        (.ciphertext, .off, .off),
        (.plaintext, .off, .off),
        (.ciphertext, .plaintext, .encrypted),
        (.plaintext, .encrypted, .plaintext),
        (.ciphertext, nil, .encrypted)
    ])
    func manifestPosture(state: EstateOpenPosture.FileState, declared: EstateManifest.Encryption?,
                         expected: EstateManifest.Encryption) {
        #expect(UpgradeCommand.manifestPosture(for: state, declared: declared) == expected)
    }

    @Test("codex-memory doctor reports an empty estate as opening new")
    func doctorPostureText() {
        #expect(CodexMemoryDoctorCommand.postureText(for: .empty) == "empty (opens as a new estate)")
        #expect(CodexMemoryDoctorCommand.postureText(for: .absent) == "absent")
    }
}
