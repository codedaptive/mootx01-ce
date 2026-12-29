//! `PgParam`, the boxed bind parameter, and `to_param`, the value codec from `TypedValue`.

use super::*;

// ─────────────────────────────────────────────────────────────────────
// Value codec — TypedValue -> boxed postgres parameter. Native PG types
// (UUID, TIMESTAMPTZ, BOOLEAN) bind from uuid::Uuid / DateTime<Utc> / bool.
// ─────────────────────────────────────────────────────────────────────

pub(super) type PgParam = Box<dyn ToSql + Sync>;

/// SQL NULL for a parameter of any type. `Option::<i64>::None` is typed: the
/// driver checks the parameter's inferred type before it sends anything, so a
/// NULL into a TEXT, UUID or BYTEA column would fail with "error serializing
/// parameter". NULL has no type, so this accepts every parameter type and writes no bytes.
#[derive(Debug)]
struct SqlNull;

impl ToSql for SqlNull {
    fn to_sql(
        &self,
        _ty: &postgres::types::Type,
        _out: &mut postgres::types::private::BytesMut,
    ) -> Result<postgres::types::IsNull, Box<dyn std::error::Error + Sync + Send>> {
        Ok(postgres::types::IsNull::Yes)
    }

    fn accepts(_ty: &postgres::types::Type) -> bool {
        true
    }

    postgres::types::to_sql_checked!();
}

/// A `Json` bind (PERSISTENCEKIT_SPEC B-21): the JSON text. Into a JSONB
/// parameter it writes JSONB's binary form, version byte 1 then the UTF-8
/// text; into a JSON or TEXT parameter, the text alone. `Vec<u8>` would bind as
/// BYTEA, which a JSONB column refuses. The server parses the text, so a value
/// that is not JSON is refused there; bytes that are not UTF-8 are refused here
/// ("error serializing parameter"), never replaced. The accepted types are the
/// ones `JsonText` reads.
#[derive(Debug)]
struct JsonParam(Vec<u8>);

impl ToSql for JsonParam {
    fn to_sql(
        &self,
        ty: &postgres::types::Type,
        out: &mut postgres::types::private::BytesMut,
    ) -> Result<postgres::types::IsNull, Box<dyn std::error::Error + Sync + Send>> {
        let text = std::str::from_utf8(&self.0).map_err(|_| format!("json value is not UTF-8 text ({} bytes)", self.0.len()))?;
        if *ty == postgres::types::Type::JSONB {
            out.extend_from_slice(&[1]);
        }
        out.extend_from_slice(text.as_bytes());
        Ok(postgres::types::IsNull::No)
    }

    fn accepts(ty: &postgres::types::Type) -> bool {
        use postgres::types::Type;
        *ty == Type::JSON || *ty == Type::JSONB || *ty == Type::TEXT
    }

    postgres::types::to_sql_checked!();
}

pub(super) fn to_param(v: &TypedValue) -> PgParam {
    match v {
        TypedValue::Null => Box::new(SqlNull),
        TypedValue::Bool(b) => Box::new(*b),
        TypedValue::Int(i) => Box::new(*i),
        TypedValue::Bitmap(i) => Box::new(*i),
        TypedValue::Float(f) => Box::new(*f),
        TypedValue::Text(s) => Box::new(s.clone()),
        TypedValue::Blob(b) => Box::new(b.clone()),
        // PERSISTENCEKIT_SPEC B-21: JSON is sent as its text (`JsonParam`),
        // never as bytes, which a JSONB column refuses.
        TypedValue::Json(b) => Box::new(JsonParam(b.clone())),
        TypedValue::Uuid(u) => Box::new(*u),
        // Timestamp is epoch MILLISECONDS, clamped and bound as a native
        // TIMESTAMPTZ (`timestamp_param`).
        TypedValue::Timestamp(ms) => Box::new(timestamp_param(*ms)),
        TypedValue::Hlc(h) => Box::new(h.packed() as i64),
        // PERSISTENCEKIT_SPEC B-21 binds: a fingerprint is its 32 wire bytes
        // (block0..block3 little-endian) as BYTEA, and an array is JSON text.
        // Shared fixture: Tests/Conformance/postgres_bind_values.tsv.
        TypedValue::Fingerprint(fp) => Box::new(fp.wire_bytes().to_vec()),
        TypedValue::Array(values) => Box::new(array_json_text(values)),
    }
}
