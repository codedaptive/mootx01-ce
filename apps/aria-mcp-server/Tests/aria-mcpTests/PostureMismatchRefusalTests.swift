import GeniusLocusKit
import Testing
@testable import aria_mcp

struct PostureMismatchRefusalTests {
    @Test(arguments: [
        EstateOpenPosture.PostureMismatch.plaintextRequestedOnNonPlaintextFile,
        .encryptedRequestedOnPlaintextFile,
        .plaintextDeclaredOnNonPlaintextFile,
        .keyHeldForAbsentLegacyDatabase,
        .encryptedDeclaredOnTransientEstate,
        .encryptedEstateKeyMissing,
    ])
    func refusalNamesThePathAndReason(mismatch: EstateOpenPosture.PostureMismatch) {
        let refusal = AriaMCPMain.PostureMismatchRefusal(path: "/tmp/est ate/estate.sqlite", mismatch: mismatch)
        #expect("\(refusal)" == "aria-mcp: cannot open SQLite estate at \"/tmp/est ate/estate.sqlite\": " + mismatch.description)
    }
}
