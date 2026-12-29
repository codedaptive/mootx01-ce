import SynapseKit

extension SpanEncodeDuty {

    static func liveSpanWrites(
        _ staged: [StagedSpanWrite],
        context: some SpanEncodeEstateContext
    ) async -> (live: [StagedSpanWrite], skipped: Int, failed: Int) {
        var live: [StagedSpanWrite] = []
        var skipped = 0, failed = 0
        for entry in staged {
            do {
                let encodedVersion = SpanContentVersion.fnv1a64(entry.item.content)
                guard let liveContent = try await context.liveSpanEncodeContent(drawerID: entry.item.id),
                      SpanContentVersion.fnv1a64(liveContent) == encodedVersion else {
                    skipped += 1
                    GLKLog.kit.info("spanEncode: drawer=\(entry.item.id, privacy: .public) erased or rewritten during encode — span write skipped")
                    continue
                }
                live.append(entry)
            } catch {
                failed += 1
                GLKLog.kit.warning("spanEncode: drawer=\(entry.item.id, privacy: .public) error: \(error, privacy: .public)")
            }
        }
        return (live, skipped, failed)
    }
}
