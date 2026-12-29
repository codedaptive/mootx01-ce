import Foundation
import AriaMCPWire

/// A non-callable help record.  It remains outside `tools/list` even when it
/// is returned by the help directory.
public struct AriaV2HelpDirectoryRecord: Sendable, Equatable {
    public let recipeID: String
    public let description: String
    public let callableTools: [String]
    public let availability: AriaV2OperationAvailability
    public let isCallable: Bool

    public init(
        recipeID: String,
        description: String,
        callableTools: [String],
        availability: AriaV2OperationAvailability = .init()
    ) {
        precondition(!recipeID.isEmpty, "A v2 help record identifier must not be empty.")
        self.recipeID = recipeID
        self.description = description
        self.callableTools = callableTools
        self.availability = availability
        self.isCallable = false
    }
}
