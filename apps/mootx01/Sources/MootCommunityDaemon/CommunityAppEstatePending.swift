import Foundation

struct CommunityAppEstatePending: Error, Equatable, CustomStringConvertible {
    let legacyDatabaseURL: URL

    static let expectedEffect = "The app's estate is not in the catalog yet; run `mootx01 upgrade` to adopt it. The estate is unchanged."

    var description: String { Self.expectedEffect }
}
