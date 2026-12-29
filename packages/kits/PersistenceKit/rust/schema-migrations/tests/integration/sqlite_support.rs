use persistence_kit::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};

pub(crate) fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "audit_exists",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::text("id")],
            vec!["id".into()],
        )],
    )
}
