//! Provisioning is creation only (S-234 R-3, S-195, S-213). Entry point:
//! `EstateCoordinator::provision`, with the token the classifier minted
//! before the store was built.
//!
//! - G5: a distinct backing store that holds the PersistenceKit ledger and no
//!   stamp is refused before any write: no stamp on either storage, the
//!   manifests unchanged, no GLK schema opened, no handle in the registry.
//!   InMemory and SQLite.
//! - G5 (S-234 R-3): re-provisioning a store that already holds an estate is refused
//!   before any write (manifest and stamp unchanged), even with a token minted
//!   elsewhere. InMemory and SQLite.
//! - G6: a new source, and a new distinct backing, are stamped CURRENT.
//! - A distinct backing's token is checked as the source's is: one minted for
//!   another database is refused. A SQLite backing without a token is refused
//!   even when it has no tables: only `sqlite_file` makes a SQLite database
//!   new (S-523).
//!
//! Pieces: the source's token in `source_token`; G5 backings in
//! `g5_backing_ledger`; G5 re-provisioning in `g5_re_provisioning`; G6 in
//! `g6_stamping`; the backing's token in `backing_token`; shared setup in
//! `support`.
//!
//! The Swift twin is Tests/GeniusLocusKitTests/ProvisionCreationOnlyTests.swift.

mod backing_token;
mod g5_backing_ledger;
mod g5_re_provisioning;
mod g6_stamping;
mod source_token;
mod support;
