// The legacy matrix declaration that holds the snapshot table.

use persistence_kit::*;

pub fn legacy_matrix_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "GeniusLocusKitMatrix",
        1,
        vec![TableDeclaration::new(
            "matrix_snapshot",
            vec![
                ColumnDeclaration::text("estate_id"),
                ColumnDeclaration::int("schema_version"),
                ColumnDeclaration::blob("snapshot"),
                ColumnDeclaration::text("last_hlc"),
                ColumnDeclaration::timestamp("updated_at"),
                ColumnDeclaration::json("ext").nullable(),
            ],
            vec!["estate_id".into()],
        )],
    )
}
