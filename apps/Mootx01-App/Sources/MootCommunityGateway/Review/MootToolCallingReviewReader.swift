import Foundation
import AriaMCPWire
import ServingLib

// MARK: - MootToolCallingReviewReader

/// Adapts the app's live tool surface (`MootBridge`, or any `MootToolCalling`)
/// to `ReviewSurfaceReading`. This is the production reader.
public struct MootToolCallingReviewReader: ReviewSurfaceReading {
    private let caller: any MootEstateCalling

    /// - Parameter caller: the live bridge. `MootToolCalling` refines `Actor`, so
    ///   the existential is `Sendable` and this struct is safely `Sendable` too.
    public init(caller: any MootEstateCalling) {
        self.caller = caller
    }

    public func call(_ surface: ReviewSurface, arguments: [String: JSONValue]) async -> ReviewToolResponse {
        let result = await caller.callToolFull(surface.rawValue, arguments: arguments)
        return ReviewToolResponse(
            text: result.text,
            structured: result.structured,
            isError: result.isError
        )
    }
}
