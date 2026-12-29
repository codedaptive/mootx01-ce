#if DEBUG
extension ForegroundGate {
    @TaskLocal static var factWriteChunkProbe: (@Sendable () -> Void)?
}
#endif
