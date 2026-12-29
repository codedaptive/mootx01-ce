// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).
// FreshConfigurationStartTests.swift
//
// Parity guard for the first start on an empty configuration directory.
//
// What it guards: a `ResidentHost` started through the production environment
// path (`ResidentHostConfig.fromEnvironment`) on a configuration directory that
// has never been used comes up and serves its read API. The store and the
// admin estates directory resolve beneath that directory, and nothing is written
// outside it.
//
// Why it exists: the start order (MOOT_MGR_SPEC §12) resolves the new-estate
// posture from the default estate and then deals with the estates directory's one
// key. On a fresh configuration directory there is no catalog, so the posture is
// encrypted (fail secure), and the start creates the key. The host uses ephemeral
// identity keys and in-memory database-key custody, not a `db.key` file. The key
// assertion reads the same in-memory items as the host. No `db.key` file appears
// under the configuration directory. The environment path resolves the production
// posture source and key-service coordinate without accessing a Keychain.
//
// Why the environment path and not the memberwise initializer: the environment
// path is the one `moot-mgr` runs in production. It fills `portFileURL` from
// `ResidentHost.defaultPortFileURL`, which reads
// `EstateCatalog.configurationDirectory`. The whole build, start, and stop run
// inside `EstateCatalog.$scopedConfigurationDirectory.withValue(scratch)`, so
// the port file lands in the scratch directory and never on the real machine.
//
// The host and the custody assertion share one in-memory item store.
//
// Why `/tmp` for the control socket: a Unix domain socket path is limited to
// 104 bytes. The default socket path sits beside the store, under the scratch
// directory. A UUID-named scratch directory under the macOS temporary directory
// can push that default past the limit, so the test sets the socket path
// explicitly in `/tmp`.

import Testing
import Foundation
import PersistenceKitSQLiteTestSupport
@testable import MootManager
@testable import MootManagerTestSupport
import MootProductIdentity
@_spi(Testing) import GeniusLocusKit
#if canImport(Security)
import PersistenceKitSQLite
#endif

// MARK: - Helpers

/// Thirty-two characters, so it clears the 16-character minimum that
/// `HTTPReadAPI.isAuthorized` requires before it honours a token.
private let freshConfigToken = "0123456789abcdef0123456789abcdef"

