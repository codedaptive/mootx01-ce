// MootProductIdentityTests.swift
//
// The shared fixture pins the listed constants. Normalisation checks cover
// both roots, lowercase values except preference keys, root continuations,
// root-named folders, storage names, release URLs, Bonjour types and the URL
// scheme.

import Foundation
import Testing
@testable import MootProductIdentity

/// Returns the normalisation rules a constant breaks, in rule order.
fileprivate func normalisationViolations(path: [String], value: String) -> [String] {
    let roots = [MootProductIdentity.productRoot, MootProductIdentity.vendorRoot]
    let word = String(MootProductIdentity.productRoot.split(separator: ".").last!)
    let category = path.first
    let name = path.dropFirst().first
    let isRootNamedFolder = path == ["storage", "applicationSupportFolder"] || path == ["storage", "latticeFolder"]
    let isBonjourType = path == ["services", "bonjourServiceType"] || path == ["services", "federationBonjourServiceType"]
    let isURLScheme = path == ["services", "urlScheme"]
    var violations: [String] = []

    func rooted(_ candidate: String) -> Bool {
        roots.contains { candidate == $0 || candidate.hasPrefix($0 + ".") }
    }

    if value != value.lowercased(), category != "preferences" {
        violations.append("lowercase")
    }
    if category == "settings", !value.hasPrefix("https://github.com/codedaptive/mootx01-ce/releases/download/") {
        violations.append("releaseURL")
    }
    if category == "storage", name != "applicationSupportFolder", name != "latticeFolder", value.contains("/") {
        violations.append("storageName")
    }
    if isRootNamedFolder, !rooted(value) {
        violations.append("rootNamedFolder")
    }
    if isBonjourType {
        let prefix = "_\(word)-"
        let suffix = "._tcp"
        let service = value.dropFirst(prefix.count).dropLast(suffix.count)
        let isQualifiedType = value.hasPrefix(prefix) && value.hasSuffix(suffix) && !service.isEmpty &&
            service.utf8.allSatisfy { byte in
                (byte >= 97 && byte <= 122) || (byte >= 48 && byte <= 57)
            }
        if value != "_\(word)._tcp", !isQualifiedType {
            violations.append("bonjourType")
        }
    }
    if isURLScheme, value != word {
        violations.append("urlScheme")
    }
    if category != "settings", category != "storage", !isBonjourType, !isURLScheme {
        let stripped = value.hasPrefix("group.") ? String(value.dropFirst("group.".count)) : value
        if !rooted(stripped) {
            violations.append("rootContinuation")
        }
    }
    return violations
}

@Suite("MootProductIdentity")
struct MootProductIdentityTests {

    private func fixture() throws -> [String: Any] {
        let url = try #require(Bundle.module.url(forResource: "product_identity", withExtension: "json"))
        let object = try JSONSerialization.jsonObject(with: Data(contentsOf: url))
        return try #require(object as? [String: Any])
    }

    private func string(_ fixture: [String: Any], _ path: [String]) throws -> String {
        var node: Any = fixture
        for key in path {
            node = try #require((node as? [String: Any])?[key], "fixture path \(path.joined(separator: "."))")
        }
        return try #require(node as? String)
    }

