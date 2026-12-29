// HTTPServer+Serve.swift

import Foundation
import GeniusLocusKit
import LoopbackHTTP
import ServingLib
import Synchronization

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension HTTPServer {
    static func serve(
        _ fd: Int32,
        dispatcher: ARIA_MCPDispatcher,
        maxBodyBytes: Int,
        topologyReader: (@Sendable (String?) async -> Data?)? = nil,
        gate: ConcurrencyGate = globalConcurrencyGate,
        sseGate: ConcurrencyGate = globalSSEConcurrencyGate,
        firstPartyAuth: FirstPartyAuthServer? = nil,
        applicationService: (any FirstPartyApplicationService)? = nil,
        estateHosts: [EstateHostStatus] = [],
        estateKit: GeniusLocusKit? = nil,
        managerSetupWindowOpener: (any ManagerSetupWindowOpener)? = nil
    ) async {
        await gate.waitForSlot()

        let inFlight = globalInflightCounter.add(1, ordering: .relaxed).newValue
        updateInflightHighWater(inFlight)

        var normalSlotReleased = false
        defer {
            if !normalSlotReleased {
                _ = globalInflightCounter.add(-1, ordering: .relaxed)
                gate.release()
            }
        }

        let startNs = clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW)

        defer {
            close(fd)
            let elapsed = Int(clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW) - startNs)
            recordLatencyNs(elapsed)
        }

        guard let raw = await Self.readRawRequestOffPool(fd: fd, maxBodyBytes: maxBodyBytes),
              let request = Self.legacyCollapsedRequest(raw, maxBodyBytes: maxBodyBytes) else { return }

        guard isLoopbackHost(request.headers["host"]), isOriginAllowed(request.origin) else {
            await Self.serveRefusal(fd, request: request, dispatcher: dispatcher)
            return
        }

        if let firstPartyAuth, isFirstPartyTarget(request.path, profile: .mootx01) {
            await Self.serveFirstParty(
                fd, raw: raw, maxBodyBytes: maxBodyBytes,
                dispatcher: dispatcher, auth: firstPartyAuth,
                applicationService: applicationService,
                estateHosts: estateHosts, estateKit: estateKit,
                managerSetupWindowOpener: managerSetupWindowOpener
            )
            return
        }

        if Self.isEventStreamRequest(request) {
            normalSlotReleased = true
            _ = globalInflightCounter.add(-1, ordering: .relaxed)
            gate.release()
            await Self.serveEventStream(fd, sseGate: sseGate)
            return
        }

        let response = await route(
            request, dispatcher: dispatcher.publicLane, topologyReader: topologyReader,
            estateHosts: estateHosts
        )
        Self.recordResponseCounters(status: response.status)
        response.send(fd: fd)
    }
}
