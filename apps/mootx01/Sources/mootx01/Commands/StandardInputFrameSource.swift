#if os(macOS)
import Foundation
import ServingLib

struct StandardInputFrameSource: StdinFrameSource {
    func nextChunk() async -> Data {
        FileHandle.standardInput.availableData
    }
}

#endif
