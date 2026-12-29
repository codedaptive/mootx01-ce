import Foundation

/// The bookmark creator the public port inits pass: hands the options to `bookmarkData` unchanged.
let defaultCommunityBookmarkCreator: CommunityBookmarkCreator = { url, options in
    try url.bookmarkData(options: options, includingResourceValuesForKeys: nil, relativeTo: nil)
}
