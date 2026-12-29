import Foundation

public enum CoreAIEngineMarkers {
    public static let gpuFallbackMarker = "Full compile with ANE as preferred device failed"

    public static let refusalMarkers = ["ANE load failed!", gpuFallbackMarker]

    public static func markers(in messages: [String]) -> [String] {
        messages.filter { message in refusalMarkers.contains { message.contains($0) } }
    }
}
