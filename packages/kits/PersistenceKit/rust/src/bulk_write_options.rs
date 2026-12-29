//! `BulkWriteOptions`: what a bulk-write bracket
//! (`Storage::with_bulk_writes_options`) may relax for its span.
//!
//! The one option is durability, off by default. Only the outermost open
//! bracket's options count: an opt-in on a bracket nested in another is
//! ignored. Backends that do not override `with_bulk_writes_options` (every
//! non-SQLite backend) ignore the option and run their ordinary bracket.

/// Options for one bulk-write bracket. The default (`DURABLE`) changes nothing
/// about durability.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BulkWriteOptions {
    /// Permission to run the span with SQLite's `PRAGMA synchronous = OFF`
    /// and restore the connection's own level when the outermost bracket
    /// closes (on `Ok`, on `Err` and on a panic unwinding out of the block).
    /// No write outside the span runs at OFF: while a failed restore is
    /// pending, every later write retries it first and is refused while it
    /// keeps failing.
    ///
    /// The risk: an OS crash or power loss during the span can lose
    /// transactions committed in it, and SQLite does not promise the file
    /// survives intact; an application crash alone loses nothing committed.
    /// A permission, never a requirement: a backend may keep the span durable.
    pub relaxes_durability: bool,
}

impl BulkWriteOptions {
    /// Durability unchanged: the bracket's ordinary behaviour.
    pub const DURABLE: Self = Self { relaxes_durability: false };
    /// The span may run with durability relaxed (see `relaxes_durability`).
    pub const RELAXED_DURABILITY: Self = Self { relaxes_durability: true };
}
