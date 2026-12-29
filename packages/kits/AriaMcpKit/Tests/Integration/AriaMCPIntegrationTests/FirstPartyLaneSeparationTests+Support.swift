// FirstPartyLaneSeparationTests harness: a dispatcher, a first-party auth server and a
// loopback server with the lane armed or dark. The raw client is send.swift.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import LoopbackHTTP
import ServingLib
@_spi(FirstPartyTestRoot) @testable import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension FirstPartyLaneSeparationTests {

    func makeDispatcher() async throws -> ARIA_MCPDispatcher {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-lane-separation-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000)
        )
        return ARIA_MCPDispatcher(
            info: ARIA_MCPDispatcher.ServerInfo(name: "ARIA_MCP", version: "1.1.0"),
            tooling: ToolDispatcher(kit: kit, handle: handle)
        )
    }

    func makeAuth(_ descriptor: FirstPartyDescriptor) -> FirstPartyAuthServer {
        let clock = ManualClock()
        let counter = RandomCounter()
        return FirstPartyAuthServer(
            testRoot: Vectors.fixedRoot,
            descriptor: descriptor, serverName: "ARIA_MCP",
            now: { clock.seconds }, randomBytes: { counter.next($0) }
        )
    }

    func serve(
        _ dispatcher: ARIA_MCPDispatcher, auth: FirstPartyAuthServer?
    ) throws -> (port: UInt16, stop: () -> Void) {
        let server = HTTPServer(dispatcher: dispatcher, port: 0, firstPartyAuth: auth)
        let (listenFD, port) = try server.bind()
        let captured = auth
        let thread = Thread {
            while let cfd = POSIXSocket.acceptOne(listenFD) {
                Task {
                    await HTTPServer.serve(
                        cfd, dispatcher: dispatcher, maxBodyBytes: 4 * 1024 * 1024,
                        sseGate: globalSSEConcurrencyGate, firstPartyAuth: captured
                    )
                }
            }
        }
        thread.name = "aria-mcp.http.lane-separation.test.accept"
        thread.start()
        return (port, { close(listenFD) })
    }
}
