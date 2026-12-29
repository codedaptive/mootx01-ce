//! `JsonText`: a JSON or JSONB cell read as its text.

/// The text of a JSON value as the server sends it. postgres-rust's `String`
/// decodes TEXT but not JSON or JSONB, and this crate does not enable its
/// serde_json feature. JSON arrives as UTF-8 text; JSONB's binary form is a
/// version byte (1) followed by the same text. TEXT is accepted too, for a
/// query that casts the column (`::text`).
pub(super) struct JsonText(pub(super) String);

impl<'a> postgres::types::FromSql<'a> for JsonText {
    fn from_sql(
        ty: &postgres::types::Type,
        raw: &'a [u8],
    ) -> Result<Self, Box<dyn std::error::Error + Sync + Send>> {
        let text = if *ty == postgres::types::Type::JSONB {
            match raw.split_first() {
                Some((1, rest)) => rest,
                _ => return Err("unsupported JSONB version".into()),
            }
        } else {
            raw
        };
        Ok(JsonText(std::str::from_utf8(text)?.to_owned()))
    }

    fn accepts(ty: &postgres::types::Type) -> bool {
        use postgres::types::Type;
        *ty == Type::JSON || *ty == Type::JSONB || *ty == Type::TEXT
    }
}
