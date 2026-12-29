//! `SeedMode`: which seed passes the miner uses.

/// Selects which seed pass(es) the miner uses when exploring the
/// concept lattice.
///
/// The default is `Single` (seed only from frequent single attributes). `Multi`
/// adds a second pass that seeds from frequent 2-attribute pairs,
/// letting the miner discover concepts whose minimal generator is a
/// pair rather than a single attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedMode {
    /// Seed only from frequent single attributes.
    Single,
    /// Seed from frequent single attributes AND frequent 2-attribute
    /// pairs. Finds more concepts at higher cost (O(|frequent|²)
    /// additional closures, bounded by `max_seeds`).
    Multi,
}
