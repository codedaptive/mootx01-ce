#if os(macOS)
import Foundation
import Mootx01TestSupport
import Testing

struct StandardOutputCaptureTests {
    @Test func concurrentCapturesKeepTheirOwnOutput() async throws {
        try await withThrowingTaskGroup(of: (String, String).self) { group in
            for index in 0..<8 {
                group.addTask {
                    let token = "capture-\(index)"
                    let capture = try await StandardOutputCapture.capture {
                        await Task.yield()
                        print(token)
                        fflush(nil)
                        await Task.yield()
                    }
                    return (token, capture.stdout)
                }
            }
            for try await (token, stdout) in group {
                #expect(stdout == token + "\n")
            }
        }
    }
}
#endif
