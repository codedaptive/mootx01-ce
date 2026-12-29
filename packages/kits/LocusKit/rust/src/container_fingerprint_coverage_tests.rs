//! §11.5 Option B add-coverage conformance tests for the Rust port.
//!
//! Invariant: after adding a drawer through the sanctioned path
//! (`Estate::capture`), `aggregate & drawer_bits == drawer_bits` must hold for
//! each of the three bitmap fields (adjective, operational, provenance), at both
//! the room and the wing level.
//! Coverage is structurally guaranteed because `add_drawer` folds the
//! fingerprint update inside itself. This test checks that the fold is correct.

#![cfg(test)]

use crate::adjectives::AdjectiveSensitivity;
use crate::container_fingerprint_store::{ContainerFingerprint, ContainerFingerprintStore};
use crate::drawer_operational::{CaptureChannel, ContentKind};
use crate::drawer_store::DrawerStore;
use crate::drawer_store_inmemory::InMemoryDrawerStore;
use crate::estate::Estate;
use crate::estate_types::{LatticeAnchor, OwnerCredentials};
use crate::frames::CaptureFrame;
use crate::provenance::SourceType;
use std::collections::BTreeSet;
use std::sync::Arc;

mod support;

mod add_coverage;
mod open_time_rebuild;