    /// Constants by fixture path; the Keychain literal test pins two values independently.
    private static let constants: [(path: [String], value: String)] = [
        (["productRoot"], MootProductIdentity.productRoot),
        (["vendorRoot"], MootProductIdentity.vendorRoot),
        (["storage", "applicationSupportFolder"], MootProductIdentity.Storage.applicationSupportFolder),
        (["storage", "unixDataFolder"], MootProductIdentity.Storage.unixDataFolder),
        (["storage", "latticeFolder"], MootProductIdentity.Storage.latticeFolder),
        (["storage", "catalogFile"], MootProductIdentity.Storage.catalogFile),
        (["storage", "databasesFolder"], MootProductIdentity.Storage.databasesFolder),
        (["storage", "defaultEstateName"], MootProductIdentity.Storage.defaultEstateName),
        (["storage", "estateDatabaseFile"], MootProductIdentity.Storage.estateDatabaseFile),
        (["storage", "communityDaemonFolder"], MootProductIdentity.Storage.communityDaemonFolder),
        (["storage", "identityFolder"], MootProductIdentity.Storage.identityFolder),
        (["logging", "subsystem"], MootProductIdentity.Logging.subsystem),
        (["services", "daemonLabel"], MootProductIdentity.Services.daemonLabel),
        (["services", "managerLabel"], MootProductIdentity.Services.managerLabel),
        (["services", "contractHostOwner"], MootProductIdentity.Services.contractHostOwner),
        (["services", "daemonProviderLaunchAgentLabel"], MootProductIdentity.Services.daemonProviderLaunchAgentLabel),
        (["services", "bonjourServiceType"], MootProductIdentity.Services.bonjourServiceType),
        (["services", "federationBonjourServiceType"], MootProductIdentity.Services.federationBonjourServiceType),
        (["services", "urlScheme"], MootProductIdentity.Services.urlScheme),
        (["keychain", "estateKeyService"], MootProductIdentity.Keychain.estateKeyService),
        (["keychain", "sharedAccessGroup"], MootProductIdentity.Keychain.sharedAccessGroup),
        (["keychain", "estateIdentityService"], MootProductIdentity.Keychain.estateIdentityService),
        (["keychain", "lanCredentialService"], MootProductIdentity.Keychain.lanCredentialService),
        (["keychain", "daemonAuthService"], MootProductIdentity.Keychain.daemonAuthService),
        (["keychain", "daemonProofService"], MootProductIdentity.Keychain.daemonProofService),
        (["keychain", "crossInstallCustodyProofService"], MootProductIdentity.Keychain.crossInstallCustodyProofService),
        (["keychain", "secretSyncSigningHandleService"], MootProductIdentity.Keychain.secretSyncSigningHandleService),
        (["keychain", "secretSyncAgreementHandleService"], MootProductIdentity.Keychain.secretSyncAgreementHandleService),
        (["keychain", "secretSyncProtectedHeadService"], MootProductIdentity.Keychain.secretSyncProtectedHeadService),
        (["keychain", "syncTierServicePrefix"], MootProductIdentity.Keychain.syncTierService("")),
        (["keychain", "syncTierAccessGroup"], MootProductIdentity.Keychain.syncTierAccessGroup),
        (["keychain", "estateSurgeryCloneRecipientService"], MootProductIdentity.Keychain.estateSurgeryCloneRecipientService),
        (["apple", "appGroup"], MootProductIdentity.Apple.appGroup),
        (["apple", "spotlightDomain"], MootProductIdentity.Apple.spotlightDomain),
        (["apple", "miningRefreshTaskIdentifier"], MootProductIdentity.Apple.miningRefreshTaskIdentifier),
        (["apple", "shareErrorDomain"], MootProductIdentity.Apple.shareErrorDomain),
        (["apple", "bundleIdentifiers", "macOSApp"], MootProductIdentity.Apple.BundleIdentifiers.macOSApp),
        (["apple", "bundleIdentifiers", "iOSApp"], MootProductIdentity.Apple.BundleIdentifiers.iOSApp),
        (["apple", "bundleIdentifiers", "communityMacOSApp"], MootProductIdentity.Apple.BundleIdentifiers.communityMacOSApp),
        (["apple", "bundleIdentifiers", "daemonProvider"], MootProductIdentity.Apple.BundleIdentifiers.daemonProvider),
        (["apple", "bundleIdentifiers", "daemonHelper"], MootProductIdentity.Apple.BundleIdentifiers.daemonHelper),
        (["apple", "bundleIdentifiers", "daemonProofHost"], MootProductIdentity.Apple.BundleIdentifiers.daemonProofHost),
        (["apple", "bundleIdentifiers", "custodyProofSandboxHelper"], MootProductIdentity.Apple.BundleIdentifiers.custodyProofSandboxHelper),
        (["apple", "bundleIdentifiers", "custodyProofDeveloperIDDaemon"], MootProductIdentity.Apple.BundleIdentifiers.custodyProofDeveloperIDDaemon),
        (["preferences", "residency"], MootProductIdentity.Preferences.residency),
        (["preferences", "gatewayHasCompletedOnboarding"], MootProductIdentity.Preferences.gatewayHasCompletedOnboarding),
        (["preferences", "gatewayIsAdvancedMode"], MootProductIdentity.Preferences.gatewayIsAdvancedMode),
        (["preferences", "gatewayShowQuickCapture"], MootProductIdentity.Preferences.gatewayShowQuickCapture),
        (["preferences", "portableOnPowerOnly"], MootProductIdentity.Preferences.portableOnPowerOnly),
        (["preferences", "portableServiceName"], MootProductIdentity.Preferences.portableServiceName),
        (["queues", "ariaHTTPAccept"], MootProductIdentity.Queues.ariaHTTPAccept),
        (["queues", "ariaHTTPRawRead"], MootProductIdentity.Queues.ariaHTTPRawRead),
        (["queues", "managerControlChannelAccept"], MootProductIdentity.Queues.managerControlChannelAccept),
        (["queues", "managerHTTPReadAPIAccept"], MootProductIdentity.Queues.managerHTTPReadAPIAccept),
        (["queues", "lanDiscovery"], MootProductIdentity.Queues.lanDiscovery),
        (["queues", "lanBrowser"], MootProductIdentity.Queues.lanBrowser),
        (["settings", "defaultModelsReleaseCatalogURL"], MootProductIdentity.Settings.defaultModelsReleaseCatalogURL),
    ]

