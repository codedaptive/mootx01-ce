use persistence_kit::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};

pub fn items_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "UndeclaredProjectionKit",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("label")],
            vec!["id".to_owned()],
        )],
    )
}
