// UpgradeCommand+PlaceAndConverge.swift

import Foundation
import MootInstallerCore

extension UpgradeCommand {
    func placeAndConverge(
        sourcePath: String, home: URL, agentsHeld: Bool,
        inImage: (_ binaryPath: String, _ payloadDirectory: URL, _ agentsHeld: Bool) async throws -> Void
    ) async throws -> String {
        let binaryPath: String
        do {
            binaryPath = try Installer.placeBinary(
                sourcePath: sourcePath, homeDirectory: home, force: true)
            print("Installed:      \(binaryPath)")
        } catch {
            print("Could not place binary: \(error)")
            // Same root-owned ~/.local/bin defect the install path explains; an
            // upgrade hits it identically because it also replaces the symlink.
            if let hint = Installer.permissionRepairHint(for: error, homeDirectory: home) {
                print(hint)
            }
            throw error
        }

        // Update the moot-mgr sibling if it is found beside the source binary.
        let mgrSource = URL(fileURLWithPath: sourcePath)
            .deletingLastPathComponent()
            .appendingPathComponent("moot-mgr").path
        if FileManager.default.isExecutableFile(atPath: mgrSource) {
            if let mgrPath = try Installer.placeMgrBinary(
                sourceMgrPath: mgrSource, homeDirectory: home) {
                print("Updated:        \(mgrPath)")
            }
        }
        let mootaiSource = URL(fileURLWithPath: sourcePath)
            .deletingLastPathComponent()
            .appendingPathComponent("mootai").path
        if let mootaiPath = try Installer.placeMootAIBinary(sourcePath: mootaiSource, homeDirectory: home) {
            print("Updated:        \(mootaiPath)")
        }
        // Gatekeeper quarantine is applied AFTER convergence, not here — see the
        // re-exec comment below.

        // Refresh plugin caches before main convergence. Codex uses its own registry,
        // independently of the Claude Code registration and version gates.
        // Other hosts refresh only existing plugin directories when the Claude Code
        // registry reports a version mismatch; a missing entry skips those hosts.
        // Main convergence also rematerializes the full plugin package for the
        // newly placed binary, so this refresh is an additive safety step only.
        updatePluginManifestIfNeeded(home: home)
        // Convergence runs in the binary we JUST INSTALLED, not in this image.
        // Re-execute the new binary with --converge-only and let it do the work;
        // otherwise every step would run the version being replaced (see the
        // --converge-only flag comment in UpgradeCommand.swift).
        //
        // Security ordering: the binary executed here has already passed
        // the minisign Ed25519 verification gate inside download — no remote
        // artifact reaches this line unverified. The Gatekeeper quarantine tag
        // is still applied only AFTER this re-exec, on purpose: executing a
        // freshly quarantined binary makes the kernel hold it pre-`main` for
        // assessment, which on an interactive machine surfaces an "app
        // downloaded from the Internet" dialog and blocks until someone clicks.
        // Tagging after the child exits keeps the upgrade unattended; the tag is
        // defense-in-depth for the operator's next run, not the verification
        // gate — the minisign check is the gate.
        // The release payload is the directory the source binary sits in (the
        // extracted archive, or the --from build's directory): the required
        // models are copied from its share tree when its copy verifies.
        let payloadDirectory = URL(fileURLWithPath: sourcePath).deletingLastPathComponent()
        let child = await runConvergenceInNewBinary(
            binaryPath: binaryPath, home: home, payloadDirectory: payloadDirectory,
            agentsHeldByParent: agentsHeld)
        try await Self.finishChildConvergence(child) {
            try await inImage(binaryPath, payloadDirectory, agentsHeld)
        }
        return binaryPath
    }
}
