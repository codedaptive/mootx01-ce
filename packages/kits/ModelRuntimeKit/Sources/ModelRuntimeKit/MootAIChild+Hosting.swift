#if os(macOS)
import Foundation

extension MootAIChild {
    public func host(_ change: (inout MootAIHosting) -> Void) async {
        var next = hosting
        change(&next)
        guard next != hosting else { return }
        hosting = next
        for (key, part) in hostedParts {
            await modelChild(key.model, startUnit: key.startUnit)?.host(part.of(hosting))
        }
    }

    public func currentHosting() -> MootAIHosting { hosting }

    public func childLaunches() async -> UInt64 {
        var launches: UInt64 = 0
        for child in modelChildrenInKeyOrder() { launches += await child.childLaunches() }
        return launches
    }

    @discardableResult
    public func stopIfUnused() async -> Bool {
        var stopped = false
        for child in modelChildrenInKeyOrder() {
            if await child.stopIfUnused() { stopped = true }
        }
        return stopped
    }
}
#endif
