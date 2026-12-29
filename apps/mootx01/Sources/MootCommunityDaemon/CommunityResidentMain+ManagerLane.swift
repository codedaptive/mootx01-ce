import Foundation
import AriaMCP
import GeniusLocusKit
import AriaResident

extension CommunityResidentMain {
    static func startManagerLane(
        gate: ManagerLaneGate,
        dispatcher: ARIA_MCPDispatcher,
        firstPartyAuth: FirstPartyAuthServer,
        estateKit: GeniusLocusKit,
        roster: [EstateHostStatus],
        writeUnavailableLine: (String) -> Void = { line in
            try? FileHandle.standardError.write(contentsOf: Data(line.utf8))
        }
    ) async -> ManagerLaneListener? {
        do {
            let capability = try await firstPartyAuth.managerLaneCapability()
            let backend = ManagerLaneAriaBackend(
                managerLane: dispatcher.managerLane(capability, foregroundGate: estateKit.foregroundGate),
                estateKit: estateKit, estateHosts: roster)
            let listener = ManagerLaneListener(
                router: ManagerLaneRouter(gate: gate, backend: backend),
                portFileDirectory: EstateCatalog.configurationDirectory)
            _ = try listener.start()
            return listener
        } catch {
            writeUnavailableLine("manager lane unavailable: \(error)\n")
            return nil
        }
    }
}
