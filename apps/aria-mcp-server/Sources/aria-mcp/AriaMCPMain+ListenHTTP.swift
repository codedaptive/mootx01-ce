import AriaMCP
import AriaResident
import Foundation
import GeniusLocusKit

extension AriaMCPMain {
    static func listenHTTP(
        port: UInt16, dispatcher: ARIA_MCPDispatcher, kit: GeniusLocusKit,
        handle: EstateHandle, registered: Bool, now: Date, connectionSecret: String?,
        log: @Sendable (String) -> Void
    ) async {
        let statsStorePath = registered ? AriaResident.statsStorePath(useDefault: true) : nil
        let config = AriaResident.ResidentConfig(
            port: port,
            maxBodyBytes: AriaResident.httpMaxBodyBytes(),
            brainTickMs: AriaResident.brainTickMs(),
            monitoringPollMs: AriaResident.monitoringPollMs(),
            statsStorePath: statsStorePath,
            vaultPath: AriaResident.vaultPath(),
            vaultEstatePollSeconds: AriaResident.vaultEstatePollSeconds()
        )
        let gateSuffix = (statsStorePath != nil) ? " + monitoring gate" : ""
        log("ARIA_MCP ready (\(dispatcher.tools.count) tools, HTTP transport + autonomic governor\(gateSuffix))")
        do {
            try await AriaResident.runResidentDaemon(
                dispatcher: dispatcher, kit: kit, handle: handle, config: config,
                now: now, connectionSecret: connectionSecret
            )
        } catch {
            fputs("ARIA_MCP fatal: cannot bind HTTP transport on 127.0.0.1:\(port): \(error)\n", stderr)
            exit(1)
        }
        log("ARIA_MCP exiting (HTTP transport stopped)")
    }
}
