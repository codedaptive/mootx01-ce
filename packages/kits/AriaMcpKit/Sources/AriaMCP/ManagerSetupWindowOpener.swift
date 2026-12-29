// No sibling test file (S-537): protocol only; HTTPServerManagerLaneSurfacesTests drives it through a fake opener.

/// The daemon owns the window state, single use, expiry and the verifier; the
/// transport only calls this on a verified, unrestricted first-party session and
/// returns the code in the sealed response. The code is never logged, and an error
/// thrown here is neither logged nor echoed: the caller sees a fixed message.
public protocol ManagerSetupWindowOpener: Sendable {
    /// Open the window and return its code.
    func openManagerSetupWindow() async throws -> ManagerSetupCode
}
