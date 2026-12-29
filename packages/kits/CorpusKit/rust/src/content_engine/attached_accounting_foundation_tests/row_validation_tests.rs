// codechi:test rit
// row_validation_tests.rs: work and model-work row validation.

use crate::engine::ingest_accounting_schema::{validate_model_work_row, validate_work_row};
use persistence_kit::TypedValue;
use super::accounting_values::{blob, int, text};
use super::expectations::expect_decoding;
use super::test_constants::CHUNK_ID;
use super::work_rows::{model_row, work_row};

#[test]
fn work_and_model_row_validation() {
    assert_eq!(validate_work_row(&work_row(&[])), Ok(()), "baseline work row");
    let work_rejects: Vec<(&str, Vec<(&str, TypedValue)>)> = vec![
        ("uppercase chunk id", vec![("chunk_id", text(&CHUNK_ID.to_uppercase()))]),
        ("simple (unhyphenated) chunk id", vec![("chunk_id", text(&CHUNK_ID.replace('-', "")))]),
        ("chunk id that is not a UUID", vec![("chunk_id", text("chunk-1"))]),
        ("empty source id", vec![("source_id", text(""))]),
        ("stamp of 15 bytes", vec![("stamp", blob(&[0u8; 15]))]),
        ("stamp as text", vec![("stamp", text("stamp"))]),
        ("zero admission epoch", vec![("admission_epoch", int(0))]),
        ("negative admission epoch", vec![("admission_epoch", int(-1))]),
        ("zero admission sequence", vec![("admission_sequence", int(0))]),
        ("unknown requirement bit", vec![("requirements_bitmap", int(0b100))]),
        ("negative keyword epoch", vec![("keyword_epoch", int(-1))]),
        ("negative keyword sequence", vec![("keyword_admission_sequence", int(-1))]),
        (
            "keyword epoch without sequence",
            vec![("keyword_epoch", int(2)), ("keyword_admission_sequence", int(0))],
        ),
        (
            "keyword sequence without epoch",
            vec![("keyword_epoch", int(0)), ("keyword_admission_sequence", int(3))],
        ),
        (
            "keyword sequence after admission",
            vec![("keyword_epoch", int(2)), ("keyword_admission_sequence", int(6))],
        ),
        ("lifecycle with no bit", vec![("lifecycle_bitmap", int(0))]),
        ("lifecycle with both bits", vec![("lifecycle_bitmap", int(0b11))]),
        ("unknown lifecycle bit", vec![("lifecycle_bitmap", int(0b100))]),
        ("null write instant", vec![("original_write_instant", TypedValue::Null)]),
    ];
    for (why, edits) in &work_rejects {
        expect_decoding(validate_work_row(&work_row(edits)), why);
    }
    let work_accepts: Vec<(&str, Vec<(&str, TypedValue)>)> = vec![
        ("both requirement bits", vec![("requirements_bitmap", int(0b11))]),
        ("retired lifecycle", vec![("lifecycle_bitmap", int(0b10))]),
        (
            "keyword sequence equal to admission",
            vec![("keyword_epoch", int(2)), ("keyword_admission_sequence", int(5))],
        ),
        (
            "keyword sequence lower than admission",
            vec![("keyword_epoch", int(2)), ("keyword_admission_sequence", int(3))],
        ),
    ];
    for (why, edits) in &work_accepts {
        assert_eq!(validate_work_row(&work_row(edits)), Ok(()), "{why}");
    }

    assert_eq!(validate_model_work_row(&model_row(&[])), Ok(()), "baseline model row");
    let model_rejects: Vec<(&str, Vec<(&str, TypedValue)>)> = vec![
        ("uppercase chunk id", vec![("chunk_id", text(&CHUNK_ID.to_uppercase()))]),
        ("chunk id that is not a UUID", vec![("chunk_id", text("chunk-1"))]),
        ("empty model id", vec![("model_id", text(""))]),
        ("empty model version", vec![("model_version", text(""))]),
        ("zero accounting epoch", vec![("accounting_epoch", int(0))]),
        ("zero admission sequence", vec![("admission_sequence", int(0))]),
        ("representation with no bit", vec![("representation_bitmap", int(0))]),
        ("unknown representation bit", vec![("representation_bitmap", int(0b100))]),
        ("unknown requirement bit", vec![("requirements_bitmap", int(0b100))]),
        (
            "derived bit outside representation",
            vec![("derived_bitmap", int(0b10)), ("derived_admission_sequence", int(5))],
        ),
        (
            "derived bit with zero sequence",
            vec![("derived_bitmap", int(0b01)), ("derived_admission_sequence", int(0))],
        ),
        (
            "derived sequence with no derived bit",
            vec![("derived_bitmap", int(0)), ("derived_admission_sequence", int(3))],
        ),
        (
            "derived sequence after admission",
            vec![("derived_bitmap", int(0b01)), ("derived_admission_sequence", int(6))],
        ),
        ("payment bit outside requirements", vec![("payment_bitmap", int(0b10))]),
        (
            "counts applied with zero paid sequence",
            vec![
                ("payment_bitmap", int(0b01)),
                ("paid_admission_sequence", int(0)),
                ("payment_revision", int(1)),
            ],
        ),
        (
            "counts applied with zero revision",
            vec![
                ("payment_bitmap", int(0b01)),
                ("paid_admission_sequence", int(5)),
                ("payment_revision", int(0)),
            ],
        ),
        (
            "paid sequence without counts applied",
            vec![("payment_bitmap", int(0)), ("paid_admission_sequence", int(3))],
        ),
        (
            "paid sequence after admission",
            vec![
                ("payment_bitmap", int(0b01)),
                ("paid_admission_sequence", int(6)),
                ("payment_revision", int(1)),
            ],
        ),
        ("negative basis generation", vec![("basis_generation", int(-1))]),
        ("generation zero with a digest", vec![("basis_digest", text("abc"))]),
        ("generation positive without a digest", vec![("basis_generation", int(1))]),
        (
            "generation positive with an empty digest",
            vec![("basis_generation", int(1)), ("basis_digest", text(""))],
        ),
        ("counts required without a codec", vec![("codec_identity", TypedValue::Null)]),
        ("counts required with an empty codec", vec![("codec_identity", blob(&[]))]),
    ];
    for (why, edits) in &model_rejects {
        expect_decoding(validate_model_work_row(&model_row(edits)), why);
    }
    let model_accepts: Vec<(&str, Vec<(&str, TypedValue)>)> = vec![
        ("binary and dense representation", vec![("representation_bitmap", int(0b11))]),
        ("dense only", vec![("representation_bitmap", int(0b10))]),
        (
            "derived sequence equal to admission",
            vec![("derived_bitmap", int(0b01)), ("derived_admission_sequence", int(5))],
        ),
        (
            "counts applied with paid sequence and revision",
            vec![
                ("payment_bitmap", int(0b01)),
                ("paid_admission_sequence", int(5)),
                ("payment_revision", int(1)),
            ],
        ),
        (
            "old paid sequence lower after readmission",
            vec![
                ("payment_bitmap", int(0b01)),
                ("paid_admission_sequence", int(2)),
                ("payment_revision", int(1)),
            ],
        ),
        (
            "generation positive with a digest",
            vec![("basis_generation", int(1)), ("basis_digest", text("abc"))],
        ),
        (
            "stateless row may carry no codec",
            vec![
                ("requirements_bitmap", int(0b10)),
                ("codec_identity", TypedValue::Null),
            ],
        ),
        (
            "resident payment subset of requirements",
            vec![
                ("requirements_bitmap", int(0b11)),
                ("payment_bitmap", int(0b10)),
            ],
        ),
    ];
    for (why, edits) in &model_accepts {
        assert_eq!(validate_model_work_row(&model_row(edits)), Ok(()), "{why}");
    }
}
