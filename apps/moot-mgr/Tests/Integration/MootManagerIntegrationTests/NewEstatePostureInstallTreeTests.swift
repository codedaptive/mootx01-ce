#if canImport(Security)
import Foundation
import Testing
@testable import MootManager
@testable import MootManagerTestSupport
@_spi(Testing) import GeniusLocusKit

@Suite("NewEstatePosture: install tree")
struct NewEstatePostureInstallTreeTests {
    @Test func installTreeRefusesSqliteCreate() async throws {
        try await withPostureFixture { fx in
            let tree = fx.scratch.appendingPathComponent(".mootx01", isDirectory: true)
            let estates = tree.appendingPathComponent("estates", isDirectory: true)
            let admin = makeTestAdmin(estatesDirectory: estates, cacheConfig: .disabled,
                                      postureSource: .encrypted, keychainService: fx.service, items: fx.items)
            let thrown = await EstateCatalog.$scopedInstallTreeHome.withValue(fx.scratch) {
                await thrownError {
                    _ = try await admin.provision(provisionRequest(backend: "SQLite"),
                                                  now: Date(timeIntervalSince1970: 1_765_000_000))
                }
            }
            let refusal = try #require(thrown as? AdminError)
            guard case .insideInstallTree(refusal: .insideInstallTree(let path, let refusedTree)) = refusal else {
                Issue.record("expected install tree refusal, got \(refusal)")
                return
            }
            #expect(namesSameDirectory(path.path, estates))
            #expect(namesSameDirectory(refusedTree.path, tree))
            #expect(HTTPReadAPI.adminErrorDetail(refusal)
                    == "refused: \(estates.path) is inside \(tree.path), which uninstall removes; choose a path outside it")
            #expect(fx.items.count(service: fx.service) == 0)
            #expect(!FileManager.default.fileExists(atPath: tree.path))
            #expect(!FileManager.default.fileExists(atPath: estates.path))
            #expect(estateFileNames(in: estates).isEmpty)
        }
    }

    @Test func installTreeVerbRefusesSqliteCreate() async throws {
        try await withPostureFixture { fx in
            let tree = fx.scratch.appendingPathComponent(".mootx01", isDirectory: true)
            let estates = tree.appendingPathComponent("estates", isDirectory: true)
            let admin = makeTestAdmin(estatesDirectory: estates, cacheConfig: .disabled,
                                      postureSource: .encrypted, keychainService: fx.service, items: fx.items)
            let manager = MootManager(config: ManagerConfig(storeURL: fx.scratch.appendingPathComponent("stats.sqlite")))
            let api = HTTPReadAPI(manager: manager, port: 0, controlToken: postureToken,
                                  startInstant: Date(timeIntervalSince1970: 1000),
                                  clock: { Date(timeIntervalSince1970: 2000) }, admin: admin)
            let request = try JSONEncoder().encode(provisionRequest(backend: "SQLite"))
            let response = await EstateCatalog.$scopedInstallTreeHome.withValue(fx.scratch) {
                await api.applyControl(path: "/api/control/estate/provision", body: request)
            }
            #expect(response.ok == false)
            let body = try #require(JSONSerialization.jsonObject(with: response.json) as? [String: Any])
            #expect(body["ok"] as? Bool == false)
            #expect(body["detail"] as? String
                    == "refused: \(estates.path) is inside \(tree.path), which uninstall removes; choose a path outside it")
            #expect(fx.items.count(service: fx.service) == 0)
            #expect(!FileManager.default.fileExists(atPath: tree.path))
        }
    }

    @Test func installTreeHostStartIsNotRefused() async throws {
        try await withPostureFixture { fx in
            let estates = fx.scratch.appendingPathComponent(".mootx01/estates", isDirectory: true)
            try await EstateCatalog.$scopedInstallTreeHome.withValue(fx.scratch) {
                try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                    try writeDefaultCatalog(encryption: .plaintext)
                    try await withStartedHost(hostConfig(fx, posture: .defaultEstate, estates: estates), items: fx.items) {}
                    #expect(fx.items.count(service: fx.service) == 0)
                }
            }
        }
    }

    @Test func installTreeRefusesRelativeEstatesDirectory() async throws {
        try await withPostureFixture { fx in
            let home = URL(fileURLWithPath: FileManager.default.currentDirectoryPath, isDirectory: true)
            let tree = home.appendingPathComponent(".mootx01", isDirectory: true)
            let name = "estates-\(UUID().uuidString)"
            let relative = try #require(URL(string: ".mootx01/\(name)"))
            #expect(relative.path == ".mootx01/\(name)")
            let estates = tree.appendingPathComponent(name, isDirectory: true)
            defer { try? FileManager.default.removeItem(at: estates) }
            let admin = makeTestAdmin(estatesDirectory: relative, cacheConfig: .disabled,
                                      postureSource: .encrypted, keychainService: fx.service, items: fx.items)
            let thrown = await EstateCatalog.$scopedInstallTreeHome.withValue(home) {
                await thrownError {
                    _ = try await admin.provision(provisionRequest(backend: "SQLite"),
                                                  now: Date(timeIntervalSince1970: 1_765_000_000))
                }
            }
            let refusal = try #require(thrown as? AdminError)
            guard case .insideInstallTree(refusal: .insideInstallTree(let path, let refusedTree)) = refusal else {
                Issue.record("expected install tree refusal, got \(refusal)")
                return
            }
            #expect(namesSameDirectory(path.path, estates))
            #expect(namesSameDirectory(refusedTree.path, tree))
            #expect(HTTPReadAPI.adminErrorDetail(refusal)
                    == "refused: \(estates.path) is inside \(tree.path), which uninstall removes; choose a path outside it")
            #expect(fx.items.count(service: fx.service) == 0)
            #expect(!FileManager.default.fileExists(atPath: estates.path))
            #expect(estateFileNames(in: estates).isEmpty)
        }
    }

    @Test func installTreeSkipsInMemoryCreate() async throws {
        try await withPostureFixture { fx in
            try await withSharedIntellectusLock {
                let estates = fx.scratch.appendingPathComponent(".mootx01/estates", isDirectory: true)
                let admin = makeTestAdmin(estatesDirectory: estates, cacheConfig: .disabled,
                                          postureSource: .encrypted, keychainService: fx.service, items: fx.items)
                let result = try await EstateCatalog.$scopedInstallTreeHome.withValue(fx.scratch) {
                    try await admin.provision(provisionRequest(backend: "InMemory"),
                                              now: Date(timeIntervalSince1970: 1_765_000_000))
                }
                #expect(result.ok)
                #expect(!FileManager.default.fileExists(atPath: estates.path))
                #expect(fx.items.count(service: fx.service) == 0)
            }
        }
    }

    @Test func installTreeAllowsOutsideCreate() async throws {
        try await withPostureFixture { fx in
            try await withSharedIntellectusLock {
                let home = fx.scratch.appendingPathComponent("other-home", isDirectory: true)
                let admin = makeAdmin(fx, posture: .encrypted)
                let result = try await EstateCatalog.$scopedInstallTreeHome.withValue(home) {
                    try await admin.provision(provisionRequest(backend: "SQLite"),
                                              now: Date(timeIntervalSince1970: 1_765_000_000))
                }
                #expect(result.ok)
                #expect(estateFileNames(in: fx.estates).count == 1)
            }
        }
    }
}
#endif
