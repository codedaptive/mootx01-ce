// codechi:test zit
// Mirrors Swift `VerbError.description` (Sources/GeniusLocusKit/Verbs/VerbError.swift) and the
// `GeniusLocusKitError` cases `VerbDispatchError` stands for (GeniusLocusKitError+description.swift).
use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatVersion, MigrationRequiredCause};
use genius_locus_kit::{RecallLane, VerbDispatchError as D, VerbError as V};

const ESTATE: [u8; 16] = [
    0x0a, 0x1b, 0x2c, 0x3d, 0x4e, 0x5f, 0x40, 0x71, 0x82, 0x93, 0xa4, 0xb5, 0xc6, 0xd7, 0xe8, 0xf9,
];

fn mismatches<T: std::fmt::Display>(rows: Vec<(T, &str)>) -> Vec<String> {
    rows.into_iter()
        .filter_map(|(error, expected)| {
            let got = error.to_string();
            (got != expected).then(|| format!("expected {expected:?}, got {got:?}"))
        })
        .collect()
}

#[test]
fn verb_error_display_matches_swift() {
    let rows = vec![
        (
            V::UnderlyingStorageFailure { verb: "capture".into(), class: persistence_kit::StorageErrorClass::BackendUnavailable, reason: "disk full".into() },
            "verb 'capture' failed in underlying estate: disk full",
        ),
        (
            V::UnderlyingEstateFailure { verb: "capture".into(), reason: "disk full".into() },
            "verb 'capture' failed in underlying estate: disk full",
        ),
        (
            V::DisciplineViolation { verb: "mutate".into(), from: 2, to: -1, reason: "no".into() },
            "verb 'mutate' failed in underlying estate: discipline violation (2\u{2192}-1): no",
        ),
        (
            V::NotSupportedByEstate { verb: "learn".into() },
            "verb 'learn' is not yet supported by the underlying estate",
        ),
        (
            V::RejectedByLexicon { verb: "propose".into(), noun: "tunnel".into() },
            "verb 'propose' is not accepted on noun 'tunnel' by the AriaLexiconLib §7.2 acceptance matrix",
        ),
        (
            V::EmptyReanchor { row_id: "row-7".into() },
            "reanchor on row 'row-7' supplied none of toRoom, toWing, or toLattice",
        ),
        (
            V::ExpungeNotConfirmed { row_id: "row-8".into() },
            "expunge on row 'row-8' requires confirmation=true",
        ),
        (
            V::CrossKitVectorDeleteFailed { row_id: "row-9".into(), reason: "io".into() },
            "expunge on row 'row-9' succeeded in storage but cross-kit vector delete failed: io",
        ),
        (
            V::EverAcceptedRefused { verb: "expunge".into() },
            "verb 'expunge' refused by the estate: S-3: a drawer that was ever accepted is never expunged",
        ),
    ];
    let failures = mismatches(rows);
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn verb_dispatch_error_display_matches_swift() {
    let rows = vec![
        (
            D::EstateNotOpen { estate_uuid: ESTATE },
            "estate 0A1B2C3D-4E5F-4071-8293-A4B5C6D7E8F9 is not open in this kit",
        ),
        (
            D::EstateQuiesced { estate_uuid: ESTATE },
            "estate 0A1B2C3D-4E5F-4071-8293-A4B5C6D7E8F9 is quiesced and not accepting new work",
        ),
        (
            D::RecallLaneUnavailable { lane: RecallLane::Corpus },
            "recall lane 'corpus' is not available in this version",
        ),
        (
            D::RecallLaneUnavailable { lane: RecallLane::Vector },
            "recall lane 'vector' is not available in this version",
        ),
        (
            D::RecallLaneUnavailable { lane: RecallLane::Matrix },
            "recall lane 'matrix' is not available in this version",
        ),
        (
            D::Verb(V::NotSupportedByEstate { verb: "learn".into() }),
            "verb 'learn' is not yet supported by the underlying estate",
        ),
        (
            D::SourceDrawerNotFound { drawer_id: "d-1".into() },
            "sourceDrawerID 'd-1' names no drawer in this estate",
        ),
        (D::FactNotProvisional { fact_id: "f-2".into() }, "fact f-2 is not provisional"),
        (
            D::EstateFormat(EstateFormatError::MigrationRequired {
                current: EstateFormatVersion::V1_19,
                cause: MigrationRequiredCause::FormatStamp {
                    stored: EstateFormatVersion::V1_8,
                    required: EstateFormatVersion::V1_19,
                },
            }),
            "estate format 1.8 requires migration to 1.19; run mootx01 upgrade with the estate stopped",
        ),
    ];
    let failures = mismatches(rows);
    assert!(failures.is_empty(), "{failures:#?}");
}
