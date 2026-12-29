//! SQLite fact contract tests for `FactDerivationAdapter`, split by behaviour into the
//! files under `fact_adapter_sqlite_tests/`. This file holds their shared imports.

use super::*;
use super::guard_trace::{GuardTrace, GuardVerdict, STATE_MOVE_ATTEMPTS};
use crate::derivations::{DerivationAcceptancePolicy, DerivationArtifactRef, DerivationCoverage, DerivationDisposition,
    DerivationIdentity, DerivationOutcome, DerivationResult, DerivationResultPart, DerivationSourceSnapshot,
    DerivationStore, SourceByteRange, SourceRevision, WorkKey};
use locus_kit::{drawer::Drawer, kg_fact::KGFact};
use std::collections::BTreeMap;
use std::{sync::Arc,collections::BTreeSet};
use crate::{EstateCoordinator,EstateHandle,derivation_receiver::DerivationReceiverPolicies};
use locus_kit::{drawer_store::DrawerStore,drawer_store_sqlite::SqliteDrawerStore,
    estate_types::{OwnerCredentials,LatticeAnchor},drawer_operational::CaptureChannel,frames::{CaptureFrame,MutationKind},
    fact_extractor_model_store::{FactExtractorModelStore,FactExtractorModelRow},
    fact_query::{FactQuery,FactSourceScope,FactSourceState}};
use persistence_kit::{Storage,TypedValue,Column,StoragePredicate};
use fact_extraction_kit::*;
// Every estate here lives in a scratch directory removed when its guard
// drops, so a test that fails leaves nothing in the temp directory.
use crate::test_scratch::ScratchDir;

#[path = "fact_adapter_sqlite_tests/test_support.rs"]
mod test_support;
#[path = "fact_adapter_sqlite_tests/extractors.rs"]
mod extractors;
#[path = "fact_adapter_sqlite_tests/typed_publication_tests.rs"]
mod typed_publication_tests;
#[path = "fact_adapter_sqlite_tests/refusal_tests.rs"]
mod refusal_tests;
#[path = "fact_adapter_sqlite_tests/guarded_row_tests.rs"]
mod guarded_row_tests;
#[path = "fact_adapter_sqlite_tests/claim_and_quality_tests.rs"]
mod claim_and_quality_tests;
#[path = "fact_adapter_sqlite_tests/template_and_attribution_tests.rs"]
mod template_and_attribution_tests;
#[path = "fact_adapter_sqlite_tests/inference_pin_tests.rs"]
mod inference_pin_tests;
#[path = "fact_adapter_sqlite_tests/lease_tests.rs"]
mod lease_tests;
#[path = "fact_adapter_sqlite_tests/discard_tests.rs"]
mod discard_tests;
#[path = "fact_adapter_sqlite_tests/receiver_rank_tests.rs"]
mod receiver_rank_tests;
