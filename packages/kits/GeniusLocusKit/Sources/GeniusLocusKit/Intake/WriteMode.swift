import Foundation

/// The execution mode for a write verb (D-A).
///
/// `regular` is the default: the write returns as soon as the drawer row lands,
/// and semantic encoding happens asynchronously on the Corpus's drain worker.
/// `impatient` trades write latency for immediate searchability: the drawer is
/// ingested into the Corpus inline before the write returns.
public enum WriteMode: String, Sendable, Codable, CaseIterable {
    /// Enqueue the drawer onto the Corpus ingest queue; the drain worker encodes
    /// it asynchronously.
    case regular
    /// Encode inline before the write returns; the drawer is immediately
    /// semantically searchable.
    case impatient
}
