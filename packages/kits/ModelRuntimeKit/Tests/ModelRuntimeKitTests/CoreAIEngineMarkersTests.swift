#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
@testable import ModelRuntimeKit
import Synchronization
import Testing
@testable import ModelRuntimeKitProviders

struct CoreAIEngineMarkersTests {
    struct FallbackRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let markers: [String]
        let fellBack: Bool
    }

    @Test("a marked refusal is Core AI's GPU fallback when any of its marker lines is the fallback line", arguments: [
        FallbackRow(testDescription: "engine load line first",
                    markers: ["E5RT: ANE load failed! (11)",
                              "Full compile with ANE as preferred device failed. Falling back to full compile on GPU."],
                    fellBack: true),
        FallbackRow(testDescription: "fallback line first",
                    markers: ["Full compile with ANE as preferred device failed. Falling back to full compile on GPU.",
                              "E5RT: ANE load failed! (11)"],
                    fellBack: true),
        FallbackRow(testDescription: "engine load line only", markers: ["E5RT: ANE load failed! (11)"], fellBack: false),
    ])
    func aMarkedRefusalIsAGPUFallback(_ row: FallbackRow) {
        #expect(CoreAIModelLoad.isCoreAIGPUFallback(MarkedRefusal(markers: row.markers)) == row.fellBack)
    }

    @Test("markers(in:) picks the log lines that carry a refusal marker, in order")
    func markersPicksTheMarkerLines() {
        let messages = ["XPC_ERROR_CONNECTION_INTERRUPTED", "E5RT: ANE load failed! (11)", "Error executing query: 51",
                        "Full compile with ANE as preferred device failed. Falling back to full compile on GPU."]
        #expect(CoreAIEngineMarkers.markers(in: messages) == [
            "E5RT: ANE load failed! (11)",
            "Full compile with ANE as preferred device failed. Falling back to full compile on GPU.",
        ])
    }
}
#endif