/// Create a new, empty scratch directory to serve as the configuration directory.
private func makeFreshScratchDirectory() throws -> URL {
    let dir = FileManager.default.temporaryDirectory
        .appendingPathComponent("moot-mgr-fresh-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    return dir
}

/// True when `child` resolves to `root` or to a path beneath it. Symlinks are
/// resolved on both sides first, because the temporary directory on macOS is
/// reached through `/var`, which is a link to `/private/var`.
private func isUnder(_ child: URL, _ root: URL) -> Bool {
    let r = root.resolvingSymlinksInPath().path
    let c = child.resolvingSymlinksInPath().path
    let prefix = r.hasSuffix("/") ? r : r + "/"
    return c == r || c.hasPrefix(prefix)
}

/// Every entry beneath `root`, directories included, as a list of last path
/// components. Walks the whole tree so a file written at any depth is found.
private func fileNamesBeneath(_ root: URL) -> [String] {
    guard let walker = FileManager.default.enumerator(
        at: root, includingPropertiesForKeys: nil
    ) else { return [] }
    var names: [String] = []
    for case let url as URL in walker {
        names.append(url.lastPathComponent)
    }
    return names
}

// MARK: - Fresh configuration start

struct FreshConfigurationStartTests {

    @Test("A start on a fresh, empty configuration directory serves")
    func startOnFreshConfigurationServes() async throws {
        let scratch = try makeFreshScratchDirectory()
        defer { try? FileManager.default.removeItem(at: scratch) }

        // Eight lowercase hex characters keep the socket path well under the
        // 104-byte UDS limit.
        let suffix = UUID().uuidString.prefix(8).lowercased()
        let socketPath = "/tmp/mm-fc-\(suffix).sock"

        // The environment map is injected, so the developer's shell variables
        // (for example MOOT_MGR_ESTATES_DIR) cannot change the outcome.
        let environment: [String: String] = [
            ResidentHostConfig.httpPortEnvKey: "0",
            ResidentHostConfig.controlSocketEnvKey: socketPath,
            ResidentHostConfig.controlTokenEnvKey: freshConfigToken,
        ]

        try await EstateCatalog.$scopedConfigurationDirectory.withValue(scratch) { () async throws -> Void in
            #expect(fileNamesBeneath(scratch).isEmpty, "scratch configuration directory must start empty")
            #expect(isUnder(EstateCatalog.configurationDirectory, scratch),
                    "the task-local scope must redirect the configuration directory")

            let production = ResidentHostConfig.fromEnvironment(
                environment, configurationDirectory: scratch)

            // The environment path resolves the default estate's posture and the
            // production key-service coordinate; the test stores the key in memory.
            #expect(production.postureSource == NewEstatePostureSource.defaultEstate,
                    "the environment path must read the default estate's posture")
            #expect(production.estateKeyService == MootProductIdentity.Keychain.estateKeyService,
                    "the environment path must use the production estate key service")

            // The fixture supplies its own coordinate for the in-memory key items.
            let config = ResidentHostConfig(
                manager: production.manager,
                httpPort: production.httpPort,
                controlToken: production.controlToken,
                controlSocketPath: production.controlSocketPath,
                estatesDirectory: production.estatesDirectory,
                httpPortExplicit: production.httpPortExplicit,
                portFileURL: production.portFileURL,
                httpMaxConnections: production.httpMaxConnections,
                daemonBase: production.daemonBase,
                estateKeyService: testEstateKeyService(for: production.estatesDirectory),
                postureSource: production.postureSource)

            // Path resolution: the store, the estates directory, and the port file
            // all sit beneath the scratch directory.
            #expect(isUnder(config.manager.storeURL, scratch),
                    "store must resolve under the scratch directory: \(config.manager.storeURL.path)")
            #expect(isUnder(config.estatesDirectory, scratch),
                    "estates directory must resolve under the scratch directory: \(config.estatesDirectory.path)")
            #expect(config.portFileURL.map { isUnder($0, scratch) } == true as Bool,
                    "port file must resolve under the scratch directory")

            let items = InMemoryDatabaseKeyStore.Items()
            let host = makeTestHost(
                config: config,
                items: items,
                startInstant: Date(timeIntervalSince1970: 1000),
                clock: { Date(timeIntervalSince1970: 2000) }
            )

            // The host is stopped on every path, including a failed start or a
            // failed request, so the store and the socket are always released
            // before the scratch directory is removed.
            var failure: Error?
            do {
                try await host.start()

                let port = await host.boundHTTPPort()
                #expect(port > 0, "an OS-assigned port must be bound after start")

                // A store-backed read: /api/config reads the stats store that
                // the fresh start has just opened.
                let response = try await loopbackHTTP(port: port, path: "/api/config")
                #expect(response.status == 200 as Int,
                        "GET /api/config on a fresh start must return 200, got \(response.status)")
                let json: [String: Any]? = try? JSONSerialization.jsonObject(with: Data(response.body.utf8)) as? [String: Any]
                #expect(json != nil, "GET /api/config must return a JSON object")
            } catch {
                failure = error
            }
            await host.stop()
            if let failure { throw failure }

            // After a clean start the store file exists beneath the scratch
            // directory.
            #expect(FileManager.default.fileExists(atPath: config.manager.storeURL.path),
                    "store file must exist after a fresh start")

            // No catalog exists on a fresh directory, so the posture resolved to
            // encrypted, and the start creates the estates directory's key in
            // the shared in-memory items. No `db.key` file appears under the
            // configuration directory. The start reads the catalog and never
            // creates it.
            #expect(!fileNamesBeneath(scratch).contains("db.key" as String),
                    "Swift custody is the Keychain: a start must not write a db.key file")
            #expect(!FileManager.default.fileExists(atPath: EstateCatalog.catalogURL.path),
                    "a start must read the estate catalog and never create it")
            #if canImport(Security)
            let store = InMemoryDatabaseKeyStore(
                service: config.estateKeyService,
                estateURL: EstateKeyCustody.keyDirectory(for: config.estatesDirectory),
                items: items)
            let key = try #require(try store.loadExistingKey(),
                                   "an unreadable posture is encrypted, so the start must create the estate key")
            #expect(key.count == KeychainKeyStore.keyByteCount)
            #endif
        }
    }
}
