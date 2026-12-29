// ProviderOwnershipProbe+Detect.swift
// MootInstallerCore: the probe's verify-then-run entry point.
// Trust-boundary overview: ProviderOwnershipProbe.swift.

import Foundation

extension ProviderOwnershipProbe {

    /// Run the authenticated owner-status probe against the bundle subprocess.
    ///
    /// Fail-closed on signature verification failure, subprocess failure, and
    /// JSON parse error.
    ///
    /// **Signature verification:** when the bundle executable file exists on disk,
    /// its static code signature is verified BEFORE launching it.  Verification
    /// failure returns `.unauthenticated` immediately — the subprocess is never
    /// run and no JSON is decoded.  Non-existence is NOT a verification failure;
    /// the runner handles the absent-binary case (exit code -1 → `.absent`).
    ///
    /// - Parameter homeDirectory: The user's home directory, passed to
    ///   `DaemonBundle.runReadOnlyMode` to locate the bundle executable.
    /// - Returns: The `OwnershipProbeOutcome` decoded from the subprocess.
    public func detect(homeDirectory: URL) -> OwnershipProbeOutcome {
        let executable = DaemonBundle.bundleExecutableURL(homeDirectory: homeDirectory)
        // Only verify when the file exists: non-existence is correctly handled
        // by the runner (returns -1 → .absent).  Verifying a non-existent path
        // would fail SecStaticCodeCreateWithPath and return .unauthenticated,
        // shadowing the correct .absent result.
        if FileManager.default.fileExists(atPath: executable.path) {
            // Verify BEFORE exec.  Failure is .unauthenticated, not .absent:
            // returning .absent for an impostor binary would permit a normal
            // install over an unknown/tampered state.
            guard signatureVerifier.verify(executable) else {
                return .unauthenticated
            }
        }
        let result = runner("owner-status", homeDirectory)
        return decode(result)
    }
}
