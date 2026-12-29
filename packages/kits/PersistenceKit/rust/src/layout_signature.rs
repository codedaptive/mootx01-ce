//! Canonical, deterministic layout signature for a `SchemaDeclaration`
//! (layout-signature parity across ports).
//!
//! Migration detection must key on the DECLARED STRUCTURE of an estate —
//! table names, column layouts, keys, and indices — never on a copied
//! version comment or one magic legacy version number. This module renders
//! a `SchemaDeclaration` to a canonical text form. The bytes must match the
//! Swift port's for equivalent declarations.
//!
//! The signature is purely structural: kit_id and version are deliberately
//! EXCLUDED (a version number is an assertion; the layout is the fact).
//! Column order follows declaration order (physical layout order in SQL
//! backends); tables and indices are sorted by name so composition order
//! does not leak into the signature.

mod fnv1a64_fold;
mod fnv1a64_offset_basis;
mod fnv1a64_prime;
mod layout_signature_digest;
mod layout_signature_text;
mod table_layout_signature_text;

pub use fnv1a64_fold::fnv1a64_fold;
pub use fnv1a64_offset_basis::FNV1A64_OFFSET_BASIS;
pub use fnv1a64_prime::FNV1A64_PRIME;
pub use layout_signature_digest::layout_signature_digest;
pub use layout_signature_text::layout_signature_text;
pub use table_layout_signature_text::table_layout_signature_text;
pub(crate) use table_layout_signature_text::column_type_name;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::SchemaDeclaration;
    use crate::schema::{ColumnDeclaration, IndexDeclaration, TableDeclaration};

    fn sample_schema() -> SchemaDeclaration {
        SchemaDeclaration::new(
            "SampleKit",
            3,
            vec![
                TableDeclaration::new(
                    "zeta",
                    vec![
                        ColumnDeclaration::uuid("id"),
                        ColumnDeclaration::text("name").nullable(),
                    ],
                    vec!["id".to_string()],
                ),
                TableDeclaration::new(
                    "alpha",
                    vec![
                        ColumnDeclaration::uuid("id"),
                        ColumnDeclaration::int("rank"),
                    ],
                    vec!["id".to_string()],
                )
                .with_unique_constraints(vec![vec!["rank".to_string()]]),
            ],
        )
        .with_indices(vec![IndexDeclaration::new(
            "idx_alpha_rank",
            "alpha",
            vec!["rank".to_string()],
        )])
    }

    #[test]
    fn layout_signature_carries_collation_only_when_set() {
        use crate::schema::IndexCollation;
        use crate::{Column, StoragePredicate, TypedValue};

        let full = IndexDeclaration::new(
            "idx_sig_full", "items", vec!["label".into(), "number".into()],
        );
        let partial = IndexDeclaration::new("idx_sig_partial", "items", vec!["label".into()])
            .unique()
            .with_predicate(StoragePredicate::Eq(
                Column::new("items", "label"), TypedValue::Text("live".into()),
            ));
        let schema = SchemaDeclaration::new(
            "SignatureTest", 1,
            vec![TableDeclaration::new(
                "items", vec![ColumnDeclaration::text("label"), ColumnDeclaration::int("number")], vec![],
            )],
        );
        let collated = schema.clone().with_indices(vec![
            full.clone().with_collation(IndexCollation::ByteOrder),
            partial.clone().with_collation(IndexCollation::ByteOrder),
        ]);
        let text = layout_signature_text(&collated);
        assert!(text.contains("index=idx_sig_full table=items cols=label,number unique=0 collation=byteOrder\n"));
        assert!(text.contains("index=idx_sig_partial table=items cols=label unique=1 collation=byteOrder where=\"label\" = 'live'\n"));

        let uncollated = schema.with_indices(vec![full, partial]);
        let text = layout_signature_text(&uncollated);
        assert!(text.contains("index=idx_sig_full table=items cols=label,number unique=0\n"));
        assert!(text.contains("index=idx_sig_partial table=items cols=label unique=1 where=\"label\" = 'live'\n"));
        assert!(!text.contains(" collation="));
    }

    /// Frozen cross-port fixture: the signature must match byte for byte in both ports.
    #[test]
    fn signature_matches_cross_port_fixture() {
        let expected = "\
table=alpha
  col=id type=uuid null=0 default=- role=-
  col=rank type=int null=0 default=- role=-
  pk=id
  unique=rank
  appendOnly=0 hashable=0
table=zeta
  col=id type=uuid null=0 default=- role=-
  col=name type=text null=1 default=- role=-
  pk=id
  appendOnly=0 hashable=0
index=idx_alpha_rank table=alpha cols=rank unique=0
";
        assert_eq!(layout_signature_text(&sample_schema()), expected);
    }

    #[test]
    fn signature_sorts_tables_and_keeps_column_order() {
        let text = layout_signature_text(&sample_schema());
        let alpha_pos = text.find("table=alpha").unwrap();
        let zeta_pos = text.find("table=zeta").unwrap();
        assert!(alpha_pos < zeta_pos, "tables must sort by name");
        assert!(text.contains("  col=id type=uuid null=0 default=- role=-\n"));
        assert!(text.contains("  unique=rank\n"));
        assert!(text.contains("index=idx_alpha_rank table=alpha cols=rank unique=0\n"));
    }

    #[test]
    fn signature_excludes_kit_id_and_version() {
        let a = layout_signature_text(&sample_schema());
        let mut renamed = sample_schema();
        renamed.kit_id = "OtherKit".to_string();
        renamed.version = 99;
        assert_eq!(a, layout_signature_text(&renamed));
    }

    #[test]
    fn digest_is_stable() {
        let schema = sample_schema();
        assert_eq!(
            layout_signature_digest(&schema),
            layout_signature_digest(&schema)
        );
    }
}
