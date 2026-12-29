// EstateMigrateArguments.swift
//
// The arguments of `moot_community_estate_migrate` for
// `POST /api/lane/estate/migrate`.

/// `{"planID"}`: the migration plan's UUID, lowercased.
struct EstateMigrateArguments: Encodable, Sendable {
    let planID: String
}
