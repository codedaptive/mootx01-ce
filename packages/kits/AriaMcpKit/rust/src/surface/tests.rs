//! Unit tests for the surface module, one file per behaviour under `tests/`; their setup
//! and helpers are in `tests/support.rs`.

mod support;
mod unknown_tool;
mod knowledge_journal_data;
mod output_instants;
mod catalog_selection;
mod tombstone_outcomes;
mod ever_accepted;
mod mutation_key_sets_withdraw_erase_confirm;
mod mutation_key_sets_move_link_update;
mod sensitivity_write_gate_refusal;
mod sensitivity_write_gate_pass;
mod sensitivity_write_gate_dereference;
mod link_gate_from_id;
mod review_gate_above_ceiling;
mod link_gate_to_id;
mod review_gate_refusal;
mod link_gate_readable;
mod model_reject;
mod envelope_text_update_withdraw_erase;
mod envelope_text_confirm_move_link;
mod envelope_text_review;
