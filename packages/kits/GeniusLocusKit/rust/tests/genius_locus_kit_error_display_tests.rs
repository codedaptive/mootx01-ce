// codechi:test rit
use std::{collections::BTreeSet, path::PathBuf};
use corpus_kit::schema_profile::{CorpusIndexUnitPolicy, CorpusOperatingMode};
use fact_extraction_kit::FactTemplateLibraryError;
use genius_locus_kit::coordinator::{FederatedReadRefusalReason, GeniusLocusKitError as E};
use serde_json::Value;
use uuid::Uuid;

fn variant_name(error: &E) -> &'static str {
    match error {
        E::InvalidManifest { .. } => "invalidManifest",
        E::EstateNotOpen { .. } => "estateNotOpen",
        E::DuplicateEstate { .. } => "duplicateEstate",
        E::InvalidLatticeRegion { .. } => "invalidLatticeRegion",
        E::EstateOpenFailed { .. } => "estateOpenFailed",
        E::IdentityFolderRequired => "identityFolderRequired",
        E::EstateQuiesced { .. } => "estateQuiesced",
        E::UnderlyingEstateFailure { .. } => "underlyingEstateFailure",
        E::CrossEstateReadRefused { .. } => "crossEstateReadRefused",
        E::TemplateLibraryRefused(_) => "templateLibraryRefused",
        E::Cancelled => "cancelled",
        E::CorpusModeViolation { .. } => "corpusModeViolation",
        E::CounterExhausted => "counterExhausted",
        E::MalformedDrawerId { .. } => "malformedDrawerID",
        E::RetrainBasisReasonRequired => "retrainBasisReasonRequired",
    }
}

#[test]
fn genius_locus_kit_error_display_vectors() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/Conformance/genius_locus_kit_error_text_vectors.json");
    let fixture: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(fixture["schema"], 1);
    let mut seen = BTreeSet::new();
    let mut failures = Vec::new();
    for row in fixture["rows"].as_array().unwrap() {
        if !row["ports"].as_array().unwrap().iter().any(|p| p == "rust") { continue; }
        let name = row["case"].as_str().unwrap();
        let a = &row["args"];
        let s = |key: &str| a[key].as_str().unwrap().to_owned();
        let uuid = |key: &str| Uuid::parse_str(&s(key)).unwrap();
        let inner = || {
            assert_eq!(s("innerCase"), "invalidLibrary");
            FactTemplateLibraryError::InvalidLibrary(s("detail"))
        };
        let error = match name {
            "invalidManifest" => E::InvalidManifest { key: s("key"), detail: s("detail") },
            "estateNotOpen" => E::EstateNotOpen { estate_uuid: *uuid("estateUUID").as_bytes() },
            "duplicateEstate" => E::DuplicateEstate { estate_uuid: *uuid("estateUUID").as_bytes() },
            "invalidLatticeRegion" => E::InvalidLatticeRegion { low: a["low"].as_i64().unwrap(), high: a["high"].as_i64().unwrap() },
            "estateOpenFailed" => E::EstateOpenFailed { detail: s("detail") },
            "identityFolderRequired" => E::IdentityFolderRequired,
            "estateQuiesced" => E::EstateQuiesced { estate_uuid: *uuid("estateUUID").as_bytes() },
            "underlyingEstateFailure" => E::UnderlyingEstateFailure { reason: s("reason") },
            "crossEstateReadRefused" => E::CrossEstateReadRefused {
                source: uuid("source"), requester: uuid("requester"),
                reason: match s("reason").as_str() {
                    "noActiveGrant" => FederatedReadRefusalReason::NoActiveGrant,
                    "grantExpired" => FederatedReadRefusalReason::GrantExpired,
                    "grantRevoked" => FederatedReadRefusalReason::GrantRevoked,
                    "budgetExhausted" => FederatedReadRefusalReason::BudgetExhausted,
                    "custodyRefused" => FederatedReadRefusalReason::CustodyRefused,
                    "invalidGrantSignature" => FederatedReadRefusalReason::InvalidGrantSignature,
                    other => panic!("unknown reason {other}"),
                },
            },
            "templateLibraryRefused" => E::TemplateLibraryRefused(inner()),
            "cancelled" => E::Cancelled,
            "corpusModeViolation" => E::CorpusModeViolation {
                mode: match s("mode").as_str() { "standalone" => CorpusOperatingMode::Standalone, "attached" => CorpusOperatingMode::Attached, other => panic!("unknown mode {other}") },
                index_unit: match s("indexUnit").as_str() { "wholeContent" => CorpusIndexUnitPolicy::WholeContent, other => panic!("unknown index unit {other}") },
            },
            "counterExhausted" => E::CounterExhausted,
            "malformedDrawerID" => E::MalformedDrawerId { drawer_id: s("drawerID") },
            "retrainBasisReasonRequired" => E::RetrainBasisReasonRequired,
            other => panic!("unknown row {other}"),
        };
        assert_eq!(variant_name(&error), name);
        seen.insert(name.to_owned());
        let expected = row["text"].as_str().unwrap();
        let actual = error.to_string();
        if actual != expected { failures.push(format!("{name} {a}: expected {expected:?}, got {actual:?}")); }
    }
    let expected: BTreeSet<String> = ["invalidManifest", "estateNotOpen", "duplicateEstate", "invalidLatticeRegion", "estateOpenFailed", "identityFolderRequired", "estateQuiesced", "underlyingEstateFailure", "crossEstateReadRefused", "templateLibraryRefused", "cancelled", "corpusModeViolation", "counterExhausted", "malformedDrawerID", "retrainBasisReasonRequired"].into_iter().map(str::to_owned).collect();
    assert_eq!(seen, expected, "Rust variant coverage");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
