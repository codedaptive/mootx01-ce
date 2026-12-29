//! P14 helpers shared by the unit tests (p14_derivation_sync_tests.rs) and the
//! integration group's federation retraction test
//! (integration/p14_federation_retraction_tests.rs; integration/main.rs includes
//! this file by path): the producer and receiver peer pair, the fixture extractor,
//! scorer and qualifier, and the row transport between peers.
//! Both test files glob-import this module, so every piece is re-exported here.
//! Because the integration program loads this file by path, each piece names
//! its file explicitly (a plain `mod` would resolve beside this file there).
// Each program uses only part of these helpers: the unused ones, and the glob
// re-exports of pieces a program does not reach, are allowed.
#![allow(dead_code, unused_imports)]

#[path = "p14_derivation_sync_support/shared_fixture.rs"]
mod shared_fixture;
#[path = "p14_derivation_sync_support/birthday_extractor.rs"]
mod birthday_extractor;
#[path = "p14_derivation_sync_support/peer.rs"]
mod peer;
#[path = "p14_derivation_sync_support/produced.rs"]
mod produced;
#[path = "p14_derivation_sync_support/transport.rs"]
mod transport;
#[path = "p14_derivation_sync_support/scorers.rs"]
mod scorers;

pub(crate) use birthday_extractor::*;
pub(crate) use peer::*;
pub(crate) use produced::*;
pub(crate) use scorers::*;
pub(crate) use shared_fixture::*;
pub(crate) use transport::*;
