#if DEBUG
extension ForegroundGate {
    @TaskLocal static var dutySettleProbe: (@Sendable () -> Void)?
}
#endif
