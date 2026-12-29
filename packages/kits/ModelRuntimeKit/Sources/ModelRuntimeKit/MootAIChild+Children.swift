#if os(macOS)
import Foundation

extension MootAIChild {
    nonisolated func modelChild(_ model: String, startUnit: ModelComputeUnit? = nil) -> MootAIModelChild? {
        children.withLock { $0[MootAIChildKey(model: model, startUnit: startUnit)] }
    }

    nonisolated func modelChild(creating model: String, startUnit: ModelComputeUnit? = nil) -> MootAIModelChild {
        let key = MootAIChildKey(model: model, startUnit: startUnit)
        return children.withLock { children in
            if let child = children[key] { return child }
            let child = MootAIModelChild(model: model, requestedUnit: key.startUnit, executableURL: executableURL,
                                         argumentsPrefix: argumentsPrefix, limits: limits, uptime: uptime,
                                         onChildDeath: onChildDeath, requestIDs: requestIDs)
            children[key] = child
            return child
        }
    }

    nonisolated func modelChildrenInKeyOrder() -> [MootAIModelChild] {
        children.withLock { children in children.keys.sorted().compactMap { children[$0] } }
    }
}
#endif
