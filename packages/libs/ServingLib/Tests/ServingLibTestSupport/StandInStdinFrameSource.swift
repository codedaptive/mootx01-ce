import Foundation
import ServingLib

package actor StandInStdinFrameSource: StdinFrameSource {
    private var chunks: [Data]
    private var index = 0

    package init(chunks: [Data]) {
        self.chunks = chunks
    }

    package func nextChunk() async -> Data {
        guard index < chunks.count else { return Data() }
        defer { index += 1 }
        return chunks[index]
    }
}
