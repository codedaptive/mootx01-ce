#if os(macOS)
import Foundation
import os

extension MootAIModelChild {
    func moveUpIfCompiled(_ response: MootAIProtocol.Response) {
        guard let unit = response.loadState?.first(where: { $0.model == model })?.moveUpUnit else { return }
        let move = MootAIMoveUp.restart(movingUpTo: unit, requested: requestedUnit, gpuFirst: !gpuFirst.isEmpty)
        guard move.restart else { return }
        startUnit = move.startUnit
        restartDue = true
        MootAIChild.log.notice("mootai: \(self.model, privacy: .public) has its compiled entry on \(unit.rawValue, privacy: .public); restarting it there between requests")
    }
}
#endif