    @Test func constantsMatchTheSharedFixture() throws {
        let f = try fixture()
        for constant in Self.constants {
            #expect(try string(f, constant.path) == constant.value, "\(constant.path.joined(separator: "."))")
        }
    }

    /// The fixture leaves and the hand-maintained constant paths must agree.
    @Test func everyFixtureLeafIsAConstant() throws {
        func leaves(_ node: Any, _ prefix: [String]) -> [[String]] {
            guard let object = node as? [String: Any] else { return [prefix] }
            return object.keys.sorted().flatMap { leaves(object[$0]!, prefix + [$0]) }
        }
        let fixtureLeaves = Set(leaves(try fixture(), []).map { $0.joined(separator: ".") })
        let constantPaths = Set(Self.constants.map { $0.path.joined(separator: ".") })
        #expect(fixtureLeaves == constantPaths, "fixture leaves and constants differ: \(fixtureLeaves.symmetricDifference(constantPaths).sorted())")
    }

    @Test func everyReverseDomainFixtureValueIsHyphenFree() throws {
        let f = try fixture()
        let productRoot = try string(f, ["productRoot"])
        let vendorRoot = try string(f, ["vendorRoot"])
        var violations: [String] = []

        func visit(_ node: Any, path: [String]) {
            if let object = node as? [String: Any] {
                for (key, child) in object {
                    visit(child, path: path + [key])
                }
            } else if let array = node as? [Any] {
                for (index, child) in array.enumerated() {
                    visit(child, path: path + [String(index)])
                }
            } else if let value = node as? String {
                // I-5 preserves only stored vendor Keychain identifiers.
                if path.first == "keychain",
                   value == vendorRoot || value.hasPrefix(vendorRoot + ".") {
                    return
                }
                let stripped = value.hasPrefix("group.") ? String(value.dropFirst("group.".count)) : value
                let isReverseDomain = [productRoot, vendorRoot].contains {
                    stripped == $0 || stripped.hasPrefix($0 + ".")
                }
                if isReverseDomain && value.contains("-") {
                    violations.append(path.joined(separator: "."))
                }
            }
        }

        visit(f, path: [])
        violations.sort()
        #expect(violations.isEmpty, "hyphenated reverse-domain fixture paths: \(violations)")
    }

    @Test func everyValueIsNormalisedUnderARoot() {
        let violations = Self.constants.compactMap { constant -> String? in
            let rules = normalisationViolations(path: constant.path, value: constant.value)
            guard !rules.isEmpty else { return nil }
            return "\(constant.path.joined(separator: "."))=\(constant.value): \(rules.joined(separator: ", "))"
        }
        #expect(violations.isEmpty, "normalisation violations:\n\(violations.joined(separator: "\n"))")
    }

    /// Broken forms report exactly their named rule; valid special forms report none.
    @Test func normalisationRuleRejectsEachBrokenForm() {
        let vectors: [(path: String, value: String, expected: [String])] = [
            ("queues.lanDiscovery", "com.mootx01.LanDiscovery", ["lowercase"]),
            ("services.daemonLabel", "com.mootx01x.daemon", ["rootContinuation"]),
            ("storage.latticeFolder", "mootx01-lattice", ["rootNamedFolder"]),
            ("services.bonjourServiceType", "mootx01", ["bonjourType"]),
            ("services.urlScheme", "_mootx01._tcp", ["urlScheme"]),
            ("storage.catalogFile", "a/b", ["storageName"]),
            ("settings.defaultModelsReleaseCatalogURL", "https://example.com/catalog.json", ["releaseURL"]),
            ("preferences.gatewayIsAdvancedMode", "com.mootx01.gateway.isAdvancedMode", []),
            ("apple.appGroup", "group.com.codedaptive.mootx01", []),
            ("services.federationBonjourServiceType", "_mootx01-fed._tcp", []),
            ("services.urlScheme", "mootx01", []),
        ]
        for vector in vectors {
            let path = vector.path.split(separator: ".").map(String.init)
            #expect(normalisationViolations(path: path, value: vector.value) == vector.expected,
                    "\(vector.path)=\(vector.value)")
        }
    }

}
