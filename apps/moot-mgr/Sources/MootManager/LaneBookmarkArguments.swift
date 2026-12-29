// LaneBookmarkArguments.swift
//
// The arguments of `moot_community_transfer_import_plan` for
// `POST /api/lane/transfer/import-plan`.

/// `{"bookmark"}`: the base64 plain bookmark `LanePathBookmark` made.
struct LaneBookmarkArguments: Encodable, Sendable {
    let bookmark: String
}
