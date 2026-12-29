//! Unit tests for the Anthropic memory_20250818 tool adapter.
//!
//! Covers the env gate (disabled → refusal) and a happy-path exercise of
//! each of the six commands: view (directory and file), create, str_replace,
//! insert, delete, and rename. The tool-list projection (the `memory` tool
//! appears when MOOTX01_MEMORY_TOOL=1 and is absent otherwise) is covered by
//! `memory_tool_env_gate_tests.rs`, not here.
//!
//! The sensitivity gate (restricted/secret drawers hidden) and the elevated-tier
//! preservation on edit use the selected-v2 public dispatcher (`sensitivity.rs`).
//! They remain adapter contracts even though their fixtures seed drawers directly.
//!
//! The adapter is invoked through its explicit production flag, so these tests
//! do not mutate process-global memory-tool environment state.
//!
//! The tests live in `memory_adapter_tests/`; `support.rs` holds the reply
//! readers, the direct adapter seam and its seeding helpers, the size-cap
//! constants and the selected-v2 session helpers. The `args!` macro is declared
//! here so every piece sees it; a piece that uses it imports `BTreeMap` and
//! `JsonValue`, which the expansion names.

macro_rules! args {
    () => { BTreeMap::new() };
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut m = BTreeMap::new();
        $( m.insert($k.to_string(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )+
        m
    }};
}

mod support;
mod command_view_create;
mod command_edit;
mod command_delete_rename;
mod path_security;
mod missing_arguments;
mod view_range;
mod view_range_schema;
mod sensitivity;
mod runner_refusals;
mod size_cap;
mod create_provenance;
mod search_after_drain;
mod text_rule;
mod wrong_types;
mod embedding_id;
mod estate_id_check_order;
mod path_guard_checks;
mod storage_failures;
