import Foundation

extension ModelPlacements {
    /// The placements recorded inside the current `capturing` scope, in any
    /// `ModelPlacements` instance; nil outside every scope.
    @TaskLocal static var capture: PlacementCapture?

    /// Runs `body` in a capture scope and returns its value with the
    /// placements recorded inside it, oldest first. Only this task and its
    /// child tasks record into the scope, so loads running meanwhile in other
    /// tasks are not captured. When the scope is nested, its placements also
    /// reach the enclosing scope, whether `body` returns or throws.
    static func capturing<T>(
        _ body: () async throws -> T
    ) async rethrows -> (value: T, placements: [ModelPlacement]) {
        let box = PlacementCapture()
        defer { capture?.append(contentsOf: box.placements) }
        return (try await $capture.withValue(box, operation: body), box.placements)
    }
}
