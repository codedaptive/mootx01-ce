import Foundation

/// The panel seam the internal port inits take: asks the user for a location, or returns nil on cancel.
typealias CommunityLocationChooser = @Sendable () async -> URL?
