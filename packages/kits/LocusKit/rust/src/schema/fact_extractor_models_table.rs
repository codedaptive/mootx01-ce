use super::*;

#[doc(hidden)]
pub fn fact_extractor_models_table() -> TableDeclaration {
    TableDeclaration {
        name: "fact_extractor_models".to_string(),
        columns: vec![
            ColumnDeclaration::text("recipe_id"),
            ColumnDeclaration::text("provider_id"),
            ColumnDeclaration::text("model_id"),
            ColumnDeclaration::text("model_version"),
            ColumnDeclaration::text("schema_version"),
            ColumnDeclaration::text("extractor_kind"),
            ColumnDeclaration::int("maximum_input_characters"),
            ColumnDeclaration::int("maximum_facts_per_source"),
            ColumnDeclaration::int("is_active").with_default(TypedValue::Int(0)),
            ColumnDeclaration::json("ext").nullable(),
        ],
        primary_key: vec!["recipe_id".to_string()],
        unique_constraints: Vec::new(),
        generated_columns: Vec::new(),
        append_only: false,
        hashable: false,
    }
}
