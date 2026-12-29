import EngramLib
import SynapseKit

/// A `HashFloatProvider` that awaits `onFirstEmbed` inside its first `embedPair`, before it embeds,
/// so a test can close (or close and reopen) the estate while provider training is suspended in it.
public actor FirstEmbedHookProvider: EmbeddingProvider {
    public nonisolated let modelID = "first-embed-hook-v1"
    public nonisolated let modelVersion = "1.0.0"
    private let inner = HashFloatProvider(modelID: "first-embed-hook-v1")
    private var onFirstEmbed: (@Sendable () async throws -> Void)?
    /// Whether the hook ran to its end without throwing.
    public private(set) var hookFinished = false

    /// - Parameter onFirstEmbed: what the first `embedPair` awaits; later calls only embed.
    public init(onFirstEmbed: @escaping @Sendable () async throws -> Void) {
        self.onFirstEmbed = onFirstEmbed
    }

    public func embed(_ text: String) async throws -> Engram { try await inner.embed(text) }

    public func embedFloat(_ text: String) async throws -> [Float] { try await inner.embedFloat(text) }

    public func embedPair(_ text: String) async throws -> (engram: Engram, floats: [Float]) {
        if let hook = onFirstEmbed {
            onFirstEmbed = nil
            try await hook()
            hookFinished = true
        }
        return try await inner.embedPair(text)
    }
}
