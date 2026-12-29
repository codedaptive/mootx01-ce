// TransferPlanTokenArguments.swift
//
// The arguments of `moot_community_transfer_import_execute` and
// `moot_community_transfer_export_execute`, for
// `POST /api/lane/transfer/import-execute` and `/export-execute`.

/// `{"planToken"}`: a plan token the latest plan read of that direction offered.
struct TransferPlanTokenArguments: Encodable, Sendable {
    let planToken: String
}
