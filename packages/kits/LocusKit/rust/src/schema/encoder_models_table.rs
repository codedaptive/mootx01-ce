use super::*;

#[doc(hidden)]
pub fn encoder_models_table() -> TableDeclaration {
    TableDeclaration {
        name: "encoder_models".to_string(),
        columns: vec![
            ColumnDeclaration::text("model_id"),
            ColumnDeclaration::text("model_version"),
            ColumnDeclaration::int("dim"),
            ColumnDeclaration::text("query_prefix"),
            ColumnDeclaration::text("doc_prefix"),
            ColumnDeclaration::text("pooling"),
            ColumnDeclaration::text("tokenizer_hash"),
            ColumnDeclaration::int("window_words"),
            ColumnDeclaration::int("overlap_divisor"),
            ColumnDeclaration::int("max_spans"),
            ColumnDeclaration::int("max_sequence"),
            ColumnDeclaration::int("is_active").with_default(TypedValue::Int(0)),
            ColumnDeclaration::json("ext").nullable(),
        ],
        primary_key: vec!["model_id".to_string()],
        unique_constraints: Vec::new(),
        generated_columns: Vec::new(),
        append_only: false,
        hashable: false,
    }
}
