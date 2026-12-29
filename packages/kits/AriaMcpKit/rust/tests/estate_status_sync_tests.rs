//! estate_status_sync_tests.rs
//!
//! Tests for the moot_estate_status sync field.
//!
//! Verifies:
//!   1. Estate with no sync engine → `sync_state` is "local-only".
//!   2. Estate with no sync engine → `sync_state` is not "connected".
//!   3. Estate with NoSyncEngine (disabled) → `sync_state` is "none (idle)".
//!   4. Estate with NoSyncEngine (enabled) → `sync_state` is
//!      "none (enabled, zone: test.zone.op1)".
//!   5. The `sync_state` key is present and no `status` key is.
//!   6. Vocabulary parity: format_sync_state_token matches dispatch output.
//!
//! These tests exercise the selected-v2 public dispatcher so
//! the assertion covers both the coordinator accessor and the
//! interface_tools.rs formatting layer.

macro_rules! args {
    () => { BTreeMap::new() };
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut m = BTreeMap::new();
        $( m.insert($k.to_string(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )+
        m
    }};
}

mod support;
mod reported_only_pair_scorer;

mod sync_state;
mod sync_state_token;
mod believed_active_count;
mod encoder_placement;
