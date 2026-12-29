import Foundation
import MootCommunityGateway

@MainActor
extension CommunityAppModel {
    /// Keep estate identity and the hosted-estates listing bound to the daemon.
    /// The scene owns this task, so closing it cancels the loop. Each healthy
    /// five-second ping refreshes the listing; a failed ping discards it and
    /// the caller before reconnecting. There is no embedded fallback.
    public func maintainConnection() async {
        await start()
        while !Task.isCancelled {
            do {
                try await Task.sleep(for: .seconds(5))
            } catch {
                return
            }
            guard !Task.isCancelled else { return }

            if let bridge, case .ready = connectionState {
                let ping = await bridge.call(method: "ping", params: nil)
                if ping.isError {
                    await start()
                } else {
                    await refreshHostedEstates()
                }
            } else {
                await start()
            }
        }
    }

    /// Re-run the authenticated connection ceremony after setup reports a
    /// ready receipt. The daemon must republish and prove the same estate
    /// identity before the main content surface opens.
    public func setupBecameReady() async {
        guard case .ready = setupModel.state else { return }
        await start()
    }
}
