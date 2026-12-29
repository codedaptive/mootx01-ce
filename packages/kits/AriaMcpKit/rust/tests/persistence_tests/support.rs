//! Shared setup for the persistence tests: the `args!` argument-map macro and the
//! per-estate scratch SQLite path.

// ---------------------------------------------------------------------------
// Helper: build a BTreeMap<String, JsonValue> from key-value pairs.
// ---------------------------------------------------------------------------

macro_rules! args {
    () => { BTreeMap::new() };
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut m = BTreeMap::new();
        $( m.insert($k.to_string(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )+
        m
    }};
}

pub(super) use crate::temp_sqlite_path::temp_sqlite_path;
