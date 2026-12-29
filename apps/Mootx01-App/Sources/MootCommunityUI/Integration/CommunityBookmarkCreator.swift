import Foundation

/// The bookmark seam the internal port inits take: makes bookmark data for a URL with the given options.
typealias CommunityBookmarkCreator = @Sendable (URL, URL.BookmarkCreationOptions) throws -> Data
