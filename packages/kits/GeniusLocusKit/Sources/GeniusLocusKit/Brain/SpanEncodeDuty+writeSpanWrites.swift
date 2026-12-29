import SynapseKit

extension SpanEncodeDuty {
    static func writeSpanWrites(
        _ staged: [StagedSpanWrite],
        context: some SpanEncodeEstateContext,
        writer: some SpanVectorWriter,
        gate: ForegroundGate?
    ) async -> (written: [(item: SpanDrawerItem, spans: Int)], skipped: Int, failed: Int, gaveWay: Bool) {
        var written: [(item: SpanDrawerItem, spans: Int)] = []
        var skipped = 0, failed = 0
        for start in stride(from: 0, to: staged.count, by: spanWriteChunkSize) {
            #if DEBUG
            ForegroundGate.spanWriteChunkProbe?()
            #endif
            if gate?.isBusy == true {
                GLKLog.kit.warning("spanEncode: \(staged.count - start, privacy: .public) owed, gave way")
                return (written, skipped, failed, true)
            }
            let chunk = Array(staged[start...].prefix(spanWriteChunkSize))
            let (live, stale, unreadable) = await liveSpanWrites(chunk, context: context)
            skipped += stale
            failed += unreadable
            guard !live.isEmpty else { continue }
            do {
                try await writer.writeSpanVectors(live.map(\.write))
                written.append(contentsOf: live.map { ($0.item, $0.write.spans.count) })
                continue
            } catch {
                GLKLog.kit.warning("spanEncode: batch span write failed (\(error, privacy: .public)) — writing per drawer")
            }
            for entry in live {
                do {
                    try await writer.writeSpanVectors([entry.write])
                    written.append((entry.item, entry.write.spans.count))
                } catch {
                    failed += 1
                    GLKLog.kit.warning("spanEncode: drawer=\(entry.item.id, privacy: .public) error: \(error, privacy: .public)")
                }
            }
        }
        return (written, skipped, failed, false)
    }
}
