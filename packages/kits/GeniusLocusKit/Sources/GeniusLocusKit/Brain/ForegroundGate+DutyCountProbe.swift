#if DEBUG
extension ForegroundGate {
    @TaskLocal static var dutyCountProbe: (@Sendable () -> Void)?
}
#endif
