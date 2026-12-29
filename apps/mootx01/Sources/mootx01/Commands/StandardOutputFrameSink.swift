#if os(macOS)
import Foundation
import ServingLib

struct StandardOutputFrameSink: StdoutFrameSink {
    func write(_ bytes: Data) async {
        try? FileHandle.standardOutput.write(contentsOf: bytes)
    }
}

#endif
