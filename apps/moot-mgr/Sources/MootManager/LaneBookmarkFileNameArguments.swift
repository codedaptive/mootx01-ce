// LaneBookmarkFileNameArguments.swift
//
// The arguments of `moot_community_transfer_export_destination` for
// `POST /api/lane/transfer/export-destination`.

/// `{"bookmark","fileName"}`: the destination folder's base64 plain bookmark
/// and a file name `LaneFileName` accepted.
struct LaneBookmarkFileNameArguments: Encodable, Sendable {
    let bookmark: String
    let fileName: String
}
