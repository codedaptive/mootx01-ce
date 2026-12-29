#if DEBUG
extension ForegroundGate {
    @TaskLocal static var rootRebuildStepProbe: (@Sendable () -> Void)?
}
#endif
