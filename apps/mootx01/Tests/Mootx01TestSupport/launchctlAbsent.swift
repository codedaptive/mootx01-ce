// launchctlAbsent.swift
//
// The absent launchctl the upgrade and reindex suites of Mootx01CLITests and
// Mootx01CLIIntegrationTests bind with `LaunchAgent.$launchctlExecutor`.

#if os(macOS)
import MootInstallerCore

/// launchctl reports no loaded agent (`print` exits 1, every other verb exits 0), so
/// nothing installed is queried or stopped.
package let launchctlAbsent: LaunchAgent.LaunchctlExecutor = { args in
    (code: args.first == "print" ? 1 : 0, output: "")
}
#endif
