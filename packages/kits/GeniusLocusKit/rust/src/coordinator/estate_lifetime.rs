//! `EstateLifetime`: Key-material lifetime policy for a provisioned estate.

/// Key-material lifetime policy for a provisioned estate.
///
/// Durable identity custody uses the Apple Keychain in Swift and the host's
/// per-user identity folder in Rust. `destroy` disposes of no key and rewrites
/// no canonical row; elevated `mootx01 db delete` removes files and keys.
///
/// ## .durable (default)
/// Production/user-owned policy. Rust durable federating backends require the
/// identity folder; in-memory backends keep identity material in memory.
///
/// ## .ephemeral
/// Both ports keep identity material in process memory, including for durable
/// storage backends. Use for test loops that need SQLite persistence semantics
/// without accumulating durable identity keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EstateLifetime {
    /// Production key-lifetime policy; Keychain-backed in the Swift port. (default)
    #[default]
    Durable,
    /// Test key-lifetime policy; in-memory identity in both ports.
    Ephemeral,
}
