// LaneBookmarkFileNameScopeArguments.swift
//
// The arguments of `moot_community_transfer_export_plan` for
// `POST /api/lane/transfer/export-plan`.

/// `{"bookmark","fileName","scopeToken"}`: the destination folder's base64
/// plain bookmark, a file name `LaneFileName` accepted, and a scope token the
/// latest export scopes read offered.
struct LaneBookmarkFileNameScopeArguments: Encodable, Sendable {
    let bookmark: String
    let fileName: String
    let scopeToken: String
}
