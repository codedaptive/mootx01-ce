#if DEBUG
extension ForegroundGate {
    @TaskLocal static var spanWriteChunkProbe: (@Sendable () -> Void)?
}
#endif
