// LaneBookmarkDisplayNameArguments.swift
//
// The arguments of `moot_community_obsidian_select_vault` and
// `moot_community_transfer_import_source`, for `POST /api/lane/obsidian/select-vault`
// and `POST /api/lane/transfer/import-source`.

/// `{"bookmark","displayName"}`: the base64 plain bookmark and the path's last
/// component, both from `LanePathBookmark`.
struct LaneBookmarkDisplayNameArguments: Encodable, Sendable {
    let bookmark: String
    let displayName: String
}
