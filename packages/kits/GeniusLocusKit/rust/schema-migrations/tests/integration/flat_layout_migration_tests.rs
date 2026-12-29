use std::fs;
use std::path::Path;

use crate::scratch::ScratchDir;
use genius_locus_kit::estate_catalog::{
    EstateBackend, EstateCatalog, EstateCatalogError, EstateRecord, EstateRecordKind,
};
use genius_locus_kit_migrations::{
    CandidateProof, FlatLayoutMigration, FlatLayoutMigrationError, FlatLayoutOutcome,
    FlatLayoutReclaimOutcome, ReclaimRefusal,
};
use persistence_kit::InstallKeyBackup;
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;

macro_rules! rows {
    ($runner:ident; $($name:ident: $value:expr),+ $(,)?) => {
        $(#[test] fn $name() { $runner($value); })+
    };
}

mod support;
use support::*;
mod move_tests;
mod proof_tests;
mod reclaim_tests;
