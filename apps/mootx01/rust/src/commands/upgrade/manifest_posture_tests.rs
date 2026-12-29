use super::*;
use persistence_kit::estate_migration::EstateFileState;
use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::{EstateBackend, EstateManifest};
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;

mod support;
use support::*;

mod declaration_repair;
mod encryption_offer;
mod off_declaration;
mod posture;
mod refused_manifest;
mod upgrade_absent;
mod key_provision;
mod legacy_marker;
mod pending_refresh;
mod transient_declaration;
