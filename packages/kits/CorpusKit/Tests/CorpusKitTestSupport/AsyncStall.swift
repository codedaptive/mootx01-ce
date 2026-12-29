// An async call that stalls until the test releases it, with latches marking its start and
// finish. Shared by the unit and integration Core AI call gate suites.
public struct AsyncStall: Sendable {
    public let started = Latch()
    public let release = Latch()
    public let finished = Latch()

    public init() {}

    public func wait() async {
        await started.open()
        await release.wait()
        await finished.open()
    }

    public func end() async {
        await release.open()
        await finished.wait()
    }
}
