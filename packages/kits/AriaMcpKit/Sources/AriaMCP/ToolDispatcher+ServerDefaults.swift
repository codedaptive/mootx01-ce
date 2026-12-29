import GeniusLocusKit
import LocusKit

// MARK: - Server defaults

extension ToolDispatcher {
    /// Default capture channel for server-filed memories: `actuator` (raw 5,
    /// cookbook §2.4) signals that content is submitted by an MCP AI agent
    /// (actuator-driven capture), not a file import and not typed by a user.
    static let defaultChannel: CaptureChannel = .actuator
}
