import Foundation

// The CommunityContentView+ file name is kept on purpose: tools/temperare/tao.toml
// (rule app-community-daemon-reason) pins CommunityContentView+*.swift.

/// Presentation seam for the Engine form's estate identity token (census
/// com.engine.identity-token, R-C8): the token is a technical identifier, so
/// it renders labeled, copyable, and secondary — never bare.
enum CommunityEngineIdentityDisplay {
    /// The label naming what the identity token is.
    static var tokenLabel: String { String(localized: "Estate identity") }
}
