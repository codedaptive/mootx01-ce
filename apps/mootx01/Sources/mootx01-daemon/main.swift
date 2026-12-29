// The thin daemon shell, one file: its private top-level values feed the top-level run below.
//
// This file is deliberately as small as a shell can be: every behavior,
// constant, and encoding lives in MootDaemonProvider. The Developer-ID direct
// artifact (this SPM executable, wrapped app-like at signing time) and the
// sandboxed nested helper (Mootx01-DaemonProviderHelper-macOS in
// apps/Mootx01-App/project.yml, which compiles THIS SAME FILE) differ only
// in packaging and signature, never in substance. Both shells therefore
// report exactly one module.
//
// `residentActivate` runs `CommunityResidentMain.run`, the production resident
// loop. That loop lives in MootCommunityDaemon, not in this shell.
//
// EE composition root: MootDaemonFederation is linked only in the EE edition
// (see Package.swift; the CE Package.community.swift variant omits it). The
// #if canImport guard keeps the CE build, which compiles this same source
// file, from referencing the EE-only token. The shared module must not
// hard-code "federation-sync"; this composition root injects it.

import Foundation
import AriaMCP
import MootDaemonProvider
import MootCommunityDaemon

// Collect EE-only capability tokens from MootDaemonFederation when it is
// linked. The CE build omits that target, so this block compiles away:
// #if canImport resolves against the SPM target dependency graph.
#if canImport(MootDaemonFederation)
import MootDaemonFederation
private let federationCapabilities: [String] = [FederationSyncCapabilities.token]
private let syncServiceFactory: (@Sendable (CommunityEstateHost, URL) async throws -> any FirstPartyApplicationService)? = { host, directory in
    let handle = try await host.handle()
    let storage = try await host.residentStorage()
    return try DaemonSyncComposition.make(kit: await host.kit, handle: handle, storage: storage, settingsDirectory: directory)
}
#else
private let federationCapabilities: [String] = []
private let syncServiceFactory: (@Sendable (CommunityEstateHost, URL) async throws -> any FirstPartyApplicationService)? = nil
#endif

#if canImport(MootProductDock)
import MootProductDock
private let productDockCapabilities: [String] = [ProductDock.capabilityToken]
private let stableFirstPartyProvider = FirstPartyProviderExecutor()
private func runResident() async -> (code: Int32, output: String) {
    await CommunityResidentMain.run(
        additionalCapabilities: eeExtraCapabilities,
        firstPartyToolHost: ProductDock.shared,
        firstPartyProvider: stableFirstPartyProvider,
        applicationServiceFactory: syncServiceFactory
    )
}
#else
private let productDockCapabilities: [String] = []
private let stableFirstPartyProvider = FirstPartyProviderExecutor()
private func runResident() async -> (code: Int32, output: String) {
    await CommunityResidentMain.run(
        additionalCapabilities: eeExtraCapabilities,
        firstPartyProvider: stableFirstPartyProvider,
        applicationServiceFactory: syncServiceFactory)
}
#endif

// Every descriptor-producing shell path must make the same edition claim.
// ProductDock is process infrastructure, not a resident-mode-only feature, so
// race/census probes and the real resident descriptor receive one exact list.
private let eeExtraCapabilities = federationCapabilities + productDockCapabilities

let exitCode = await DaemonShellMain.run(
    arguments: Array(CommandLine.arguments.dropFirst()),
    extraCapabilities: eeExtraCapabilities,
    residentActivate: runResident
)
exit(exitCode)
