import Foundation
import AriaMCP
import CorpusKit
import CorpusKitProviders
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitPostgreSQL
import SynapseKit
import AriaResident

extension AriaMCPMain {
    static func run() async {
        let arguments: Arguments
        do {
            arguments = try Arguments(Array(CommandLine.arguments.dropFirst()))
        } catch {
            fputs("ARIA_MCP fatal: \(error)\n", stderr)
            exit(Arguments.usageExitCode)
        }
        if arguments.help {
            print(Arguments.usage)
            return
        }
        let now = Date()

        let environment = ProcessInfo.processInfo.environment
        let frozen = EstatePosture.resolve(frozenFlag: false, environment: environment) == .frozen
        if let refusal = AriaMCPMain.frozenInMemoryOrHTTPRefusal(
            frozen: frozen, inMemory: arguments.inMemory, httpPort: environment["MOOTX01_HTTP_PORT"]
        ) {
            fputs("\(refusal)\n", stderr)
            exit(1)
        }
        let httpPort: UInt16?
        switch AriaResident.parseHTTPPort(banner: "ARIA_MCP", raw: environment["MOOTX01_HTTP_PORT"]) {
        case .refused(let refusal):
            fputs("\(refusal.message)\n", stderr)
            exit(1)
        case .unset:
            httpPort = nil
        case .port(let port):
            httpPort = port
        }

        let catalog = AriaMCPMain.openCatalog(selecting: arguments.db, frozen: frozen)
        let estate = catalog.active
        let registered = AriaMCPMain.isRegisteredOpening(kind: estate.kind, inMemory: arguments.inMemory)

        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-owner")
        let identityKeyStore: (any EstateIdentityKeyStore)? =
            registered ? nil : InMemoryEstateIdentityKeyStore()

        let resolved = await AriaMCPMain.resolveStorage(
            inMemory: arguments.inMemory, estate: estate, registered: registered, frozen: frozen)

        await kit.setModelDirectoryResolver(
            BundledModelDirectoryResolver(dataDirectory: EstateCatalog.configurationDirectory))

        let handle: EstateHandle
        do {
            handle = try await AriaMCPMain.openEstate(
                kit: kit, storage: resolved.storage, owner: owner, identityKeyStore: identityKeyStore,
                registered: registered, frozen: frozen, now: now)
        } catch {
            Logging.stderr.log("ARIA_MCP fatal: failed to open estate: \(redactPostgresSecrets("\(error)", connectionString: resolved.redactedSecret))")
            exit(1)
        }

        await AriaMCPMain.wireSemanticRecall(
            kit: kit, handle: handle, storage: resolved.storage, formatStep: resolved.formatStep,
            newEstateEncryption: resolved.newEstateEncryption, estate: estate, frozen: frozen,
            redactedSecret: resolved.redactedSecret, now: now)

        await AriaMCPMain.seedChartersIfRegistered(
            kit: kit, handle: handle, registered: registered, frozen: frozen,
            redactedSecret: resolved.redactedSecret, now: now, warn: Logging.stderr.log)

        let info = ARIA_MCPDispatcher.ServerInfo(name: "ARIA_MCP", version: "0.1.0")
        let tooling = ToolDispatcher(kit: kit, handle: handle, serverIdentity: "aria-mcp-server")
        let dispatcher = ARIA_MCPDispatcher(info: info, tooling: tooling)

        if let httpPort {
            await AriaMCPMain.listenHTTP(
                port: httpPort, dispatcher: dispatcher, kit: kit, handle: handle,
                registered: registered, now: now, connectionSecret: resolved.redactedSecret, log: Logging.stderr.log)
        } else {
            await AriaMCPMain.listenStdio(dispatcher: dispatcher, log: Logging.stderr.log)
        }
    }
}
