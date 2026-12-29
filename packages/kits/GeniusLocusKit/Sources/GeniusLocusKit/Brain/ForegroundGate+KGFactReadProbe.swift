#if DEBUG
extension ForegroundGate {
    /// Test seam: called with the gate's busy state at each kg-fact read made in the bound task.
    @TaskLocal static var kgFactReadProbe: (@Sendable (Bool) -> Void)?
}
#endif
